//! winmm's MIDI streams, played by a SoundFont synthesizer.
//!
//! Games of the time turned their `.MID` files into buffers of timed events
//! themselves, and queued them on a MIDI stream with `midiStreamOut`. Windows
//! played each event at its time on the sound card's synthesizer, and called the
//! game back when a buffer was done, so it could fill and queue it again. Here
//! the events are timed against the mixer's samples and played by `rustysynth`,
//! with the free GeneralUser GS bank built into the program (see
//! `assets/GeneralUser-GS-LICENSE.txt`), so it sounds like a good wavetable
//! card of the time on every system.

use super::fm_music::{FmMusic, Player};
use crate::cpu::Cpu;
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use std::collections::VecDeque;
use std::sync::Arc;

static SOUND_BANK: &[u8] = include_bytes!("../../assets/GeneralUser-GS.sf2");

const RATE: i32 = 44_100;
const MOM_DONE: u32 = 0x3c9;
const MOM_POSITIONCB: u32 = 0x3ca;
const CALLBACK_TYPE: u32 = 0x7_0000;
const CALLBACK_WINDOW: u32 = 0x1_0000;
const CALLBACK_FUNCTION: u32 = 0x3_0000;
const MHDR_DONE: u32 = 1;
const MHDR_INQUEUE: u32 = 4;
const MHDR_ISSTRM: u32 = 8;
const HEADER_LENGTH: u32 = 8;
const HEADER_FLAGS: u32 = 0x10;
const HEADER_OFFSET: u32 = 0x1c;
const MEVT_F_LONG: u32 = 0x8000_0000;
const MEVT_F_CALLBACK: u32 = 0x4000_0000;
const MEVT_SHORTMSG: u32 = 0;
const MEVT_TEMPO: u32 = 1;
const MIDIPROP_SET: u32 = 0x8000_0000;
const MIDIPROP_TIMEDIV: u32 = 1;
const MIDIPROP_TEMPO: u32 = 2;
/// Quarter notes of half a second, and the division Windows starts with.
const DEFAULT_TEMPO: u32 = 500_000;
const DEFAULT_DIVISION: u32 = 96;
/// The synthesizer is quieter than a card was: this brings it near the level
/// of the game's sound effects.
const LEVEL: f32 = 1.5;
const MIDIERR_STILLPLAYING: u32 = 65;
const MMSYSERR_INVALHANDLE: u32 = 5;

/// The stream the game opened.
struct Stream {
    handle: u32,
    callback: u32,
    instance: u32,
    kind: u32,
    division: u32,
    tempo: u32,
    /// The buffers queued, the first playing.
    queue: VecDeque<u32>,
    /// Where the next event is in the first buffer.
    at: u32,
    /// Ticks still to wait before that event, once its delta has been read.
    waiting: Option<f64>,
    playing: bool,
}

/// An XMIDI song a DOS game plays through Miles (see `xmidi`), as a mod
/// hands it over.
struct Playing {
    song: super::xmidi::Song,
    /// The next event, and the time now, in ticks from the song's start.
    next: usize,
    now: f64,
    /// Notes sounding: when each ends, its channel and its note.
    sounding: Vec<(f64, u8, u8)>,
    playing: bool,
    /// Plays still to come after this one, or `None` for ever.
    repeats: Option<u32>,
    /// Loudness from 0 to 1, and where a fade is heading and how fast, a sample.
    volume: f32,
    fade: Option<(f32, f32)>,
    done: bool,
}

#[derive(Default)]
pub struct Midi {
    synth: Option<Synthesizer>,
    stream: Option<Stream>,
    song: Option<Playing>,
    /// `midiOutSetVolume`'s left and right, from 0 to 1.
    volume: Option<(f32, f32)>,
    /// Calls owed to the game: its callback, or window, and the message.
    owed: Vec<(u32, u32, u32, u32, u32)>,
    left: Vec<f32>,
    right: Vec<f32>,
    /// A program sends its MIDI messages as they're due (see `live_message`).
    live: bool,
    /// The FM card for those messages, if the player chose it.
    fm: Option<Box<FmMusic>>,
    /// Whether the log says that the soundfont plays in its place.
    fell_back: bool,
}

/// The channel messages in a run of MIDI bytes, as `[status, data, data]`, with
/// running status; system messages and exclusive data are left out.
pub fn parse_messages(bytes: &[u8]) -> Vec<[u8; 3]> {
    let mut messages = Vec::new();
    let mut status = 0u8;
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        if byte == 0xf0 {
            // Exclusive data runs to its end byte.
            at = bytes[at..].iter().position(|&b| b == 0xf7).map_or(bytes.len(), |end| at + end + 1);
            status = 0;
            continue;
        }
        if byte >= 0xf8 {
            at += 1;
            continue;
        }
        if byte >= 0xf1 {
            status = 0;
            at += 1;
            continue;
        }
        if byte >= 0x80 {
            status = byte;
            at += 1;
            continue;
        }
        // Data bytes: of the status in force.
        let wanted = match status & 0xf0 {
            0xc0 | 0xd0 => 1,
            0x80..=0xe0 => 2,
            _ => {
                at += 1;
                continue;
            }
        };
        if at + wanted > bytes.len() {
            break;
        }
        messages.push([status, bytes[at], if wanted == 2 { bytes[at + 1] } else { 0 }]);
        at += wanted;
    }
    messages
}

/// Plays MIDI bytes a program sent to its card now, as its sound library does
/// each note and change, on the synthesizer.
pub fn live_message(cpu: &mut Cpu, bytes: &[u8]) {
    send_live(&mut cpu.host.audio.midi, bytes);
}

/// The program's sound library opened its MIDI driver: a new FM card, if the
/// player chose FM music (see `fm_music`).
pub fn live_open(cpu: &mut Cpu, player: Player) {
    println!("MIDI music: {}", player.label());
    cpu.host.audio.midi.fm = (player == Player::Fm).then(Box::default);
    cpu.host.audio.midi.fell_back = false;
}

/// The library closed its MIDI driver.
pub fn live_close(cpu: &mut Cpu) {
    if let Some(fm) = cpu.host.audio.midi.fm.as_mut() {
        fm.silence();
    }
}

/// Whether FM music was chosen, and so wants the program's instruments.
pub fn wants_banks(cpu: &Cpu) -> bool {
    cpu.host.audio.midi.fm.is_some()
}

/// The library handed its MIDI driver a bank of FM instruments, or what came of
/// reading it.
pub fn live_bank(cpu: &mut Cpu, bytes: Result<Vec<u8>, String>) {
    if let Some(fm) = cpu.host.audio.midi.fm.as_mut() {
        println!("{}", fm.bank(bytes));
    }
}

/// Without both of its banks FM can't play, and the soundfont does. The banks may
/// come after the first messages, so FM hears those too.
fn send_live(midi: &mut Midi, bytes: &[u8]) {
    midi.live = true;
    let messages = parse_messages(bytes);
    if let Some(fm) = midi.fm.as_mut() {
        messages.iter().for_each(|message| fm.message(*message));
        let Some(problem) = fm.problem() else { return };
        if !midi.fell_back && messages.iter().any(|message| message[0] & 0xf0 == 0x90) {
            println!("FM music can't play, so the soundfont does: {problem}");
            midi.fell_back = true;
        }
    }
    if midi.synth.is_none() {
        midi.synth = synthesizer();
    }
    let Some(synth) = midi.synth.as_mut() else { return };
    for [status, first, second] in messages {
        synth.process_midi_message((status & 0xf) as i32, (status & 0xf0) as i32, first as i32, second as i32);
    }
}

/// Silences the synthesizer and puts its channels back, when the card is reset.
pub fn live_reset(cpu: &mut Cpu) {
    if let Some(synth) = cpu.host.audio.midi.synth.as_mut() {
        synth.reset();
    }
}

/// Adds the sound of the live synthesizer, or of the FM card, to the mix.
fn mix_live(midi: &mut Midi, mix: &mut [f32]) -> f32 {
    let Midi { synth, fm, left, right, live: true, .. } = midi else { return 0.0 };
    let frames = mix.len() / 2;
    left.resize(frames, 0.0);
    right.resize(frames, 0.0);
    let gain = match (fm.as_mut().filter(|fm| fm.problem().is_none()), synth) {
        (Some(fm), _) => {
            fm.render(&mut left[..], &mut right[..]);
            1.0
        }
        (None, Some(synth)) => {
            synth.render(&mut left[..], &mut right[..]);
            LEVEL
        }
        (None, None) => return 0.0,
    };
    let mut peak = 0f32;
    for (index, output) in mix.chunks_exact_mut(2).enumerate() {
        let (l, r) = (left[index] * gain, right[index] * gain);
        output[0] += l;
        output[1] += r;
        peak = peak.max(l.abs()).max(r.abs());
    }
    peak
}

fn synthesizer() -> Option<Synthesizer> {
    let bank = SoundFont::new(&mut &SOUND_BANK[..]).map_err(|error| println!("the MIDI sound bank can't be read: {error:?}")).ok()?;
    Synthesizer::new(&Arc::new(bank), &SynthesizerSettings::new(RATE)).map_err(|error| println!("the MIDI synthesizer can't start: {error:?}")).ok()
}

impl Stream {
    fn samples_per_tick(&self) -> f64 {
        self.tempo as f64 / 1_000_000.0 / self.division.max(1) as f64 * RATE as f64
    }

    /// Owes the game a callback with this message about a buffer.
    fn owe(&self, owed: &mut Vec<(u32, u32, u32, u32, u32)>, message: u32, header: u32) {
        owed.push((self.kind, self.callback, self.handle, message, header));
        let _ = self.instance;
    }

    /// Marks every queued buffer done, as stopping or resetting does.
    fn return_all(&mut self, cpu: &mut Cpu, owed: &mut Vec<(u32, u32, u32, u32, u32)>) {
        while let Some(header) = self.queue.pop_front() {
            let flags = cpu.r32(header + HEADER_FLAGS);
            cpu.w32(header + HEADER_FLAGS, (flags | MHDR_DONE) & !MHDR_INQUEUE);
            self.owe(owed, MOM_DONE, header);
        }
        self.at = 0;
        self.waiting = None;
    }
}

/// Plays one event of the first buffer, and moves past it.
fn play_event(cpu: &mut Cpu, stream: &mut Stream, synth: &mut Option<Synthesizer>, owed: &mut Vec<(u32, u32, u32, u32, u32)>, header: u32) {
    let data = cpu.r32(header);
    let event = cpu.r32(data + stream.at + 8);
    let size = if event & MEVT_F_LONG != 0 { 12 + ((event & 0xff_ffff) + 3 & !3) } else { 12 };
    match event >> 24 & 0x3f {
        MEVT_SHORTMSG if event & MEVT_F_LONG == 0 => {
            if let Some(synth) = synth.as_mut() {
                let status = (event & 0xff) as i32;
                synth.process_midi_message(status & 0xf, status & 0xf0, (event >> 8 & 0x7f) as i32, (event >> 16 & 0x7f) as i32);
            }
        }
        MEVT_TEMPO if event & MEVT_F_LONG == 0 => stream.tempo = (event & 0xff_ffff).max(1),
        // System exclusive messages, comments and versions change nothing here.
        _ => {}
    }
    if event & MEVT_F_CALLBACK != 0 {
        cpu.w32(header + HEADER_OFFSET, stream.at);
        stream.owe(owed, MOM_POSITIONCB, header);
    }
    stream.at += size;
    stream.waiting = None;
}

/// Adds `mix` (interleaved stereo) worth of music, playing the events that
/// fall in it, and returns its loudest sample.
pub fn mix(cpu: &mut Cpu, mix: &mut [f32]) -> f32 {
    let mut midi = std::mem::take(&mut cpu.host.audio.midi);
    let frames = mix.len() / 2;
    let mut peak = 0f32;
    if let Some(mut stream) = midi.stream.take() {
        midi.left.resize(frames, 0.0);
        midi.right.resize(frames, 0.0);
        let mut done = 0;
        while done < frames {
            let mut run = frames - done;
            if stream.playing {
                if let Some(&header) = stream.queue.front() {
                    let data = cpu.r32(header);
                    if stream.at + 12 > cpu.r32(header + HEADER_LENGTH) {
                        // The buffer is played out: the game gets it back.
                        let flags = cpu.r32(header + HEADER_FLAGS);
                        cpu.w32(header + HEADER_FLAGS, (flags | MHDR_DONE) & !MHDR_INQUEUE);
                        stream.owe(&mut midi.owed, MOM_DONE, header);
                        stream.queue.pop_front();
                        stream.at = 0;
                        stream.waiting = None;
                        continue;
                    }
                    let ticks = *stream.waiting.get_or_insert(cpu.r32(data + stream.at) as f64);
                    let samples = ticks * stream.samples_per_tick();
                    if samples < 0.5 {
                        play_event(cpu, &mut stream, &mut midi.synth, &mut midi.owed, header);
                        continue;
                    }
                    run = run.min(samples.ceil() as usize);
                    stream.waiting = Some((ticks - run as f64 / stream.samples_per_tick()).max(0.0));
                }
            }
            if let Some(synth) = midi.synth.as_mut() {
                synth.render(&mut midi.left[done..done + run], &mut midi.right[done..done + run]);
            }
            done += run;
        }
        if midi.synth.is_some() {
            let (left_gain, right_gain) = midi.volume.unwrap_or((1.0, 1.0));
            for (index, output) in mix.chunks_exact_mut(2).enumerate() {
                let (left, right) = (midi.left[index] * LEVEL * left_gain, midi.right[index] * LEVEL * right_gain);
                output[0] += left;
                output[1] += right;
                peak = peak.max(left.abs()).max(right.abs());
            }
        }
        midi.stream = Some(stream);
    }
    if midi.stream.is_none() {
        peak = peak.max(mix_song(&mut midi, mix));
    }
    if midi.stream.is_none() && midi.song.is_none() {
        peak = peak.max(mix_live(&mut midi, mix));
    }
    cpu.host.audio.midi = midi;
    peak
}

const SAMPLES_PER_TICK: f64 = RATE as f64 / super::xmidi::TICKS_PER_SECOND;

/// Plays the events of the song that fall in `mix`, and adds its sound.
fn mix_song(midi: &mut Midi, mix: &mut [f32]) -> f32 {
    let Midi { synth: Some(synth), song: Some(playing), left, right, .. } = midi else { return 0.0 };
    let frames = mix.len() / 2;
    left.resize(frames, 0.0);
    right.resize(frames, 0.0);
    let mut done = 0;
    while done < frames {
        let mut run = frames - done;
        if playing.playing && !playing.done {
            loop {
                let note_end = playing.sounding.iter().map(|sounding| sounding.0).fold(f64::INFINITY, f64::min);
                let event = playing.song.events.get(playing.next).map_or(f64::INFINITY, |(time, _)| *time as f64);
                let end = playing.song.length as f64;
                let next = note_end.min(event).min(end);
                if next > playing.now {
                    run = run.min(((next - playing.now) * SAMPLES_PER_TICK).ceil().max(1.0) as usize);
                    break;
                }
                if note_end <= playing.now {
                    let now = playing.now;
                    playing.sounding.retain(|&(ends, channel, note)| {
                        if ends <= now {
                            synth.process_midi_message(channel as i32, 0x80, note as i32, 0);
                        }
                        ends > now
                    });
                } else if event <= playing.now {
                    match playing.song.events[playing.next].1 {
                        super::xmidi::Event::Message(status, first, second) => {
                            synth.process_midi_message((status & 0xf) as i32, (status & 0xf0) as i32, first as i32, second as i32);
                        }
                        super::xmidi::Event::Note(status, note, velocity, length) => {
                            let channel = status & 0xf;
                            synth.process_midi_message(channel as i32, 0x90, note as i32, velocity as i32);
                            playing.sounding.push((playing.now + length as f64, channel, note));
                        }
                    }
                    playing.next += 1;
                } else {
                    // The end: again, or done.
                    synth.note_off_all(false);
                    playing.sounding.clear();
                    match playing.repeats {
                        Some(0) => playing.done = true,
                        Some(left) => playing.repeats = Some(left - 1),
                        None => {}
                    }
                    if playing.done || playing.song.length == 0 {
                        playing.done = true;
                        break;
                    }
                    playing.next = 0;
                    playing.now = 0.0;
                }
            }
            if playing.playing && !playing.done {
                playing.now += run as f64 / SAMPLES_PER_TICK;
            }
        }
        synth.render(&mut left[done..done + run], &mut right[done..done + run]);
        done += run;
    }
    let mut peak = 0f32;
    for (index, output) in mix.chunks_exact_mut(2).enumerate() {
        if let Some((target, step)) = playing.fade {
            playing.volume = if playing.volume < target { (playing.volume + step).min(target) } else { (playing.volume - step).max(target) };
            if playing.volume == target {
                playing.fade = None;
            }
        }
        let gain = LEVEL * playing.volume;
        let (left, right) = (left[index] * gain, right[index] * gain);
        output[0] += left;
        output[1] += right;
        peak = peak.max(left.abs()).max(right.abs());
    }
    peak
}

/// For mods playing a DOS game's XMIDI music (as Miles did): a song to play,
/// from its start, once, when `song_start` comes.
pub fn song_load(cpu: &mut Cpu, song: super::xmidi::Song) {
    let midi = &mut cpu.host.audio.midi;
    if midi.synth.is_none() {
        midi.synth = synthesizer();
    }
    let volume = midi.song.as_ref().map_or(1.0, |playing| playing.volume);
    midi.song = Some(Playing { song, next: 0, now: 0.0, sounding: Vec::new(), playing: false, repeats: Some(0), volume, fade: None, done: true });
}

fn song_mut(cpu: &mut Cpu) -> Option<(&mut Playing, &mut Option<Synthesizer>)> {
    let midi = &mut cpu.host.audio.midi;
    midi.song.as_mut().map(|playing| (playing, &mut midi.synth))
}

/// Plays the song from its start, with the synthesizer's channels reset.
pub fn song_start(cpu: &mut Cpu) {
    if let Some((playing, synth)) = song_mut(cpu) {
        if let Some(synth) = synth.as_mut() {
            synth.reset();
        }
        (playing.next, playing.now, playing.playing, playing.done) = (0, 0.0, true, false);
        playing.sounding.clear();
    }
}

/// Pauses the song, or plays on from where it paused.
pub fn song_pause(cpu: &mut Cpu, paused: bool) {
    if let Some((playing, synth)) = song_mut(cpu) {
        playing.playing = !paused;
        if paused {
            if let Some(synth) = synth.as_mut() {
                synth.note_off_all(false);
            }
            // The notes that were cut off don't end again later.
            playing.sounding.clear();
        }
    }
}

/// Ends the song for good.
pub fn song_end(cpu: &mut Cpu) {
    song_pause(cpu, true);
    if let Some((playing, _)) = song_mut(cpu) {
        playing.done = true;
    }
}

/// How many times the song plays, or 0 for ever.
pub fn song_plays(cpu: &mut Cpu, plays: u32) {
    if let Some((playing, _)) = song_mut(cpu) {
        playing.repeats = plays.checked_sub(1);
    }
}

/// Loudness from 0 to 1, reached over `milliseconds`.
pub fn song_volume(cpu: &mut Cpu, volume: f32, milliseconds: u32) {
    if let Some((playing, _)) = song_mut(cpu) {
        let volume = volume.clamp(0.0, 1.0);
        if milliseconds == 0 {
            (playing.volume, playing.fade) = (volume, None);
        } else {
            let samples = milliseconds as f32 * RATE as f32 / 1000.0;
            playing.fade = Some((volume, ((volume - playing.volume).abs() / samples).max(f32::EPSILON)));
        }
    }
}

/// Whether the song is playing, and whether it has ended.
pub fn song_state(cpu: &mut Cpu) -> (bool, bool) {
    song_mut(cpu).map_or((false, true), |(playing, _)| (playing.playing && !playing.done, playing.done))
}

/// Makes the calls the game is owed, after mixing, when the stream is back in
/// place for any call the game makes in return.
pub fn deliver(cpu: &mut Cpu) {
    let owed = std::mem::take(&mut cpu.host.audio.midi.owed);
    let instance = cpu.host.audio.midi.stream.as_ref().map_or(0, |stream| stream.instance);
    for (kind, callback, handle, message, header) in owed {
        match kind {
            CALLBACK_FUNCTION if callback != 0 => {
                super::call_guest(cpu, callback, &[handle, message, instance, header, 0]);
            }
            CALLBACK_WINDOW if callback != 0 => cpu.host.messages.push_back((message, handle, header)),
            _ => {}
        }
    }
}

fn stream_mut(cpu: &mut Cpu, handle: u32) -> Option<&mut Stream> {
    cpu.host.audio.midi.stream.as_mut().filter(|stream| stream.handle == handle)
}

pub fn open(cpu: &mut Cpu, out: u32, callback: u32, instance: u32, flags: u32) -> u32 {
    if cpu.host.audio.midi.stream.is_some() {
        const MMSYSERR_ALLOCATED: u32 = 4;
        return MMSYSERR_ALLOCATED;
    }
    if cpu.host.audio.midi.synth.is_none() {
        cpu.host.audio.midi.synth = synthesizer();
    }
    let handle = cpu.host.handle();
    cpu.w32(out, handle);
    cpu.host.audio.midi.stream = Some(Stream {
        handle,
        callback,
        instance,
        kind: flags & CALLBACK_TYPE,
        division: DEFAULT_DIVISION,
        tempo: DEFAULT_TEMPO,
        queue: VecDeque::new(),
        at: 0,
        waiting: None,
        playing: false,
    });
    0
}

pub fn close(cpu: &mut Cpu, handle: u32) -> u32 {
    let Some(stream) = stream_mut(cpu, handle) else { return MMSYSERR_INVALHANDLE };
    if !stream.queue.is_empty() {
        return MIDIERR_STILLPLAYING;
    }
    cpu.host.audio.midi.stream = None;
    if let Some(synth) = cpu.host.audio.midi.synth.as_mut() {
        synth.reset();
    }
    0
}

pub fn property(cpu: &mut Cpu, handle: u32, data: u32, flags: u32) -> u32 {
    let value = cpu.r32(data + 4);
    let Some(stream) = stream_mut(cpu, handle) else { return MMSYSERR_INVALHANDLE };
    let field = if flags & MIDIPROP_TIMEDIV != 0 {
        &mut stream.division
    } else if flags & MIDIPROP_TEMPO != 0 {
        &mut stream.tempo
    } else {
        return 0;
    };
    if flags & MIDIPROP_SET != 0 {
        *field = value.max(1);
    } else {
        let value = *field;
        cpu.w32(data + 4, value);
    }
    0
}

pub fn out(cpu: &mut Cpu, handle: u32, header: u32) -> u32 {
    let flags = cpu.r32(header + HEADER_FLAGS);
    cpu.w32(header + HEADER_FLAGS, (flags | MHDR_INQUEUE | MHDR_ISSTRM) & !MHDR_DONE);
    let Some(stream) = stream_mut(cpu, handle) else { return MMSYSERR_INVALHANDLE };
    stream.queue.push_back(header);
    0
}

pub fn set_playing(cpu: &mut Cpu, handle: u32, playing: bool) -> u32 {
    let Some(stream) = stream_mut(cpu, handle) else { return MMSYSERR_INVALHANDLE };
    stream.playing = playing;
    if !playing {
        if let Some(synth) = cpu.host.audio.midi.synth.as_mut() {
            synth.note_off_all(false);
        }
    }
    0
}

/// `midiStreamStop` and `midiOutReset`: silence, and every buffer back to the
/// game, which Windows reports at once.
pub fn stop(cpu: &mut Cpu, handle: u32, reset: bool) -> u32 {
    let Some(mut stream) = cpu.host.audio.midi.stream.take() else { return MMSYSERR_INVALHANDLE };
    if stream.handle != handle {
        cpu.host.audio.midi.stream = Some(stream);
        return MMSYSERR_INVALHANDLE;
    }
    let mut owed = std::mem::take(&mut cpu.host.audio.midi.owed);
    stream.return_all(cpu, &mut owed);
    stream.playing = false;
    cpu.host.audio.midi.owed = owed;
    cpu.host.audio.midi.stream = Some(stream);
    if let Some(synth) = cpu.host.audio.midi.synth.as_mut() {
        synth.note_off_all(true);
        if reset {
            synth.reset_all_controllers();
        }
    }
    deliver(cpu);
    0
}

pub fn set_volume(cpu: &mut Cpu, volume: u32) -> u32 {
    let (left, right) = (volume & 0xffff, volume >> 16);
    cpu.host.audio.midi.volume = Some((left as f32 / 65535.0, right as f32 / 65535.0));
    0
}

pub fn volume(cpu: &mut Cpu, at: u32) -> u32 {
    let (left, right) = cpu.host.audio.midi.volume.unwrap_or((1.0, 1.0));
    let value = (left * 65535.0) as u32 | ((right * 65535.0) as u32) << 16;
    cpu.w32(at, value);
    0
}

/// `midiOutGetDevCapsA`: one synthesizer with volume and streams, so games
/// that check show their music volume control.
pub fn capabilities(cpu: &mut Cpu, at: u32, size: u32) -> u32 {
    const MOD_SWSYNTH: u16 = 7;
    const MIDICAPS_VOLUME: u32 = 1;
    const MIDICAPS_LRVOLUME: u32 = 2;
    const MIDICAPS_STREAM: u32 = 8;
    const VOICES: u16 = 64;
    let mut caps = [0u8; 0x34];
    let name = b"SoundFont Synthesizer";
    caps[8..8 + name.len()].copy_from_slice(name);
    caps[0x28..0x2a].copy_from_slice(&MOD_SWSYNTH.to_le_bytes());
    caps[0x2a..0x2c].copy_from_slice(&VOICES.to_le_bytes());
    caps[0x2c..0x2e].copy_from_slice(&VOICES.to_le_bytes());
    caps[0x2e..0x30].copy_from_slice(&0xffffu16.to_le_bytes());
    caps[0x30..0x34].copy_from_slice(&(MIDICAPS_VOLUME | MIDICAPS_LRVOLUME | MIDICAPS_STREAM).to_le_bytes());
    let size = size.min(caps.len() as u32);
    cpu.bytes_mut(at, size).copy_from_slice(&caps[..size as usize]);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarter_note_at_the_default_tempo_lasts_half_a_second() {
        let stream = Stream { handle: 1, callback: 0, instance: 0, kind: 0, division: 96, tempo: DEFAULT_TEMPO, queue: VecDeque::new(), at: 0, waiting: None, playing: true };
        let half_second = stream.samples_per_tick() * 96.0;
        assert!((half_second - RATE as f64 / 2.0).abs() < 1e-6);
    }

    #[test]
    fn midi_bytes_become_channel_messages() {
        // A note on, then another with running status, a program change (one data
        // byte), a pitch bend (two).
        let bytes = [0x93, 60, 100, 64, 90, 0xc2, 5, 0xe1, 0x00, 0x40];
        assert_eq!(parse_messages(&bytes), vec![[0x93, 60, 100], [0x93, 64, 90], [0xc2, 5, 0], [0xe1, 0, 0x40]]);
        // Exclusive data, real-time bytes and a cut-off message are skipped.
        assert_eq!(parse_messages(&[0xf0, 1, 2, 3, 0xf7, 0xf8, 0x80, 60, 0]), vec![[0x80, 60, 0]]);
        assert!(parse_messages(&[0x90, 60]).is_empty());
        assert!(parse_messages(&[]).is_empty());
        // Data bytes with no status in force are dropped.
        assert!(parse_messages(&[60, 100]).is_empty());
    }

    /// A second of three notes, as the live player that `midi` has plays them.
    fn chord(midi: &mut Midi) -> Vec<f32> {
        send_live(midi, &[0xc0, 0, 0x90, 60, 100, 64, 100, 67, 100]);
        let mut mix = vec![0.0; 2 * RATE as usize];
        mix_live(midi, &mut mix);
        mix
    }

    fn loudness(mix: &[f32]) -> f32 {
        (mix.iter().map(|sample| sample * sample).sum::<f32>() / mix.len() as f32).sqrt()
    }

    /// Two banks of 128 instruments with a middling organ sound, no game data.
    fn fm_with_banks() -> Box<FmMusic> {
        let mut record = [0u8; 30];
        for operator in [2, 15] {
            record[operator + 1] = 1;
            record[operator + 3] = 15;
            record[operator + 5] = 1;
            record[operator + 7] = 10;
        }
        record[2 + 8] = 30;
        let mut fm = Box::<FmMusic>::default();
        for _ in 0..2 {
            fm.bank(Ok(super::super::bnk::tests::file(&[(60, record); 128])));
        }
        fm
    }

    #[test]
    fn fm_plays_live_messages_only_when_chosen_and_near_the_soundfonts_loudness() {
        let mut soundfont = Midi::default();
        let usual = loudness(&chord(&mut soundfont));
        assert!(soundfont.synth.is_some() && usual > 0.0);

        let mut midi = Midi { fm: Some(fm_with_banks()), ..Midi::default() };
        let fm = loudness(&chord(&mut midi));
        assert!(midi.synth.is_none() && !midi.fell_back, "the soundfont isn't even loaded");
        let ratio = fm / usual;
        assert!((0.4..4.0).contains(&ratio), "FM is {ratio} times as loud ({fm} and {usual})");
    }

    #[test]
    fn fm_without_its_banks_leaves_the_music_to_the_soundfont() {
        let mut soundfont = Midi::default();
        let usual = chord(&mut soundfont);
        let mut midi = Midi { fm: Some(Box::default()), ..Midi::default() };
        // A message before any note says nothing yet: the banks may still come.
        send_live(&mut midi, &[0xc0, 0]);
        assert!(!midi.fell_back);
        assert_eq!(chord(&mut midi), usual, "the same sound as without the choice");
        assert!(midi.fell_back);
        // Banks that come later are played.
        midi.fm = Some(fm_with_banks());
        assert_ne!(chord(&mut midi), usual);
    }

    #[test]
    fn the_built_in_bank_loads() {
        assert!(synthesizer().is_some());
    }
}
