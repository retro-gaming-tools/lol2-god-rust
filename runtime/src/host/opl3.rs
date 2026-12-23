//! An FM synthesizer chip: Yamaha's YMF262 (OPL3), as on a Sound Blaster 16.
//!
//! Written from the public descriptions of the chip: Yamaha's register manual (pitch,
//! level, envelope and depth figures) and the published readings of its two sound
//! tables (a quarter of a sine as logarithms, and powers of two). What a program
//! hears is a register interface: 18 channels in two banks of nine, each with two
//! operators, a modulator that bends the carrier's phase or sounds beside it.
//!
//! Left out, as the game's driver never turns them on: the rhythm mode's five drums
//! (register 0xbd, bit 5), channels of four operators (0x104) and the chip's timers.
//! The order in which an envelope's steps fall within eight is not the chip's own, so
//! the samples aren't bit for bit a real card's.

use std::sync::OnceLock;

/// Samples a second: the chip's clock, 14.318 MHz, over 288.
pub const RATE: u32 = 49_716;
pub const CHANNELS: usize = 18;
const CHANNELS_IN_BANK: usize = 9;

/// Registers, by the first of each group. A group is addressed by operator (the first
/// five) or by channel.
pub mod register {
    pub const FLAGS: u8 = 0x20;
    pub const LEVEL: u8 = 0x40;
    pub const ATTACK_DECAY: u8 = 0x60;
    pub const SUSTAIN_RELEASE: u8 = 0x80;
    pub const WAVE: u8 = 0xe0;
    pub const PITCH_LOW: u8 = 0xa0;
    pub const KEY_PITCH_HIGH: u8 = 0xb0;
    pub const FEEDBACK_SIDES: u8 = 0xc0;
    /// The depths of the two wavers (tremolo and vibrato).
    pub const DEPTHS: u8 = 0xbd;
    pub const NOTE_SELECT: u8 = 0x08;
    /// In the second bank: whether the chip is an OPL3 or acts as an OPL2.
    pub const NEW: u8 = 0x05;
}

/// `register::KEY_PITCH_HIGH`: the note is held.
pub const KEY_ON: u8 = 0x20;
/// `register::FEEDBACK_SIDES`: the sides a channel is heard on.
pub const LEFT: u8 = 0x10;
pub const RIGHT: u8 = 0x20;

/// Attenuation in steps of 0.1875 dB: 0 is loudest, and at the end nothing is heard.
const SILENT: u16 = 511;
/// Steps of the envelope's scale in one of the total level's (0.75 dB) and one of
/// the sustain level's (3 dB).
const STEPS_OF_LEVEL: u16 = 4;
const STEPS_OF_SUSTAIN: u16 = 16;
/// The sine table's units (256 to the halving) in one step of attenuation.
const UNITS_OF_STEP: u32 = 8;

/// A tremolo wave: up and down again in 210 steps of 64 samples (3.7 a second).
const TREMOLO_STEPS: u32 = 210;
const TREMOLO_SAMPLES: u32 = 64;
/// A vibrato wave: eight steps of 1024 samples (6.1 a second).
const VIBRATO_SAMPLES: u32 = 1024;

struct Tables {
    /// A quarter of a sine: -log2 of its height, 256 to the halving.
    sine: [u16; 256],
    /// Two to the power of 0 to 1, in 1024ths, less the leading 1.
    power: [u16; 256],
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| Tables {
        sine: std::array::from_fn(|i| {
            let angle = (i as f64 + 0.5) * std::f64::consts::PI / 512.0;
            (-angle.sin().log2() * 256.0).round() as u16
        }),
        power: std::array::from_fn(|i| (((i as f64 / 256.0).exp2() - 1.0) * 1024.0).round() as u16),
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Clone, Copy)]
struct Operator {
    tremolo: bool,
    vibrato: bool,
    /// Whether the note stays at the sustain level while its key is held.
    holds: bool,
    /// Whether the envelope gets much faster with the pitch, or a little.
    rate_scaling: bool,
    multiple: u32,
    /// How much a higher pitch is quieter: 0, 3, 1.5 or 6 dB an octave.
    level_scaling: u8,
    level: u16,
    attack: u8,
    decay: u8,
    sustain: u16,
    release: u8,
    wave: u8,
    stage: Stage,
    /// The envelope, in steps of attenuation.
    envelope: u16,
    /// The place in the wave: ten bits, and nine below them.
    phase: u32,
    /// The last two samples, which a modulator can feed back into itself.
    last: [i32; 2],
}

impl Default for Operator {
    fn default() -> Operator {
        Operator {
            tremolo: false,
            vibrato: false,
            holds: false,
            rate_scaling: false,
            multiple: 0,
            level_scaling: 0,
            level: 0,
            attack: 0,
            decay: 0,
            sustain: 0,
            release: 0,
            wave: 0,
            stage: Stage::Release,
            envelope: SILENT,
            phase: 0,
            last: [0; 2],
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Channel {
    /// The pitch within an octave (ten bits), and the octave.
    pitch: u32,
    octave: u32,
    key: bool,
    feedback: u32,
    /// Both operators are heard, instead of the first bending the second.
    additive: bool,
    left: bool,
    right: bool,
    operators: [Operator; 2],
}

pub struct Opl3 {
    channels: [Channel; CHANNELS],
    /// The registers as last written, by bank.
    written: [[u8; 256]; 2],
    /// Samples made.
    clock: u32,
}

/// The channel within its bank and the operator (0 modulator, 1 carrier) an operator
/// register's offset names: they come in threes, six to a group, with gaps of two.
fn operator_at(offset: u8) -> Option<(usize, usize)> {
    let (group, place) = (offset as usize / 8, offset as usize % 8);
    (group < 3 && place < 6).then_some((group * 3 + place % 3, place / 3))
}

/// The steps an envelope moves in this sample at a rate of 0 to 63: four more double
/// the speed, and 48 is half a step a sample.
fn envelope_steps(rate: u32, clock: u32) -> u32 {
    if rate < 4 {
        return 0;
    }
    let (octave, quarter) = (rate / 4, rate % 4);
    // The four fastest are the same.
    let quarter = if octave == 15 { 0 } else { quarter };
    let wait = 12u32.saturating_sub(octave);
    if clock & ((1 << wait) - 1) != 0 {
        return 0;
    }
    let in_eight = (4 + quarter) << octave.saturating_sub(12);
    let turn = (clock >> wait) & 7;
    (turn + 1) * in_eight / 8 - turn * in_eight / 8
}

/// The attenuation of a higher pitch, in steps.
fn scaled_level(setting: u8, pitch: u32, octave: u32) -> u16 {
    /// The curve at the top octave for the pitch's upper four bits, 0.75 dB a unit.
    const CURVE: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
    // At 6 dB an octave; the others are halves of it.
    let full = (CURVE[(pitch >> 6) as usize & 15] * 4 - 32 * (8 - octave as i32)).max(0) as u16;
    match setting & 3 {
        1 => full >> 1,
        2 => full >> 2,
        3 => full,
        _ => 0,
    }
}

/// A sample of a wave at a place in it (ten bits) and an attenuation in steps.
fn wave_sample(wave: u8, place: u32, attenuation: u16) -> i32 {
    let tables = tables();
    let quarter = |place: u32| {
        let index = place & 0xff;
        tables.sine[if place & 0x100 != 0 { 255 - index } else { index } as usize] as u32
    };
    let (second_half, second_quarter) = (place & 0x200 != 0, place & 0x100 != 0);
    // The height as a logarithm, if there is one, and whether it's below zero.
    let (height, below) = match wave {
        0 => (Some(quarter(place)), second_half),
        1 => ((!second_half).then(|| quarter(place)), false),
        2 => (Some(quarter(place)), false),
        3 => ((!second_quarter).then(|| quarter(place)), false),
        // The next two are the sine and its size at twice the speed, then a pause.
        4 => ((!second_half).then(|| quarter(place * 2)), second_quarter),
        5 => ((!second_half).then(|| quarter(place * 2)), false),
        6 => (Some(0), second_half),
        // A ramp in the logarithm: a steep fall, mirrored in the second half.
        _ => {
            let along = place & 0x1ff;
            (Some(if second_half { 0x1ff - along } else { along } * UNITS_OF_STEP), second_half)
        }
    };
    let Some(height) = height else { return 0 };
    let total = height + attenuation.min(SILENT) as u32 * UNITS_OF_STEP;
    let halvings = total >> 8;
    let size = if halvings > 12 { 0 } else { ((1024 + tables.power[255 - (total & 0xff) as usize] as i32) << 1) >> halvings };
    if below { -size } else { size }
}

impl Operator {
    /// The envelope's speed, 0 to 63, for a register's 0 to 15 at this pitch.
    fn rate(&self, setting: u8, pitch_code: u32) -> u32 {
        if setting == 0 {
            return 0;
        }
        let faster = if self.rate_scaling { pitch_code } else { pitch_code >> 2 };
        (setting as u32 * 4 + faster).min(63)
    }

    fn key_on(&mut self, pitch_code: u32) {
        self.phase = 0;
        self.stage = Stage::Attack;
        // The fastest attacks take no time. The others go on from the level the last
        // note left.
        if self.rate(self.attack, pitch_code) >= 60 {
            self.envelope = 0;
        }
    }

    /// Gets quieter by a sample's part at a register's speed.
    fn fall(&mut self, setting: u8, pitch_code: u32, clock: u32) {
        let steps = envelope_steps(self.rate(setting, pitch_code), clock) as u16;
        self.envelope = (self.envelope + steps).min(SILENT);
    }

    fn step_envelope(&mut self, pitch_code: u32, clock: u32) {
        match self.stage {
            Stage::Attack => {
                // The further from full, the faster.
                let steps = envelope_steps(self.rate(self.attack, pitch_code), clock);
                let part = ((self.envelope as u32 + 1) * steps).div_ceil(8);
                self.envelope = self.envelope.saturating_sub(part as u16);
                if self.envelope == 0 {
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                if self.envelope < self.sustain {
                    self.fall(self.decay, pitch_code, clock);
                }
                if self.envelope >= self.sustain {
                    self.stage = Stage::Sustain;
                }
            }
            Stage::Sustain => {
                if !self.holds {
                    self.fall(self.release, pitch_code, clock);
                }
            }
            Stage::Release => self.fall(self.release, pitch_code, clock),
        }
    }

    fn silent(&self) -> bool {
        self.envelope >= SILENT && self.stage != Stage::Attack
    }
}

/// How far the wavers have come: what they take from a level and add to a pitch.
struct Wavers {
    tremolo: u16,
    /// Eighths of a wave, and whether it's the deeper one.
    vibrato: u32,
    deep_vibrato: bool,
}

impl Wavers {
    fn vibrated(&self, pitch: u32) -> u32 {
        // The pitch's upper three bits, at the wave's peaks; half as much next to them.
        let peak = (pitch >> 7) & 7;
        let peak = if self.deep_vibrato { peak } else { peak >> 1 };
        let by = match self.vibrato & 3 {
            0 => 0,
            2 => peak,
            _ => peak >> 1,
        };
        if self.vibrato & 4 != 0 { pitch - by } else { pitch + by }
    }
}

impl Channel {
    /// The pitch as the envelope's speed sees it: the octave, and one of its halves.
    fn pitch_code(&self, note_select: bool) -> u32 {
        let half = self.pitch >> if note_select { 8 } else { 9 };
        self.octave << 1 | half & 1
    }

    fn sample(&mut self, wavers: &Wavers, note_select: bool, clock: u32) -> i32 {
        if self.operators.iter().all(Operator::silent) {
            return 0;
        }
        let code = self.pitch_code(note_select);
        let (pitch, octave, feedback) = (self.pitch, self.octave, self.feedback);
        let run = |operator: &mut Operator, bend: i32| {
            let place = ((operator.phase >> 9) as i32 + bend) as u32 & 0x3ff;
            let mut attenuation = operator.envelope + operator.level * STEPS_OF_LEVEL + scaled_level(operator.level_scaling, pitch, octave);
            if operator.tremolo {
                attenuation += wavers.tremolo;
            }
            let sample = if operator.silent() { 0 } else { wave_sample(operator.wave, place, attenuation) };
            let pitch = if operator.vibrato { wavers.vibrated(pitch) } else { pitch };
            // A multiple of 0 is a half.
            let halves = if operator.multiple == 0 { 1 } else { operator.multiple * 2 };
            let step = (((pitch << octave) >> 1) * halves) >> 1;
            operator.phase = operator.phase.wrapping_add(step) & 0x7_ffff;
            operator.step_envelope(code, clock);
            operator.last = [operator.last[1], sample];
            sample
        };
        let [modulator, carrier] = &mut self.operators;
        let fed_back = if feedback == 0 { 0 } else { (modulator.last[0] + modulator.last[1]) >> (9 - feedback) };
        let first = run(modulator, fed_back);
        if self.additive {
            first + run(carrier, 0)
        } else {
            run(carrier, first)
        }
    }
}

impl Default for Opl3 {
    fn default() -> Opl3 {
        Opl3::new()
    }
}

impl Opl3 {
    /// A chip just switched on: all registers 0.
    pub fn new() -> Opl3 {
        Opl3 { channels: [Channel::default(); CHANNELS], written: [[0; 256]; 2], clock: 0 }
    }

    /// What was last written to a register.
    pub fn written(&self, bank: usize, register: u8) -> u8 {
        self.written[bank & 1][register as usize]
    }

    /// Writes a register of one of the two banks (the ports 0x388 and 0x38a).
    pub fn write(&mut self, bank: usize, register: u8, value: u8) {
        let bank = bank & 1;
        self.written[bank][register as usize] = value;
        let note_select = self.note_select();
        let base = bank * CHANNELS_IN_BANK;
        let group = register & 0xe0;
        if matches!(group, register::FLAGS | register::LEVEL | register::ATTACK_DECAY | register::SUSTAIN_RELEASE | register::WAVE) {
            let Some((channel, operator)) = operator_at(register & 0x1f) else { return };
            let operator = &mut self.channels[base + channel].operators[operator];
            match group {
                register::FLAGS => {
                    operator.tremolo = value & 0x80 != 0;
                    operator.vibrato = value & 0x40 != 0;
                    operator.holds = value & 0x20 != 0;
                    operator.rate_scaling = value & 0x10 != 0;
                    // There are no multiples of 11, 13 and 14.
                    operator.multiple = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 12, 12, 15, 15][value as usize & 15];
                }
                register::LEVEL => {
                    operator.level_scaling = value >> 6;
                    operator.level = value as u16 & 0x3f;
                }
                register::ATTACK_DECAY => (operator.attack, operator.decay) = (value >> 4, value & 15),
                register::SUSTAIN_RELEASE => {
                    // The last sustain level is far lower than one more step.
                    let sustain = if value >> 4 == 15 { 31 } else { value as u16 >> 4 };
                    (operator.sustain, operator.release) = (sustain * STEPS_OF_SUSTAIN, value & 15);
                }
                _ => operator.wave = value & 7,
            }
            return;
        }
        let number = (register & 0x0f) as usize;
        if number >= CHANNELS_IN_BANK {
            return;
        }
        let channel = &mut self.channels[base + number];
        match register & 0xf0 {
            register::PITCH_LOW => channel.pitch = channel.pitch & 0x300 | value as u32,
            register::KEY_PITCH_HIGH => {
                channel.pitch = channel.pitch & 0xff | (value as u32 & 3) << 8;
                channel.octave = value as u32 >> 2 & 7;
                let key = value & KEY_ON != 0;
                let code = channel.pitch_code(note_select);
                if key && !channel.key {
                    channel.operators.iter_mut().for_each(|operator| operator.key_on(code));
                } else if !key && channel.key {
                    channel.operators.iter_mut().for_each(|operator| operator.stage = Stage::Release);
                }
                channel.key = key;
            }
            register::FEEDBACK_SIDES => {
                channel.feedback = value as u32 >> 1 & 7;
                channel.additive = value & 1 != 0;
                (channel.left, channel.right) = (value & LEFT != 0, value & RIGHT != 0);
            }
            _ => {}
        }
    }

    fn note_select(&self) -> bool {
        self.written[0][register::NOTE_SELECT as usize] & 0x40 != 0
    }

    fn wavers(&self) -> Wavers {
        let depths = self.written[0][register::DEPTHS as usize];
        let along = self.clock / TREMOLO_SAMPLES % TREMOLO_STEPS;
        let height = along.min(TREMOLO_STEPS - along) as u16;
        Wavers {
            // Up to 26 steps (4.8 dB), or 6 (1 dB).
            tremolo: if depths & 0x80 != 0 { height >> 2 } else { height >> 4 },
            vibrato: self.clock / VIBRATO_SAMPLES % 8,
            deep_vibrato: depths & 0x40 != 0,
        }
    }

    /// The next sample, left and right. One operator at its loudest reaches 4084; the
    /// chip's output is 16 bits, so 32767 is full.
    pub fn sample(&mut self) -> (i32, i32) {
        // As an OPL2 the chip has one side, heard on both.
        let sides = self.written[1][register::NEW as usize] & 1 != 0;
        let (wavers, note_select, clock) = (self.wavers(), self.note_select(), self.clock);
        self.clock = self.clock.wrapping_add(1);
        let (mut left, mut right) = (0, 0);
        for channel in &mut self.channels {
            let sample = channel.sample(&wavers, note_select, clock);
            if channel.left || !sides {
                left += sample;
            }
            if channel.right || !sides {
                right += sample;
            }
        }
        (left.clamp(-32768, 32767), right.clamp(-32768, 32767))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first channel's modulator and carrier.
    const MODULATOR: u8 = 0;
    const CARRIER: u8 = 3;
    const FULL: i32 = 4084;

    /// A chip whose first channel is a plain sine at once at its level and held, with
    /// the modulator silent. The pitch is the driver's A above middle C, 437.7 Hz.
    fn sine() -> Opl3 {
        let mut chip = Opl3::new();
        chip.write(1, register::NEW, 1);
        for operator in [MODULATOR, CARRIER] {
            chip.write(0, register::FLAGS + operator, 0x21);
            chip.write(0, register::SUSTAIN_RELEASE + operator, 0x0f);
        }
        chip.write(0, register::ATTACK_DECAY + CARRIER, 0xf0);
        chip.write(0, register::FEEDBACK_SIDES, LEFT | RIGHT);
        chip.write(0, register::PITCH_LOW, 0x41);
        chip
    }

    fn key(chip: &mut Opl3, on: bool) {
        chip.write(0, register::KEY_PITCH_HIGH, 0x12 | if on { KEY_ON } else { 0 });
    }

    fn left(chip: &mut Opl3, samples: usize) -> Vec<i32> {
        (0..samples).map(|_| chip.sample().0).collect()
    }

    fn peak(samples: &[i32]) -> i32 {
        samples.iter().map(|sample| sample.abs()).max().unwrap_or(0)
    }

    /// How often the samples go from below zero to it or above.
    fn waves(samples: &[i32]) -> usize {
        samples.windows(2).filter(|pair| pair[0] < 0 && pair[1] >= 0).count()
    }

    #[test]
    fn a_pitch_and_octave_give_the_notes_frequency() {
        let mut chip = sine();
        assert_eq!(peak(&left(&mut chip, 1000)), 0, "no key, no sound");
        key(&mut chip, true);
        let second = left(&mut chip, RATE as usize);
        assert!((436..=439).contains(&waves(&second)), "{} waves", waves(&second));
        assert!((FULL - 20..=FULL).contains(&peak(&second)), "{}", peak(&second));
        // Twice, half and fifteen times the frequency, by the carrier's multiple.
        for (multiple, wanted) in [(2, 874..=877), (0, 217..=220), (15, 6560..=6570)] {
            let mut chip = sine();
            chip.write(0, register::FLAGS + CARRIER, 0x20 | multiple);
            key(&mut chip, true);
            let count = waves(&left(&mut chip, RATE as usize));
            assert!(wanted.contains(&count), "multiple {multiple}: {count} waves");
        }
    }

    #[test]
    fn eight_steps_of_level_halve_the_sound() {
        let loud_at = |level: u8| {
            let mut chip = sine();
            chip.write(0, register::LEVEL + CARRIER, level);
            key(&mut chip, true);
            peak(&left(&mut chip, 2000))
        };
        assert!((loud_at(8) - FULL / 2).abs() < 30, "{}", loud_at(8));
        assert!((loud_at(16) - FULL / 4).abs() < 20, "{}", loud_at(16));
        // Three quarters of a decibel each.
        assert!((loud_at(4) - 2888).abs() < 30, "{}", loud_at(4));
    }

    /// The samples until the envelope has fallen from its top to the end, for a rate.
    fn fall(rate: u32) -> u32 {
        let (mut steps, mut clock) = (0, 0);
        while steps < SILENT as u32 {
            steps += envelope_steps(rate, clock);
            clock += 1;
        }
        clock
    }

    #[test]
    fn envelopes_take_the_manuals_times() {
        // Yamaha's table, in milliseconds for 96 dB: 39.28 s for rate 4, half for each
        // four more, and 2.4 ms for the fastest.
        for (rate, wanted) in [(4, 39_280.0), (8, 19_640.0), (32, 306.9), (36, 153.4), (48, 19.2), (52, 9.6)] {
            let took = fall(rate) as f64 * 1000.0 / RATE as f64;
            assert!((took / wanted - 1.0).abs() < 0.12, "rate {rate}: {took} ms, not {wanted}");
        }
        assert_eq!(fall(60), fall(63));
        assert!((2.2..2.7).contains(&(fall(60) as f64 * 1000.0 / RATE as f64)));
        // Between the fours it goes by quarters.
        assert!((fall(32) as f64 / fall(34) as f64 - 1.5).abs() < 0.02);
        assert_eq!((0..100_000).map(|clock| envelope_steps(3, clock)).sum::<u32>(), 0);
    }

    #[test]
    fn a_note_decays_holds_and_is_let_go() {
        let mut chip = sine();
        // Decay at 8 to a sustain level of 2 (6 dB down), then a release at 8.
        chip.write(0, register::ATTACK_DECAY + CARRIER, 0xf8);
        chip.write(0, register::SUSTAIN_RELEASE + CARRIER, 0x28);
        key(&mut chip, true);
        assert!(peak(&left(&mut chip, 200)) > FULL * 9 / 10);
        left(&mut chip, 5000);
        let held = peak(&left(&mut chip, 20_000));
        assert!((held - FULL / 2).abs() < 40, "{held}");
        key(&mut chip, false);
        left(&mut chip, 3000);
        let going = peak(&left(&mut chip, 500));
        assert!(going > 50 && going < held * 3 / 4, "{going}");
        left(&mut chip, 20_000);
        assert_eq!(peak(&left(&mut chip, 500)), 0);
        // Without the holding flag the sound falls on by itself while the key is held.
        let mut chip = sine();
        chip.write(0, register::FLAGS + CARRIER, 0x01);
        chip.write(0, register::ATTACK_DECAY + CARRIER, 0xf8);
        chip.write(0, register::SUSTAIN_RELEASE + CARRIER, 0x28);
        key(&mut chip, true);
        left(&mut chip, 30_000);
        assert_eq!(peak(&left(&mut chip, 500)), 0);
    }

    #[test]
    fn a_slow_attack_comes_up_and_a_new_note_starts_from_the_last_ones_level() {
        let mut chip = sine();
        chip.write(0, register::ATTACK_DECAY + CARRIER, 0x60);
        key(&mut chip, true);
        let first = peak(&left(&mut chip, 200));
        left(&mut chip, 40_000);
        let full = peak(&left(&mut chip, 200));
        assert!(first < full / 10 && full > FULL * 9 / 10, "{first} then {full}");
        // Let go and struck again with no time between: the attack has nothing to climb.
        // The game's driver forces a fast release for this reason.
        key(&mut chip, false);
        key(&mut chip, true);
        assert!(peak(&left(&mut chip, 200)) > FULL * 9 / 10);
    }

    #[test]
    fn an_attack_of_zero_never_sounds() {
        let mut chip = sine();
        chip.write(0, register::ATTACK_DECAY + CARRIER, 0x0f);
        key(&mut chip, true);
        assert_eq!(peak(&left(&mut chip, 20_000)), 0);
    }

    #[test]
    fn a_channel_is_heard_on_its_sides() {
        for (sides, wanted) in [(LEFT, (true, false)), (RIGHT, (false, true)), (0, (false, false))] {
            let mut chip = sine();
            chip.write(0, register::FEEDBACK_SIDES, sides);
            key(&mut chip, true);
            let samples: Vec<(i32, i32)> = (0..500).map(|_| chip.sample()).collect();
            let heard = (samples.iter().any(|sample| sample.0 != 0), samples.iter().any(|sample| sample.1 != 0));
            assert_eq!(heard, wanted, "sides {sides:#x}");
        }
        // As an OPL2 it has no sides.
        let mut chip = sine();
        chip.write(1, register::NEW, 0);
        chip.write(0, register::FEEDBACK_SIDES, 0);
        key(&mut chip, true);
        assert!((0..500).map(|_| chip.sample()).any(|sample| sample.0 != 0 && sample.0 == sample.1));
    }

    #[test]
    fn the_second_bank_is_nine_more_channels() {
        let mut chip = sine();
        key(&mut chip, true);
        // The same register in the other bank silences nothing here.
        chip.write(1, register::LEVEL + CARRIER, 0x3f);
        chip.write(1, register::KEY_PITCH_HIGH, 0);
        assert!(peak(&left(&mut chip, 500)) > FULL * 9 / 10);
        // Operators in groups of six with gaps: 0x15 is the ninth channel's carrier.
        assert_eq!([0, 3, 5, 6, 8, 0x15, 0x16, 0x18].map(operator_at), [Some((0, 0)), Some((0, 1)), Some((2, 1)), None, Some((3, 0)), Some((8, 1)), None, None]);
    }

    /// How strong a frequency (in waves over the samples) is.
    fn strength(samples: &[i32], cycles: f64) -> f64 {
        let (mut real, mut imaginary) = (0.0, 0.0);
        for (index, sample) in samples.iter().enumerate() {
            let angle = index as f64 / samples.len() as f64 * cycles * std::f64::consts::TAU;
            real += *sample as f64 * angle.cos();
            imaginary += *sample as f64 * angle.sin();
        }
        2.0 * (real * real + imaginary * imaginary).sqrt() / samples.len() as f64
    }

    #[test]
    fn a_modulator_adds_overtones_or_its_own_sound() {
        // A second holds this many waves.
        let note = 577.0 * 16.0 / 1_048_576.0 * RATE as f64;
        let overtone = |level: u8, additive: u8, feedback: u8| {
            let mut chip = sine();
            chip.write(0, register::LEVEL + MODULATOR, level);
            chip.write(0, register::ATTACK_DECAY + MODULATOR, if level == 0x3f { 0 } else { 0xf0 });
            chip.write(0, register::FEEDBACK_SIDES, LEFT | RIGHT | feedback << 1 | additive);
            key(&mut chip, true);
            let samples = left(&mut chip, RATE as usize);
            (strength(&samples, note), strength(&samples, note * 2.0))
        };
        let (plain, none) = overtone(0x3f, 0, 0);
        assert!(plain > 4000.0 && none < 60.0, "{plain} {none}");
        let (_, bent) = overtone(0x20, 0, 0);
        assert!(bent > 1000.0, "{bent}");
        // Side by side, the two sines add up, with no overtone.
        let (both, none) = overtone(0, 1, 0);
        assert!(both > 8000.0 && none < 60.0, "{both} {none}");
        // Fed back into itself, the modulator has overtones of its own.
        let (_, fed) = overtone(0, 1, 5);
        assert!(fed > 500.0, "{fed}");
    }

    #[test]
    fn the_eight_waves_have_their_shapes() {
        // The middles of the wave's eighths.
        let at = |wave: u8| -> Vec<i32> { (0..8).map(|eighth| wave_sample(wave, eighth * 128 + 64, 0).signum()).collect() };
        assert_eq!(at(0), [1, 1, 1, 1, -1, -1, -1, -1]);
        assert_eq!(at(1), [1, 1, 1, 1, 0, 0, 0, 0]);
        assert_eq!(at(2), [1; 8]);
        assert_eq!(at(3), [1, 1, 0, 0, 1, 1, 0, 0]);
        assert_eq!(at(4), [1, 1, -1, -1, 0, 0, 0, 0]);
        assert_eq!(at(5), [1, 1, 1, 1, 0, 0, 0, 0]);
        assert_eq!(wave_sample(6, 100, 0), FULL);
        assert_eq!(wave_sample(6, 700, 0), -FULL);
        // The last one falls steeply from full, and its second half mirrors it.
        assert_eq!(wave_sample(7, 0, 0), FULL);
        assert!(wave_sample(7, 32, 0) <= FULL / 2 + 8);
        assert_eq!(wave_sample(7, 1023, 0), -FULL);
        // A sine's quarter and its eighth.
        assert_eq!(wave_sample(0, 255, 0), FULL);
        assert!((wave_sample(0, 128, 0) - 2895).abs() < 15);
        assert_eq!(wave_sample(0, 255, SILENT), 0);
    }

    #[test]
    fn higher_notes_are_quieter_by_the_level_scaling() {
        // The manual's figures for the top pitch of each octave, at 3 dB an octave.
        let decibels = |setting, pitch, octave| scaled_level(setting, pitch, octave) as f64 * 0.1875;
        assert_eq!(decibels(1, 1023, 7), 21.0);
        assert_eq!(decibels(1, 1023, 6), 18.0);
        assert_eq!(decibels(1, 1023, 0), 0.0);
        assert_eq!(decibels(3, 1023, 7), 42.0);
        assert_eq!(decibels(2, 1023, 7), 10.5);
        assert_eq!(decibels(0, 1023, 7), 0.0);
        assert_eq!(decibels(3, 0, 7), 0.0);
    }

    #[test]
    fn the_wavers_have_the_manuals_depths_and_speeds() {
        // Tremolo of 4.8 dB, or 1 dB, 3.7 times a second.
        for (depths, wanted) in [(0x80, 26), (0, 6)] {
            let mut chip = Opl3::new();
            chip.write(0, register::DEPTHS, depths);
            let mut most = 0;
            for clock in 0..RATE {
                chip.clock = clock;
                most = most.max(chip.wavers().tremolo);
            }
            assert_eq!(most, wanted);
        }
        // Vibrato of 14 cents, or 7, both ways.
        let cents = |deep| {
            let highest = (0..8).map(|vibrato| Wavers { tremolo: 0, vibrato, deep_vibrato: deep }.vibrated(1023)).max().unwrap();
            let lowest = (0..8).map(|vibrato| Wavers { tremolo: 0, vibrato, deep_vibrato: deep }.vibrated(1023)).min().unwrap();
            [highest, lowest].map(|pitch| 1200.0 * (pitch as f64 / 1023.0).log2())
        };
        let [up, down] = cents(true);
        assert!((up - 11.8).abs() < 0.5 && (down + 11.9).abs() < 0.5, "{up} {down}");
        let [up, _] = cents(false);
        assert!((up - 5.1).abs() < 0.5, "{up}");
    }
}
