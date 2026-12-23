//! FM music: the game's MIDI messages on an emulated OPL3, with the game's own
//! instruments, as its FM driver played them.
//!
//! Lands of Lore II's *Midi* music is written for HMI's drivers. For an FM card (GOG's
//! version names one) the sound library loads `MELODIC.BNK` and `DRUM.BNK`, hands both
//! to the driver, and sends it each note and change. This is that driver's part: what
//! it does with them was read from its behaviour in `HMIMDRV.386` ("OPL3 MIDI") and
//! written anew; the port's `docs/development.md` lists what is certain and what isn't.
//! Some of it is odd, and kept, since the songs were made to sound right with it:
//!
//! - Nine voices, although the chip has eighteen: each plays on a channel of both
//!   banks, one for each side, and panning makes one of them quieter.
//! - A note takes the first voice that isn't held, even if its last sound still fades.
//! - The last three instruments of a bank are silent (`bnk`).
//!
//! The player chooses it in the launcher or with `--midi-music=fm`; the soundfont
//! (`midi`) is the default, and what plays when the instruments can't be read.

use super::bnk::{self, Bank, Instrument};
use super::opl3::{self, register, Opl3};
use std::collections::VecDeque;

/// What plays the game's MIDI music.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Player {
    #[default]
    Soundfont,
    Fm,
}

const VARIABLE: &str = "RECOMP_MIDI_MUSIC";

impl Player {
    /// The name in settings, on the command line and in the log.
    pub fn name(self) -> &'static str {
        match self {
            Player::Soundfont => "soundfont",
            Player::Fm => "fm",
        }
    }

    /// The launcher's name for it.
    pub fn label(self) -> &'static str {
        match self {
            Player::Soundfont => "Soundfont",
            Player::Fm => "FM (OPL3)",
        }
    }

    pub fn named(name: &str) -> Option<Player> {
        [Player::Soundfont, Player::Fm].into_iter().find(|player| player.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The other one, for the launcher's row.
    pub fn after(self) -> Player {
        if self == Player::Fm { Player::Soundfont } else { Player::Fm }
    }
}

/// `--midi-music=fm` or `--midi-music=soundfont`.
pub fn from_arguments(arguments: &[String]) -> Option<Player> {
    arguments.iter().find_map(|argument| Player::named(argument.strip_prefix("--midi-music=")?))
}

/// Keeps the chosen player for the game's thread. One already set wins, as in tests.
pub fn choose(player: Player) {
    if std::env::var_os(VARIABLE).is_none() {
        std::env::set_var(VARIABLE, player.name());
    }
}

pub fn chosen() -> Player {
    std::env::var(VARIABLE).ok().and_then(|name| Player::named(&name)).unwrap_or_default()
}

/// The voices the driver plays, each on one channel of both banks.
const VOICES: usize = 9;
const MIDI_CHANNELS: usize = 16;
/// MIDI's tenth channel, whose notes are drums.
const DRUMS: usize = 9;
const MIDDLE: u8 = 0x40;
const FULL: u8 = 0x7f;
/// Notes a channel's pedal can hold.
const MOST_HELD: usize = 32;
/// The controllers the driver knows. It passes over all others.
mod controller {
    pub const VOLUME: u8 = 7;
    pub const PAN: u8 = 10;
    pub const PEDAL: u8 = 64;
    /// HMI's own: the semitones a pitch bend reaches.
    pub const BEND_RANGE: u8 = 102;
    pub const RESET: u8 = 121;
    pub const NOTES_OFF: u8 = 123;
}

/// The offsets of a voice's operators in the chip's registers.
const MODULATORS: [u8; VOICES] = [0x00, 0x01, 0x02, 0x08, 0x09, 0x0a, 0x10, 0x11, 0x12];
const CARRIER_AFTER: u8 = 3;

/// The pitches of an octave from C, for the chip. The driver counts notes from the
/// second octave up, and its A is 437.7 Hz.
const PITCHES: [u32; 12] = [343, 363, 385, 408, 432, 458, 485, 514, 544, 577, 611, 647];
const LOWEST_NOTE: i32 = 12;
/// The octave's place above the pitch, as in the chip's two pitch registers.
const OCTAVE_BIT: u32 = 10;
const OCTAVE: u32 = 1 << OCTAVE_BIT;
/// Two pitches further apart than this lie in different octaves.
const WITHIN_OCTAVE: u32 = 0x2cf;

/// The samples the chip makes while the driver silences a voice before a note: twenty
/// register writes with their waits, at about a microsecond for each read of the port.
const SILENCING_SAMPLES: usize = 32;

/// The chip's full scale, against that of the mix: beside the soundfont's level.
const LEVEL: f32 = 1.6 / 32768.0;

/// The pitch registers for a note, counted from `LOWEST_NOTE`.
fn pitch_of(note: i32) -> u32 {
    // The driver's table ends a little above the eighth octave. Beyond its ends it read
    // whatever lay there; here such a note is played in the nearest octave.
    const OCTAVES: i32 = 8;
    const HIGHEST: i32 = OCTAVES * 12 + 6;
    let note = if note < 0 { note.rem_euclid(12) } else if note > HIGHEST { HIGHEST - (HIGHEST - note).rem_euclid(12) } else { note };
    let pitch = PITCHES[note as usize % 12];
    let octave = note / 12;
    if octave < OCTAVES { (octave as u32) << OCTAVE_BIT | pitch } else { ((OCTAVES - 1) as u32) << OCTAVE_BIT | pitch * 2 }
}

/// The pitch some semitones under C, still written in C's octave.
fn below_octave(semitones: usize) -> u32 {
    const BELOW: [u32; 13] = [343, 324, 306, 289, 272, 257, 243, 229, 216, 204, 193, 182, 172];
    BELOW[semitones.min(12)]
}

/// The pitch registers for a bent note. Bends are 0 to 127, and 64 is none.
fn bent_pitch(note: u8, bend: u8, range_down: u8, range_up: u8) -> u32 {
    let note = note as i32 - LOWEST_NOTE;
    let pitch = pitch_of(note);
    // The part of the way, in thousandths.
    let part = |distance: u32| distance * 1000 / 64;
    let bent = if bend < MIDDLE {
        let mut fall = pitch.wrapping_sub(pitch_of(note - range_down as i32));
        if fall > WITHIN_OCTAVE {
            // Right for a C; notes above it fall too far, as they did.
            fall = (pitch & (OCTAVE - 1)).wrapping_sub(below_octave(range_up as usize)) & (OCTAVE - 1);
        }
        pitch.wrapping_sub(fall * part((MIDDLE - 1 - bend) as u32) / 1000)
    } else {
        let target = pitch_of(note + range_up as i32);
        let mut from = pitch;
        if target.wrapping_sub(from) > WITHIN_OCTAVE {
            // The same pitch, written in the octave above.
            from = (pitch & !(OCTAVE - 1)) + OCTAVE | below_octave(12 - note.rem_euclid(12) as usize);
        }
        from.wrapping_add(target.wrapping_sub(from).wrapping_mul(part((bend - MIDDLE) as u32)) / 1000)
    };
    bent & (OCTAVE * 8 - 1)
}

/// The attenuation (0.75 dB a step) for a loudness of 0 to 63: the corners of the
/// driver's curve, straight between them.
fn attenuation(loudness: u8) -> u32 {
    const CORNERS: [(u32, u32); 13] =
        [(0, 63), (3, 48), (4, 44), (5, 41), (6, 37), (28, 15), (46, 6), (47, 6), (54, 4), (57, 3), (60, 2), (62, 1), (63, 0)];
    let at = (loudness as u32).min(63);
    let end = CORNERS.iter().position(|corner| at <= corner.0).unwrap_or(CORNERS.len() - 1).max(1);
    let ((x0, y0), (x1, y1)) = (CORNERS[end - 1], CORNERS[end]);
    (y0 * (x1 - at) + y1 * (at - x0)) / (x1 - x0)
}

/// An operator's level register for a loudness of 0 to 127: the instrument's own level
/// and the note's attenuation, joined as shares of what is left.
fn level_for(level: u8, loudness: u8) -> u8 {
    let heard = (64 - attenuation(loudness >> 1)) * 2 * (64 - (level & 0x3f) as u32);
    level & 0xc0 | ((0x2000 - heard) >> 7) as u8
}

#[derive(Clone, Copy, Default)]
struct Voice {
    /// The note held, or 0 for none.
    note: u8,
    /// The MIDI channel of its last note.
    channel: u8,
    velocity: u8,
    instrument: Instrument,
    /// The upper pitch register, without the key.
    pitch_high: u8,
}

#[derive(Clone)]
struct Channel {
    program: u8,
    volume: u8,
    pan: u8,
    bend: u8,
    /// Whether a pitch bend ever came. Other channels' voices are taken first.
    bent: bool,
    bend_range: u8,
    pedal: bool,
    held: Vec<u8>,
}

impl Default for Channel {
    fn default() -> Channel {
        Channel { program: 0, volume: FULL, pan: MIDDLE, bend: MIDDLE, bent: false, bend_range: 2, pedal: false, held: Vec::new() }
    }
}

/// The driver: MIDI messages in, chip registers out.
struct Driver {
    chip: Opl3,
    melodic: Bank,
    drums: Bank,
    voices: [Voice; VOICES],
    channels: [Channel; MIDI_CHANNELS],
    /// Samples the chip made while the driver waited, which are heard first.
    ahead: VecDeque<(i32, i32)>,
}

impl Driver {
    fn new() -> Driver {
        let empty = || Bank { instruments: Vec::new() };
        let mut driver = Driver {
            chip: Opl3::new(),
            melodic: empty(),
            drums: empty(),
            voices: Default::default(),
            channels: Default::default(),
            ahead: VecDeque::new(),
        };
        driver.chip.write(1, register::NEW, 1);
        // Both wavers at their deeper setting.
        driver.chip.write(0, register::DEPTHS, 0xc0);
        driver
    }

    fn write_both(&mut self, register: u8, value: u8) {
        self.chip.write(0, register, value);
        self.chip.write(1, register, value);
    }

    fn message(&mut self, [status, first, second]: [u8; 3]) {
        let channel = (status & 0x0f) as usize;
        match status >> 4 {
            0x9 if second != 0 => self.note_on(channel, first, second),
            0x8 | 0x9 => self.note_off(channel, first),
            0xb => self.control(channel, first, second),
            0xc => self.channels[channel].program = first,
            // The finer part of a bend isn't used.
            0xe if channel != DRUMS => self.bend(channel, second),
            _ => {}
        }
    }

    /// The voice for a new note: the first one free; else one of a channel that never
    /// bent its pitch, the lowest channel first; else one by the channel's number.
    fn voice_for(&self, channel: usize) -> usize {
        self.voices
            .iter()
            .position(|voice| voice.note == 0)
            .or_else(|| {
                (0..MIDI_CHANNELS)
                    .filter(|&other| !self.channels[other].bent)
                    .find_map(|other| self.voices.iter().position(|voice| voice.channel as usize == other))
            })
            .unwrap_or(channel % VOICES)
    }

    fn note_on(&mut self, channel: usize, note: u8, velocity: u8) {
        let instrument = if channel == DRUMS {
            self.drums.instruments.get(note as usize)
        } else {
            self.melodic.instruments.get(self.channels[channel].program as usize)
        };
        let Some(&instrument) = instrument else { return };
        let index = self.voice_for(channel);
        self.let_go(index);
        // The voice's last sound is cut short, so that the new one has its attack.
        let last = self.voices[index].instrument;
        for (operator, settings) in [(MODULATORS[index] + CARRIER_AFTER, last.carrier), (MODULATORS[index], last.modulator)] {
            self.write_both(register::SUSTAIN_RELEASE + operator, settings.sustain_release | 0x0f);
        }
        for _ in 0..SILENCING_SAMPLES {
            let sample = self.chip.sample();
            self.ahead.push_back(sample);
        }
        self.set_instrument(index, &instrument);
        let voice = &mut self.voices[index];
        (voice.note, voice.channel, voice.velocity, voice.instrument) = (note, channel as u8, velocity, instrument);
        let loudness = self.loudness(index);
        self.set_level(0, index, loudness);
        self.set_level(1, index, loudness);
        self.pan(channel, self.channels[channel].pan);
        let pitched = if channel == DRUMS { instrument.key } else { note };
        let pitch = pitch_of(pitched as i32 - LOWEST_NOTE);
        self.key_on(index, pitch);
        if channel != DRUMS && self.channels[channel].bent {
            self.bend_voice(index);
        }
    }

    fn set_instrument(&mut self, index: usize, instrument: &Instrument) {
        let modulator = MODULATORS[index];
        for (operator, settings) in [(modulator, instrument.modulator), (modulator + CARRIER_AFTER, instrument.carrier)] {
            self.write_both(register::FLAGS + operator, settings.flags);
            self.write_both(register::LEVEL + operator, settings.level);
            self.write_both(register::ATTACK_DECAY + operator, settings.attack_decay);
            self.write_both(register::SUSTAIN_RELEASE + operator, settings.sustain_release);
            self.write_both(register::WAVE + operator, settings.wave);
        }
        // The first bank is the right side, the second the left.
        self.chip.write(0, register::FEEDBACK_SIDES + index as u8, instrument.feedback | opl3::RIGHT);
        self.chip.write(1, register::FEEDBACK_SIDES + index as u8, instrument.feedback | opl3::LEFT);
    }

    /// A voice's loudness before panning, from its channel's volume (which counts to
    /// 128 here) and its velocity.
    fn loudness(&self, index: usize) -> u8 {
        let voice = &self.voices[index];
        let volume = self.channels[voice.channel as usize].volume as u32 * 128 / 127;
        (volume * voice.velocity as u32 >> 7) as u8
    }

    /// Whether the modulator's level follows the loudness. The driver looks at the
    /// channel's melodic instrument, for drums too.
    fn both_heard(&self, channel: usize) -> bool {
        self.melodic.instruments.get(self.channels[channel].program as usize).is_some_and(Instrument::additive)
    }

    fn set_level(&mut self, bank: usize, index: usize, loudness: u8) {
        let Voice { instrument, channel, .. } = self.voices[index];
        let modulator = MODULATORS[index];
        if self.both_heard(channel as usize) {
            self.chip.write(bank, register::LEVEL + modulator, level_for(instrument.modulator.level, loudness));
        }
        self.chip.write(bank, register::LEVEL + modulator + CARRIER_AFTER, level_for(instrument.carrier.level, loudness));
    }

    fn set_pitch(&mut self, index: usize, pitch: u32, key: u8) {
        self.voices[index].pitch_high = (pitch >> 8) as u8 & 0x1f;
        self.write_both(register::PITCH_LOW + index as u8, pitch as u8);
        self.write_both(register::KEY_PITCH_HIGH + index as u8, self.voices[index].pitch_high | key);
    }

    fn key_on(&mut self, index: usize, pitch: u32) {
        self.set_pitch(index, pitch, 0);
        self.set_pitch(index, pitch, opl3::KEY_ON);
    }

    /// Lets a voice's note fade, if it holds one.
    fn let_go(&mut self, index: usize) {
        if self.voices[index].note != 0 {
            self.write_both(register::KEY_PITCH_HIGH + index as u8, self.voices[index].pitch_high);
            self.voices[index].note = 0;
        }
    }

    fn note_off(&mut self, channel: usize, note: u8) {
        let state = &mut self.channels[channel];
        if state.pedal && state.held.len() < MOST_HELD {
            state.held.push(note);
            return;
        }
        for index in self.held_by(channel) {
            if self.voices[index].note == note {
                self.let_go(index);
            }
        }
    }

    /// The voices that hold a note of a channel.
    fn held_by(&self, channel: usize) -> Vec<usize> {
        (0..VOICES).filter(|&index| self.voices[index].note != 0 && self.voices[index].channel as usize == channel).collect()
    }

    fn control(&mut self, channel: usize, number: u8, value: u8) {
        match number {
            controller::VOLUME => {
                self.channels[channel].volume = value;
                for index in self.held_by(channel) {
                    let loudness = self.loudness(index);
                    let bank = if self.channels[channel].pan < MIDDLE { 0 } else { 1 };
                    self.set_level(bank, index, loudness);
                }
                self.pan(channel, self.channels[channel].pan);
            }
            controller::PAN => self.pan(channel, value),
            controller::PEDAL => {
                self.channels[channel].pedal = value != 0;
                if value == 0 {
                    for note in std::mem::take(&mut self.channels[channel].held) {
                        self.note_off(channel, note);
                    }
                }
            }
            controller::BEND_RANGE => self.channels[channel].bend_range = value,
            controller::RESET => {
                // The pan and the notes held stay.
                let state = &mut self.channels[channel];
                (state.volume, state.pedal, state.bend, state.bend_range) = (FULL, false, MIDDLE, 2);
            }
            controller::NOTES_OFF => self.held_by(channel).into_iter().for_each(|index| self.let_go(index)),
            _ => {}
        }
    }

    /// Makes one side of a channel's notes quieter: the second bank's for a pan below
    /// the middle, else the first bank's. By Yamaha's manual that is the wrong way
    /// round, the second bank being the left side, but it is what the driver does.
    fn pan(&mut self, channel: usize, pan: u8) {
        self.channels[channel].pan = pan;
        let (bank, share) = if pan < MIDDLE { (1, pan * 2) } else { (0, (FULL - pan.min(FULL)) * 2) };
        for index in self.held_by(channel) {
            let voice = &self.voices[index];
            let loudness = self.channels[channel].volume as u32 * voice.velocity as u32 >> 7;
            self.set_level(bank, index, (loudness * share as u32 >> 7) as u8);
        }
    }

    fn bend(&mut self, channel: usize, bend: u8) {
        (self.channels[channel].bend, self.channels[channel].bent) = (bend, true);
        for index in self.held_by(channel) {
            self.bend_voice(index);
        }
    }

    fn bend_voice(&mut self, index: usize) {
        let voice = self.voices[index];
        let channel = &self.channels[voice.channel as usize];
        // Downwards the driver takes the range of the MIDI channel with the voice's
        // number. They only differ if a song sets one, which none of the game's does.
        let pitch = bent_pitch(voice.note, channel.bend, self.channels[index].bend_range, channel.bend_range);
        self.set_pitch(index, pitch, opl3::KEY_ON);
    }

    /// All notes off, as when the library closes the driver.
    fn silence(&mut self) {
        (0..VOICES).for_each(|index| self.let_go(index));
        self.channels.iter_mut().for_each(|channel| channel.held.clear());
    }

    fn sample(&mut self) -> (i32, i32) {
        self.ahead.pop_front().unwrap_or_else(|| self.chip.sample())
    }
}

/// Turns the chip's samples into the mixer's, 1225 for every 1381, through a filter
/// that keeps what the mixer's rate can hold.
struct Resampler {
    /// The filter for each place an output sample can have between two of the chip's.
    filters: Vec<[f32; Resampler::TAPS]>,
    /// The chip's last samples, the newest at `newest`.
    past: [(f32, f32); Resampler::TAPS],
    newest: usize,
    place: usize,
}

impl Resampler {
    const TAPS: usize = 32;
    /// 44,100 and 49,716 without their common factor.
    const OUT: usize = 1225;
    const IN: usize = 1381;

    fn new() -> Resampler {
        use std::f64::consts::PI;
        // A little under half the output's rate, in the chip's samples.
        let cutoff = 0.5 * Resampler::OUT as f64 / Resampler::IN as f64 * 0.94;
        let filters = (0..Resampler::OUT)
            .map(|place| {
                let middle = Resampler::TAPS as f64 / 2.0 - 1.0 + place as f64 / Resampler::OUT as f64;
                let taps: [f64; Resampler::TAPS] = std::array::from_fn(|tap| {
                    let away = tap as f64 - middle;
                    let sinc = if away.abs() < 1e-9 { 2.0 * cutoff } else { (2.0 * PI * cutoff * away).sin() / (PI * away) };
                    let window = 0.5 + 0.5 * (PI * away / (Resampler::TAPS as f64 / 2.0)).cos();
                    sinc * if away.abs() < Resampler::TAPS as f64 / 2.0 { window } else { 0.0 }
                });
                let sum: f64 = taps.iter().sum();
                taps.map(|tap| (tap / sum) as f32)
            })
            .collect();
        Resampler { filters, past: [(0.0, 0.0); Resampler::TAPS], newest: 0, place: 0 }
    }

    /// The next sample for the mixer, taking what it needs from the chip.
    fn next(&mut self, mut chip: impl FnMut() -> (i32, i32)) -> (f32, f32) {
        self.place += Resampler::IN;
        while self.place >= Resampler::OUT {
            self.place -= Resampler::OUT;
            self.newest = (self.newest + 1) % Resampler::TAPS;
            let (left, right) = chip();
            self.past[self.newest] = (left as f32, right as f32);
        }
        let mut sum = (0.0, 0.0);
        for (tap, weight) in self.filters[self.place].iter().enumerate() {
            // The oldest first.
            let (left, right) = self.past[(self.newest + 1 + tap) % Resampler::TAPS];
            sum = (sum.0 + left * weight, sum.1 + right * weight);
        }
        sum
    }
}

/// Takes out what doesn't swing. Most of the chip's waves lie more above the middle than
/// below, and a card's output passes no steady level: without this, music that starts or
/// stops would click.
#[derive(Default)]
struct Centring {
    came: f32,
    went: f32,
}

impl Centring {
    /// How much of the last sample stays: a high-pass at 5 Hz, below anything heard.
    const KEPT: f32 = 1.0 - 2.0 * std::f32::consts::PI * 5.0 / 44_100.0;

    fn next(&mut self, sample: f32) -> f32 {
        self.went = sample - self.came + Centring::KEPT * self.went;
        self.came = sample;
        self.went
    }
}

/// The FM music, from the library's calls to the mixer.
pub struct FmMusic {
    driver: Driver,
    resampler: Resampler,
    centring: [Centring; 2],
    /// The two banks as they came, melodic then drums, or why one can't be used.
    banks: [Option<Result<(), String>>; 2],
    /// The library hands over the banks one after the other, with nothing to tell them
    /// apart, so the driver takes them in turn.
    next_bank: usize,
}

const BANK_NAMES: [&str; 2] = ["melodic", "drum"];

impl Default for FmMusic {
    fn default() -> FmMusic {
        FmMusic { driver: Driver::new(), resampler: Resampler::new(), centring: Default::default(), banks: [None, None], next_bank: 0 }
    }
}

impl FmMusic {
    /// Takes a bank the library handed over, and returns what to say about it.
    pub fn bank(&mut self, bytes: Result<Vec<u8>, String>) -> String {
        let index = self.next_bank;
        self.next_bank = 1 - index;
        let name = BANK_NAMES[index];
        match bytes.and_then(|bytes| bnk::parse(&bytes)) {
            Ok(bank) => {
                let count = bank.instruments.len();
                if index == 0 {
                    self.driver.melodic = bank;
                    // Only as many channels as there are voices, as the driver has it.
                    self.driver.channels[..VOICES].iter_mut().for_each(|channel| channel.program = 0);
                } else {
                    self.driver.drums = bank;
                }
                self.banks[index] = Some(Ok(()));
                format!("FM music: {count} {name} instruments")
            }
            Err(problem) => {
                let text = format!("FM music: the {name} instruments can't be read: {problem}");
                self.banks[index] = Some(Err(problem));
                text
            }
        }
    }

    /// Why this can't play, if it can't.
    pub fn problem(&self) -> Option<String> {
        self.banks.iter().zip(BANK_NAMES).find_map(|(bank, name)| match bank {
            Some(Ok(())) => None,
            Some(Err(problem)) => Some(format!("the {name} instruments can't be read: {problem}")),
            None => Some(format!("the game loaded no {name} instruments (its MIDI device isn't an FM card)")),
        })
    }

    pub fn message(&mut self, message: [u8; 3]) {
        self.driver.message(message);
    }

    pub fn silence(&mut self) {
        self.driver.silence();
    }

    /// The next samples for the mixer, 44,100 a second.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (left, right) in left.iter_mut().zip(right) {
            let sample = self.resampler.next(|| self.driver.sample());
            *left = self.centring[0].next(sample.0 * LEVEL);
            *right = self.centring[1].next(sample.1 * LEVEL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plain, held sine: a modulator that never sounds, and a carrier at `level`.
    fn sine(level: u8) -> [u8; 30] {
        let mut record = [0; 30];
        record[2 + 1] = 1;
        record[15 + 1] = 1;
        record[15 + 3] = 15;
        record[15 + 5] = 1;
        record[15 + 7] = 15;
        record[15 + 8] = level;
        record
    }

    /// Both operators heard side by side.
    fn organ() -> [u8; 30] {
        let mut record = sine(0);
        record[2 + 3] = 15;
        record[2 + 5] = 1;
        record[2 + 8] = 10;
        record[2 + 12] = 1;
        record
    }

    /// Program 1 is an organ and the rest sines; each drum is played at note 72, and
    /// drum 40 has a level of its own.
    fn music() -> FmMusic {
        let mut melodic = vec![(1, sine(0)); 128];
        melodic[1] = (1, organ());
        let mut drums = vec![(72, sine(0)); 128];
        drums[40] = (72, sine(12));
        let mut music = FmMusic::default();
        assert_eq!(music.bank(Ok(bnk::tests::file(&melodic))), "FM music: 128 melodic instruments");
        assert_eq!(music.bank(Ok(bnk::tests::file(&drums))), "FM music: 128 drum instruments");
        assert_eq!(music.problem(), None);
        music
    }

    fn render(music: &mut FmMusic, frames: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
        music.render(&mut left, &mut right);
        (left, right)
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |peak, sample| sample.abs().max(peak))
    }

    fn waves(samples: &[f32]) -> usize {
        samples.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
    }

    fn notes(music: &FmMusic) -> Vec<u8> {
        music.driver.voices.iter().map(|voice| voice.note).collect()
    }

    /// The level register of a voice's carrier in a bank, without the pitch's part.
    fn level(music: &FmMusic, bank: usize, voice: usize) -> u8 {
        music.driver.chip.written(bank, register::LEVEL + MODULATORS[voice] + CARRIER_AFTER) & 0x3f
    }

    #[test]
    fn the_soundfont_plays_unless_the_player_chooses_fm() {
        assert_eq!(Player::default(), Player::Soundfont);
        let given = |text: &str| from_arguments(&["--play".to_string(), text.to_string()]);
        assert_eq!(given("--midi-music=fm"), Some(Player::Fm));
        assert_eq!(given("--midi-music=Soundfont"), Some(Player::Soundfont));
        assert_eq!((given("--midi-music=opl"), given("--midi-music")), (None, None));
        assert_eq!((Player::Soundfont.after(), Player::Fm.after()), (Player::Fm, Player::Soundfont));
        for player in [Player::Soundfont, Player::Fm] {
            assert_eq!(Player::named(player.name()), Some(player));
        }
    }

    /// Half a sine lies wholly above the middle; a card's output takes that offset out.
    #[test]
    fn a_lopsided_wave_is_centred_as_at_a_cards_output() {
        const HALF_SINE: u8 = 1;
        let mut half = sine(0);
        half[29] = HALF_SINE;
        let mut music = FmMusic::default();
        music.bank(Ok(bnk::tests::file(&[(1, half); 128])));
        music.bank(Ok(bnk::tests::file(&[(72, sine(0)); 128])));
        music.message([0x90, 69, 127]);
        render(&mut music, 44_100);
        let (left, right) = render(&mut music, 44_100);
        for side in [left, right] {
            let middle = side.iter().sum::<f32>() / side.len() as f32;
            assert!(peak(&side) > 0.01, "it sounds: {}", peak(&side));
            assert!(middle.abs() < 0.01 * peak(&side), "offset {middle} at a peak of {}", peak(&side));
        }
    }

    #[test]
    fn fm_without_both_banks_says_what_is_missing() {
        let mut music = FmMusic::default();
        assert!(music.problem().unwrap().contains("no melodic instruments"));
        music.bank(Ok(bnk::tests::file(&[(1, sine(0)); 128])));
        assert!(music.problem().unwrap().contains("no drum instruments"));
        let said = music.bank(Ok(vec![0; 100]));
        assert!(said.contains("the drum instruments can't be read"), "{said}");
        assert!(music.problem().unwrap().contains("drum instruments can't be read"));
        // Handed over again, both are taken anew, in the same order.
        music.bank(Ok(bnk::tests::file(&[(1, sine(0)); 128])));
        music.bank(Ok(bnk::tests::file(&[(1, sine(0)); 128])));
        assert_eq!(music.problem(), None);
        music.bank(Err("no memory".to_string()));
        assert!(music.problem().unwrap().contains("melodic instruments can't be read: no memory"));
    }

    #[test]
    fn a_note_sounds_at_its_pitch_until_it_is_let_go() {
        let mut music = music();
        assert_eq!(peak(&render(&mut music, 1000).0), 0.0);
        music.message([0x90, 69, 100]);
        // The resampler's filter wavers a little as a sound starts, which would count.
        render(&mut music, 100);
        let (left, right) = render(&mut music, 44_100);
        // The driver's A, 437.7 Hz.
        assert!((436..=439).contains(&waves(&left)), "{} waves", waves(&left));
        assert!(peak(&left) > 0.02 && peak(&right) > 0.02);
        music.message([0x80, 69, 0]);
        // The centring takes a moment to come back to the middle, unheard.
        render(&mut music, 22_050);
        assert!(peak(&render(&mut music, 1000).0) < 1e-6);
        // A velocity of 0 lets go too.
        music.message([0x90, 60, 100]);
        music.message([0x90, 60, 0]);
        assert_eq!(notes(&music), [0; 9]);
    }

    #[test]
    fn pitches_follow_the_octaves() {
        // Middle C is the driver's fifth octave's first pitch.
        assert_eq!(pitch_of(60 - LOWEST_NOTE), 4 << 10 | 343);
        assert_eq!(pitch_of(0), 343);
        assert_eq!(pitch_of(95), 7 << 10 | 647);
        // Above the chip's last octave the pitch itself doubles.
        assert_eq!(pitch_of(96), 7 << 10 | 686);
        assert_eq!(pitch_of(102), 7 << 10 | 970);
        // Notes the driver had no pitch for stay on their key.
        assert_eq!(pitch_of(-1), 647);
        assert_eq!(pitch_of(103), pitch_of(91));
        assert!((-200..300).all(|note| pitch_of(note) < 1 << 13));
    }

    #[test]
    fn a_drum_is_its_own_instrument_at_its_own_pitch() {
        let mut music = music();
        music.message([0xc9, 1, 0]);
        music.message([0x99, 40, 127]);
        // Note 72 whatever the drum's number, and drum 40's level.
        render(&mut music, 100);
        let (left, _) = render(&mut music, 44_100);
        let wanted = 343.0 * 32.0 / 1_048_576.0 * opl3::RATE as f64;
        assert!((waves(&left) as f64 - wanted).abs() < 2.0, "{} waves, not {wanted}", waves(&left));
        assert_eq!(level(&music, 1, 0), 12);
        // Drums aren't bent.
        music.message([0xe9, 0, 127]);
        assert!(!music.driver.channels[DRUMS].bent);
    }

    #[test]
    fn loudness_follows_volume_and_velocity() {
        // The corners of the curve, and a level of the instrument's own.
        assert_eq!([0, 6, 12, 56, 92, 126].map(|loudness| attenuation(loudness >> 1)), [63, 48, 37, 15, 6, 0]);
        assert!((0..63).all(|loudness| attenuation(loudness) >= attenuation(loudness + 1)));
        assert_eq!((level_for(0, 127), level_for(20, 127), level_for(0x80, 127)), (0, 20, 0x80));
        assert_eq!((level_for(0, 0), level_for(63, 0)), (63, 63));
        // Half of what an instrument has left, not half of everything.
        assert_eq!(level_for(32, 14 * 2), 32 + (attenuation(14) / 2) as u8);

        let mut music = music();
        music.message([0x90, 60, 127]);
        assert_eq!(level(&music, 1, 0), 0);
        music.message([0xb0, controller::VOLUME, 64]);
        let half = level(&music, 1, 0);
        assert_eq!(half as u32, attenuation(31));
        music.message([0xb0, controller::VOLUME, 0]);
        assert_eq!((level(&music, 0, 0), level(&music, 1, 0)), (63, 63));
        // The next note keeps the volume.
        music.message([0xb0, controller::VOLUME, 64]);
        music.message([0x90, 64, 127]);
        assert_eq!(level(&music, 1, 1), half);
        // Another channel has its own.
        music.message([0x91, 64, 127]);
        assert_eq!(level(&music, 1, 2), 0);
    }

    #[test]
    fn an_additive_instruments_modulator_follows_the_loudness_too() {
        let mut music = music();
        let modulator = |music: &FmMusic, voice: usize| music.driver.chip.written(1, register::LEVEL + MODULATORS[voice]);
        music.message([0xc0, 1, 0]);
        music.message([0x90, 60, 127]);
        assert_eq!(modulator(&music, 0), 10);
        music.message([0xb0, controller::VOLUME, 30]);
        // A velocity of 127 is a little less than all of it.
        assert_eq!(modulator(&music, 0), level_for(10, 29));
        // One that only bends the carrier keeps its level: it is the timbre.
        music.message([0xc1, 0, 0]);
        music.message([0xb1, controller::VOLUME, 30]);
        music.message([0x91, 60, 127]);
        assert_eq!(modulator(&music, 1), 0);
        assert!(level(&music, 1, 1) > 10);
    }

    #[test]
    fn panning_makes_one_side_quieter_as_the_driver_does() {
        let sides = |pan: u8| {
            let mut music = music();
            music.message([0xb0, controller::PAN, pan]);
            music.message([0x90, 60, 127]);
            let (left, right) = render(&mut music, 4000);
            (peak(&left[1000..]), peak(&right[1000..]))
        };
        let (left, right) = sides(MIDDLE);
        assert!((left / right - 1.0).abs() < 0.15, "{left} {right}");
        // The driver's sides are the manual's the other way round.
        let (left, right) = sides(0);
        assert!(left < right / 100.0, "{left} {right}");
        let (left, right) = sides(FULL);
        assert!(right < left / 100.0, "{left} {right}");
        // A held note moves too.
        let mut music = music();
        music.message([0x90, 60, 127]);
        music.message([0xb0, controller::PAN, 0]);
        assert_eq!((level(&music, 0, 0) < 3, level(&music, 1, 0)), (true, 63));
    }

    #[test]
    fn the_first_free_voice_plays_and_then_one_is_taken() {
        let mut music = music();
        (0..9).for_each(|number| music.message([0x90 | (number + 2), 50 + number, 100]));
        assert_eq!(notes(&music), [50, 51, 52, 53, 54, 55, 56, 57, 58]);
        // The lowest channel that never bent its pitch gives up its voice.
        music.message([0xe2, 0, 80]);
        music.message([0x90, 70, 100]);
        assert_eq!(notes(&music), [50, 70, 52, 53, 54, 55, 56, 57, 58]);
        // A voice let go is the next to play, though a later one is free too.
        music.message([0x85, 53, 0]);
        music.message([0x88, 56, 0]);
        music.message([0x90, 71, 100]);
        assert_eq!(notes(&music), [50, 70, 52, 71, 54, 55, 0, 57, 58]);
        // With every channel bent, it goes by the channel's number.
        music.message([0x90, 72, 100]);
        (0..16).filter(|&channel| channel != 9).for_each(|channel| music.message([0xe0 | channel, 0, 64]));
        music.message([0xbb, controller::NOTES_OFF, 0]);
        music.driver.voices.iter_mut().for_each(|voice| (voice.note, voice.channel) = (voice.note.max(1), 0));
        music.message([0x9b, 90, 100]);
        assert_eq!(notes(&music)[2], 90);
    }

    #[test]
    fn a_struck_voice_starts_anew_and_the_samples_made_meanwhile_are_kept() {
        let mut music = music();
        music.message([0x90, 60, 100]);
        assert_eq!(music.driver.ahead.len(), SILENCING_SAMPLES);
        render(&mut music, 1000);
        assert!(music.driver.ahead.is_empty());
        // The old sound is gone before the new one starts: with no time between, a
        // struck note would go on from the old one's level.
        let voice = music.driver.voices[0];
        assert!(voice.note != 0);
        music.message([0x80, 60, 0]);
        music.message([0x90, 60, 100]);
        let made = music.driver.ahead.iter().map(|sample| sample.0.abs()).collect::<Vec<_>>();
        let (start, end) = (made[..16].iter().max().unwrap(), made[31]);
        assert!(end < start / 2, "{start} then {end}");
    }

    #[test]
    fn the_pedal_holds_notes_let_go() {
        let mut music = music();
        music.message([0xb0, controller::PEDAL, 127]);
        music.message([0x90, 60, 100]);
        music.message([0x80, 60, 0]);
        assert_eq!(notes(&music)[0], 60);
        // Other channels' notes don't wait for it.
        music.message([0x91, 62, 100]);
        music.message([0x81, 62, 0]);
        assert_eq!(notes(&music)[1], 0);
        music.message([0xb0, controller::PEDAL, 0]);
        assert_eq!(notes(&music), [0; 9]);
    }

    #[test]
    fn a_bend_moves_the_pitch_by_its_range() {
        let semitones = |from: u32, to: u32| {
            let frequency = |pitch: u32| (pitch & 1023) as f64 * f64::from(1 << (pitch >> 10));
            12.0 * (frequency(to) / frequency(from)).log2()
        };
        let bent = |note: u8, bend: u8| semitones(pitch_of(note as i32 - LOWEST_NOTE), bent_pitch(note, bend, 2, 2));
        for note in 36..90 {
            assert!((0.0..0.06).contains(&bent(note, 64)), "note {note}: {}", bent(note, 64));
            // Upwards nearly two semitones, over an octave's end too.
            assert!((bent(note, 127) - 1.97).abs() < 0.12, "note {note}: {}", bent(note, 127));
            // Downwards too, but for the C sharp of each octave, which falls by three.
            let wanted = if note % 12 == 1 { -2.93 } else { -1.97 };
            assert!((bent(note, 0) - wanted).abs() < 0.15, "note {note}: {}", bent(note, 0));
        }
        // On the chip: a held note, and one struck while the bend is on.
        let mut music = music();
        let pitch = |music: &FmMusic, voice: u8| {
            let chip = &music.driver.chip;
            (chip.written(0, register::KEY_PITCH_HIGH + voice) as u32) << 8 | chip.written(0, register::PITCH_LOW + voice) as u32
        };
        music.message([0x90, 60, 100]);
        music.message([0xe0, 0, 127]);
        let key = (opl3::KEY_ON as u32) << 8;
        assert_eq!(pitch(&music, 0), key | bent_pitch(60, 127, 2, 2));
        music.message([0x90, 64, 100]);
        assert_eq!(pitch(&music, 1), key | bent_pitch(64, 127, 2, 2));
        // A range of twelve.
        music.message([0xb0, controller::BEND_RANGE, 12]);
        music.message([0xe0, 0, 127]);
        assert!((semitones(pitch_of(48), pitch(&music, 0) & 0x1fff) - 11.8).abs() < 0.2);
    }

    #[test]
    fn a_reset_and_all_notes_off_do_what_the_driver_does() {
        let mut music = music();
        music.message([0xb0, controller::VOLUME, 20]);
        music.message([0xb0, controller::PAN, 20]);
        music.message([0xb0, controller::BEND_RANGE, 7]);
        music.message([0xb0, controller::RESET, 0]);
        let channel = &music.driver.channels[0];
        assert_eq!((channel.volume, channel.pan, channel.bend, channel.bend_range), (FULL, 20, MIDDLE, 2));
        music.message([0x90, 60, 100]);
        music.message([0x91, 62, 100]);
        music.message([0xb0, controller::NOTES_OFF, 0]);
        assert_eq!(notes(&music)[..2], [0, 62]);
        music.silence();
        assert_eq!(notes(&music), [0; 9]);
    }

    /// Any bytes a song can send, on banks of any values, leave the player running.
    #[test]
    fn no_message_or_instrument_stops_the_player() {
        let mut number = 12_345u32;
        let mut next = || {
            number = number.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (number >> 16) as u8
        };
        let mut wild = FmMusic::default();
        for _ in 0..2 {
            let instruments: Vec<(u8, [u8; 30])> = (0..128).map(|_| (next(), std::array::from_fn(|_| next()))).collect();
            wild.bank(Ok(bnk::tests::file(&instruments)));
        }
        for _ in 0..3000 {
            wild.message([0x80 | next(), next() & 0x7f, next() & 0x7f]);
            // The volumes and pans among the many controllers.
            wild.message([0xb0 | next() & 0x0f, [7, 10, 64, 102, 121, 123][next() as usize % 6], next() & 0x7f]);
            render(&mut wild, 8);
        }
        let (left, right) = render(&mut wild, 1000);
        assert!(left.iter().chain(&right).all(|sample| sample.is_finite() && sample.abs() < 4.0));
    }

    #[test]
    fn the_resampler_keeps_tones_and_drops_what_the_mixer_cant_hold() {
        let through = |frequency: f64| {
            let mut resampler = Resampler::new();
            let mut time = 0.0;
            let samples: Vec<f32> = (0..44_200)
                .map(|_| {
                    resampler
                        .next(|| {
                            time += frequency / opl3::RATE as f64;
                            let sample = ((time * std::f64::consts::TAU).sin() * 10_000.0) as i32;
                            (sample, -sample)
                        })
                        .0
                })
                .collect();
            // A second, without the filter's start.
            (waves(&samples[100..]), peak(&samples[100..]))
        };
        for frequency in [100.0, 1000.0, 5000.0, 12_000.0] {
            let (count, height) = through(frequency);
            assert!((count as f64 - frequency).abs() <= 1.0, "{frequency} Hz: {count} waves");
            assert!((height / 10_000.0 - 1.0).abs() < 0.03, "{frequency} Hz: {height}");
        }
        // 24 kHz would come back as 20.1 kHz.
        assert!(through(24_000.0).1 < 500.0, "{}", through(24_000.0).1);
    }
}
