//! Sound: DirectSound buffers and CD music, mixed in software and sent to SDL3.
//! Time decides how much to mix, so buffers finish with or without a device.

use crate::cpu::{Cpu, GuestFn};
use crate::host::{ddraw, table};
use crate::sys;
use lewton::inside_ogg::OggStreamReader;
use std::collections::{HashMap, VecDeque};
use std::ffi::{c_int, c_void};
use std::time::{Duration, Instant};

const DS_OK: u32 = 0;
const MIX_RATE: f64 = 44_100.0;
const MAX_MIX_SECONDS: f64 = 0.25;
/// Frames of silence put ahead of the sound when the device has run dry (46 ms),
/// so that late and uneven rounds don't leave it waiting.
const CUSHION: usize = 2048;
/// With this many frames waiting at the device, new sound is dropped.
const MOST_QUEUED: usize = 4 * CUSHION;
const FORMAT_F32: u32 = 0x8120;
const PLAYBACK_DEVICE: u32 = 0xffff_ffff;
const INIT_AUDIO: u32 = 0x10;
const MUSIC_LEVEL: f32 = 0.7;
const MIN_VOLUME: f64 = -10_000.0;
const STATUS_PLAYING: u32 = 1;
const STATUS_LOOPING: u32 = 4;
const PLAY_LOOPING: u32 = 1;
const BUFFER_PRIMARY: u32 = 1;
const MCI_OPEN: u32 = 0x803;
const MCI_PLAY: u32 = 0x806;
const MCI_STOP: u32 = 0x808;
const MCI_STATUS: u32 = 0x814;
const MCI_DEVICE: u32 = 1;
const MM_MCINOTIFY: u32 = 0x3b9;
const MCI_NOTIFY_SUCCESSFUL: u32 = 1;

type Pointer = *mut c_void;

#[derive(Clone, Copy, Default)]
struct Buffer {
    data: u32,
    size: u32,
    channels: u32,
    bits: u32,
    frequency: f64,
    volume: f64,
    pan: f64,
    playing: bool,
    looping: bool,
    position: f64,
    /// References the game holds. The last `Release` stops and frees it.
    references: u32,
    /// Plays still to come after this one, for a sound that repeats a
    /// number of times (see `voice_start`).
    repeats: u32,
}

/// Where a track's sound comes from: an Ogg file, or the audio sectors of a
/// disc image, which are 16-bit stereo at 44.1 kHz, with the bytes still
/// to play.
enum Source {
    Ogg(OggStreamReader<std::fs::File>),
    Raw(std::io::BufReader<std::fs::File>, u64),
}

impl Source {
    /// The next samples, interleaved, or `None` at the end.
    fn next(&mut self) -> Option<Vec<i16>> {
        match self {
            Source::Ogg(reader) => reader.read_dec_packet_itl().ok().flatten(),
            Source::Raw(file, left) => {
                use std::io::Read;
                let mut bytes = vec![0u8; (*left).min(super::cue::AUDIO_SECTOR * 4) as usize];
                if bytes.is_empty() || file.read_exact(&mut bytes).is_err() {
                    return None;
                }
                *left -= bytes.len() as u64;
                Some(bytes.chunks_exact(2).map(|pair| i16::from_le_bytes([pair[0], pair[1]])).collect())
            }
        }
    }
}

struct Music {
    reader: Source,
    samples: VecDeque<f32>,
    channels: usize,
    rate: f64,
    fraction: f64,
    track: u32,
    last_track: u32,
}

/// What an emulated sound card plays (see `soundcard`): the frames of the blocks
/// its DMA has finished, at the rate the card was set to.
#[derive(Default)]
struct Pcm {
    frames: VecDeque<(f32, f32)>,
    rate: f64,
    fraction: f64,
}

pub struct Audio {
    pcm: Pcm,
    buffers: HashMap<u32, Buffer>,
    /// Buffers freed since the start, for the heap log line.
    freed: u64,
    device_vtable: u32,
    buffer_vtable: u32,
    stream: Pointer,
    put_data: Option<unsafe extern "C" fn(Pointer, *const c_void, c_int) -> bool>,
    /// The bytes put and not yet taken by the device.
    queued: Option<unsafe extern "C" fn(Pointer) -> c_int>,
    last_mix: Instant,
    music: Option<Music>,
    /// The loudest sample since the last `audio` script step, for headless checks.
    pub peak: f32,
    pub peak_music: f32,
    /// The CD line's volume in the mixer, from 0 to `MIXER_MAXIMUM`, which
    /// scales the music as it did the CD's output.
    music_volume: u32,
    /// MIDI music, played by a synthesizer: see `midi`.
    pub midi: super::midi::Midi,
    /// For the script's `record` step: the file, the frames still wanted, and
    /// the mix so far.
    pub recording: Option<(String, usize, Vec<f32>)>,
    /// The device has been opened, or tried.
    stream_tried: bool,
}

/// Sounds a mod plays from the game's memory, such as Miles' samples in a
/// DOS game: the mixer's buffers, under a key of the mod's choosing that no
/// DirectSound buffer has, such as the address of the game's handle.
///
/// Sets what a voice plays: `data` in the game's memory, `size` bytes of
/// `channels` channels of `bits`-bit samples (8-bit ones unsigned), at
/// `rate` a second. It stops the voice.
pub fn voice_set(cpu: &mut Cpu, key: u32, data: u32, size: u32, channels: u32, bits: u32, rate: u32) {
    let buffer = buffer_mut(cpu, key);
    *buffer = Buffer { data, size, channels: channels.max(1), bits, frequency: rate.max(1) as f64, volume: buffer.volume, pan: buffer.pan, references: 1, ..Buffer::default() };
}

pub fn voice_rate(cpu: &mut Cpu, key: u32, rate: u32) {
    buffer_mut(cpu, key).frequency = rate.max(1) as f64;
}

/// Loudness from 0 to 1, and place from -1 (left) to 1 (right).
pub fn voice_level(cpu: &mut Cpu, key: u32, volume: f32, pan: f32) {
    let buffer = buffer_mut(cpu, key);
    buffer.volume = if volume <= 0.0 { MIN_VOLUME } else { (2000.0 * (volume as f64).log10()).max(MIN_VOLUME) };
    // The buffer quietens the far side by hundredths of a decibel.
    let far = (1.0 - pan.abs()).max(0.0001) as f64;
    buffer.pan = (2000.0 * far.log10()).max(MIN_VOLUME) * if pan > 0.0 { -1.0 } else { 1.0 };
}

/// Plays a voice from its start, `plays` times, or for ever with 0.
pub fn voice_start(cpu: &mut Cpu, key: u32, plays: u32) {
    open_stream(&mut cpu.host.audio);
    let buffer = buffer_mut(cpu, key);
    buffer.position = 0.0;
    buffer.looping = plays == 0;
    buffer.repeats = plays.saturating_sub(1);
    buffer.playing = buffer.data != 0 && buffer.size != 0;
}

pub fn voice_stop(cpu: &mut Cpu, key: u32) {
    buffer_mut(cpu, key).playing = false;
}

pub fn voice_playing(cpu: &mut Cpu, key: u32) -> bool {
    cpu.host.audio.buffers.get(&key).is_some_and(|buffer| buffer.playing)
}

pub fn voice_remove(cpu: &mut Cpu, key: u32) {
    cpu.host.audio.buffers.remove(&key);
}

/// The frames of raw sound-card samples: `channels` of them to a frame, each `bits`
/// wide (8-bit ones unsigned, 16-bit ones signed, little-endian). A sound card's
/// DMA buffer holds them like that.
pub fn decode_frames(channels: u32, bits: u32, bytes: &[u8]) -> Vec<(f32, f32)> {
    let channels = channels.max(1) as usize;
    let width = if bits >= 16 { 2 } else { 1 };
    let sample = |at: usize| -> f32 {
        if width == 1 {
            (bytes[at] as f32 - 128.0) / 128.0
        } else {
            i16::from_le_bytes([bytes[at], bytes[at + 1]]) as f32 / 32768.0
        }
    };
    let frame = channels * width;
    (0..bytes.len() / frame)
        .map(|n| {
            let left = sample(n * frame);
            (left, if channels > 1 { sample(n * frame + width) } else { left })
        })
        .collect()
}

/// Queues the frames a sound card finished playing, to be heard at `rate` a second.
/// A change of rate keeps what is queued, which plays at the new one.
pub fn pcm_push(cpu: &mut Cpu, rate: u32, frames: Vec<(f32, f32)>) {
    open_stream(&mut cpu.host.audio);
    let pcm = &mut cpu.host.audio.pcm;
    pcm.rate = rate.max(1) as f64;
    pcm.frames.extend(frames);
}

/// The frames the sound card's queue still has to play.
pub fn pcm_queued(cpu: &Cpu) -> usize {
    cpu.host.audio.pcm.frames.len()
}

/// Drops the oldest frames of the sound card's queue beyond `most`.
pub fn pcm_keep_newest(cpu: &mut Cpu, most: usize) {
    let frames = &mut cpu.host.audio.pcm.frames;
    let beyond = frames.len().saturating_sub(most);
    frames.drain(..beyond);
}

/// Drops what the sound card's queue holds, when the card stops.
pub fn pcm_clear(cpu: &mut Cpu) {
    cpu.host.audio.pcm.frames.clear();
    cpu.host.audio.pcm.fraction = 0.0;
}

/// Adds the sound card's queue to the mix, at its rate, read between its frames as
/// the shared rule says (`recomp_host::sound::between`): holding each frame mirrored
/// the game's 22050 Hz sound into a whine, 37 dB under it (2026-12-23). The last
/// frame of the queue is held, as what follows it isn't known yet.
fn mix_pcm(pcm: &mut Pcm, mix: &mut [f32], peak: &mut f32) {
    let step = pcm.rate / MIX_RATE;
    for output in mix.chunks_exact_mut(2) {
        let Some(&here) = pcm.frames.front() else {
            pcm.fraction = 0.0;
            break;
        };
        let next = pcm.frames.get(1).copied().unwrap_or(here);
        let at = |frame: u32| if frame == 0 { here } else { next };
        let left = recomp_host::sound::between(|frame| at(frame).0, pcm.fraction, f64::MAX, false);
        let right = recomp_host::sound::between(|frame| at(frame).1, pcm.fraction, f64::MAX, false);
        output[0] += left;
        output[1] += right;
        *peak = peak.max(left.abs());
        pcm.fraction += step;
        while pcm.fraction >= 1.0 && !pcm.frames.is_empty() {
            pcm.fraction -= 1.0;
            pcm.frames.pop_front();
        }
    }
}

/// Writes interleaved stereo at the mixer's rate as a 16-bit WAV file.
fn write_wav(path: &str, samples: &[f32]) {
    let data: Vec<u8> = samples.iter().flat_map(|sample| ((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect();
    let rate = MIX_RATE as u32;
    let mut file = Vec::with_capacity(44 + data.len());
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&2u16.to_le_bytes());
    file.extend_from_slice(&rate.to_le_bytes());
    file.extend_from_slice(&(rate * 4).to_le_bytes());
    file.extend_from_slice(&4u16.to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&(data.len() as u32).to_le_bytes());
    file.extend_from_slice(&data);
    match std::fs::write(path, file) {
        Ok(()) => println!("sound saved as {path}"),
        Err(error) => println!("sound not saved as {path}: {error}"),
    }
}

/// Starts recording what's mixed, for `seconds`, into `path`.
pub fn record(cpu: &mut Cpu, path: String, seconds: f64) {
    cpu.host.audio.recording = Some((path, (seconds * MIX_RATE) as usize, Vec::new()));
}

impl Audio {
    /// For the heap log line: the sound buffers and the guest memory of their samples.
    /// (The DOS program's voices count too; their samples are in its own memory.)
    pub fn held(&self) -> String {
        let bytes: u64 = self.buffers.values().filter(|b| b.data != 0).map(|b| b.size as u64).sum();
        format!("{} sound buffers ({} MiB; {} freed so far)", self.buffers.len(), bytes >> 20, self.freed)
    }
}

/// One reference fewer; at none the buffer stops and its samples and object are
/// freed, as DirectSound frees them. Until 2026-12-11 the buffer only left the
/// table and its samples stayed on the game's heap (Drakan's copy: 241 buffers,
/// 13 MiB, after some level loads). A buffer already gone has nothing to free.
fn release_buffer(cpu: &mut Cpu, this: u32) -> u32 {
    let audio = &mut cpu.host.audio;
    let Some(buffer) = audio.buffers.get_mut(&this) else { return 0 };
    buffer.references = buffer.references.saturating_sub(1);
    let left = buffer.references;
    if left == 0 {
        let removed = audio.buffers.remove(&this).unwrap();
        audio.freed += 1;
        if removed.data != 0 {
            cpu.release(removed.data);
        }
        cpu.release(this);
    }
    left
}

impl Default for Audio {
    fn default() -> Audio {
        Audio {
            pcm: Pcm::default(),
            buffers: HashMap::new(),
            freed: 0,
            device_vtable: 0,
            buffer_vtable: 0,
            stream: std::ptr::null_mut(),
            put_data: None,
            queued: None,
            last_mix: Instant::now(),
            music: None,
            peak: 0.0,
            peak_music: 0.0,
            // A game that never sets it plays its music as loud as the CD was.
            music_volume: MIXER_MAXIMUM,
            midi: super::midi::Midi::default(),
            recording: None,
            stream_tried: false,
        }
    }
}

macro_rules! method {
    ($offset:expr, $arguments:expr, |$cpu:ident| $body:block) => {
        ($offset, $arguments, (|$cpu: &mut Cpu| { let result: u32 = $body; $cpu.finish(result, $arguments); }) as GuestFn)
    };
}

fn buffer_mut<'a>(cpu: &'a mut Cpu, at: u32) -> &'a mut Buffer {
    cpu.host.audio.buffers.entry(at).or_default()
}

/// Opens the sound device, once. A Windows game's DirectSound did it; a DOS
/// game has none, so the mixer does it on its first round too.
fn open_stream(audio: &mut Audio) {
    if std::mem::replace(&mut audio.stream_tried, true) || std::env::var_os("RECOMP_HEADLESS").is_some() {
        return;
    }
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return;
        }
        let find = |name: &str| sys::symbol(library, name);
        let init: unsafe extern "C" fn(u32) -> bool = std::mem::transmute(find("SDL_InitSubSystem"));
        if !init(INIT_AUDIO) {
            return;
        }
        let open: unsafe extern "C" fn(u32, *const [c_int; 3], Pointer, Pointer) -> Pointer = std::mem::transmute(find("SDL_OpenAudioDeviceStream"));
        let resume: unsafe extern "C" fn(Pointer) -> bool = std::mem::transmute(find("SDL_ResumeAudioStreamDevice"));
        let spec = [FORMAT_F32 as c_int, 2, MIX_RATE as c_int];
        let stream = open(PLAYBACK_DEVICE, &spec, std::ptr::null_mut(), std::ptr::null_mut());
        if !stream.is_null() {
            resume(stream);
            audio.stream = stream;
            audio.put_data = Some(std::mem::transmute(find("SDL_PutAudioStreamData")));
            audio.queued = Some(std::mem::transmute(find("SDL_GetAudioStreamQueued")));
        }
    }
}

fn create_buffer(cpu: &mut Cpu) -> u32 {
    let (description, out) = (cpu.arg(1), cpu.arg(2));
    let flags = cpu.r32(description + 4);
    let size = cpu.r32(description + 8);
    let format = cpu.r32(description + 16);
    let vtable = cpu.host.audio.buffer_vtable;
    let at = ddraw::object(cpu, vtable);
    let (channels, rate, bits) = if format != 0 {
        (cpu.r16(format + 2) as u32, cpu.r32(format + 4), cpu.r16(format + 14) as u32)
    } else {
        (2, 22_050, 16)
    };
    let data = if flags & BUFFER_PRIMARY != 0 { 0 } else { cpu.allocate(size.max(1)) };
    if data != 0 {
        // Silence: 8-bit samples are unsigned, so their middle is 128, and a
        // buffer of zeros played as far as the game never wrote is full scale.
        const SILENT_8_BIT: u8 = 0x80;
        cpu.fill(data, size, if bits == 8 { SILENT_8_BIT } else { 0 });
    }
    *buffer_mut(cpu, at) = Buffer { data, size, channels, bits, frequency: rate as f64, references: 1, ..Buffer::default() };
    cpu.w32(out, at);
    DS_OK
}

fn lock(cpu: &mut Cpu) -> u32 {
    let (this, offset, wanted, first, first_size, second, second_size) =
        (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5), cpu.arg(6));
    let buffer = *buffer_mut(cpu, this);
    let wanted = wanted.min(buffer.size);
    let offset = offset % buffer.size.max(1);
    let run = wanted.min(buffer.size - offset);
    cpu.w32(first, buffer.data + offset);
    cpu.w32(first_size, run);
    if second != 0 {
        cpu.w32(second, if wanted > run { buffer.data } else { 0 });
    }
    if second_size != 0 {
        cpu.w32(second_size, wanted - run);
    }
    DS_OK
}

fn build_tables(cpu: &mut Cpu) {
    if cpu.host.audio.device_vtable != 0 {
        return;
    }
    let common: [ddraw::Method; 2] = [method!(0x04, 1, |_cpu| { 1 }), method!(0x08, 1, |_cpu| { 0 })];
    let mut device = common.to_vec();
    device.extend([
        method!(0x0c, 4, |cpu| { create_buffer(cpu) }),
        method!(0x18, 3, |_cpu| { DS_OK }),
    ]);
    // A buffer counts its references: a game releases a sound it's done with,
    // such as a video's when the video ends or is skipped, and it must stop.
    let mut buffer = vec![
        method!(0x04, 1, |cpu| {
            let this = cpu.arg(0);
            let buffer = buffer_mut(cpu, this);
            buffer.references += 1;
            buffer.references
        }),
        method!(0x08, 1, |cpu| { let this = cpu.arg(0); release_buffer(cpu, this) }),
    ];
    buffer.extend([
        method!(0x10, 3, |cpu| {
            let (this, play, write) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let at = buffer_mut(cpu, this).position as u32;
            if play != 0 { cpu.w32(play, at); }
            if write != 0 { cpu.w32(write, at); }
            DS_OK
        }),
        method!(0x18, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).volume as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x1c, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).pan as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x20, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).frequency as u32; cpu.w32(at, value); DS_OK }),
        method!(0x24, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let buffer = *buffer_mut(cpu, this);
            let status = if buffer.playing { STATUS_PLAYING | if buffer.looping { STATUS_LOOPING } else { 0 } } else { 0 };
            cpu.w32(at, status);
            DS_OK
        }),
        method!(0x2c, 8, |cpu| { lock(cpu) }),
        method!(0x30, 4, |cpu| {
            let (this, flags) = (cpu.arg(0), cpu.arg(3));
            let buffer = buffer_mut(cpu, this);
            buffer.playing = true;
            buffer.looping = flags & PLAY_LOOPING != 0;
            DS_OK
        }),
        method!(0x34, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); buffer_mut(cpu, this).position = at as f64; DS_OK }),
        method!(0x3c, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); buffer_mut(cpu, this).volume = value as f64; DS_OK }),
        method!(0x40, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); buffer_mut(cpu, this).pan = value as f64; DS_OK }),
        method!(0x44, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1)); if value != 0 { buffer_mut(cpu, this).frequency = value as f64; } DS_OK }),
        method!(0x48, 1, |cpu| { let this = cpu.arg(0); buffer_mut(cpu, this).playing = false; DS_OK }),
        method!(0x4c, 5, |_cpu| { DS_OK }),
        method!(0x50, 1, |_cpu| { DS_OK }),
    ]);
    cpu.host.audio.device_vtable = ddraw::build_vtable(cpu, "IDirectSound", 11, &device);
    cpu.host.audio.buffer_vtable = ddraw::build_vtable(cpu, "IDirectSoundBuffer", 21, &buffer);
    open_stream(&mut cpu.host.audio);
}

fn sample_at(cpu: &Cpu, buffer: &Buffer, frame: u32, channel: u32) -> f32 {
    let channel = channel.min(buffer.channels.max(1) - 1);
    let width = buffer.bits / 8;
    let at = buffer.data + (frame * buffer.channels + channel) * width;
    if at + width > buffer.data + buffer.size {
        return 0.0;
    }
    if width == 1 {
        (cpu.r8(at) as f32 - 128.0) / 128.0
    } else {
        cpu.r16(at) as i16 as f32 / 32768.0
    }
}

/// The sound at `frame`, counted in fractions, read between the two frames around it
/// (`recomp_host::sound::between`).
fn sample_between(cpu: &Cpu, buffer: &Buffer, frame: f64, frames: f64, channel: u32) -> f32 {
    recomp_host::sound::between(|at| sample_at(cpu, buffer, at, channel), frame, frames, buffer.looping)
}

/// Adds one playing buffer to the mix, and moves its position on.
fn mix_buffer(cpu: &Cpu, buffer: &mut Buffer, mix: &mut [f32], peak: &mut f32) {
    let gain = 10f64.powf(buffer.volume.max(MIN_VOLUME) / 2000.0) as f32;
    // Panning quietens one side only.
    let left_gain = gain * 10f64.powf(-buffer.pan.max(0.0) / 2000.0) as f32;
    let right_gain = gain * 10f64.powf(buffer.pan.min(0.0) / 2000.0) as f32;
    let frame_size = (buffer.channels * buffer.bits / 8).max(1) as f64;
    let step = buffer.frequency / MIX_RATE;
    let frames = buffer.size as f64 / frame_size;
    let mut frame = buffer.position / frame_size;
    for output in mix.chunks_exact_mut(2) {
        if frame >= frames {
            if !buffer.looping && buffer.repeats > 0 {
                buffer.repeats -= 1;
            } else if !buffer.looping {
                buffer.playing = false;
                frame = 0.0;
                break;
            }
            frame -= frames;
        }
        let (left, right) = (sample_between(cpu, buffer, frame, frames, 0), sample_between(cpu, buffer, frame, frames, 1));
        output[0] += left * left_gain;
        output[1] += right * right_gain;
        *peak = peak.max(left.abs());
        frame += step;
    }
    buffer.position = frame * frame_size;
}

fn mix_music(music: &mut Music, volume: u32, mix: &mut [f32], peak: &mut f32) -> bool {
    let step = music.rate / MIX_RATE;
    let level = MUSIC_LEVEL * music_gain(volume);
    for output in mix.chunks_exact_mut(2) {
        while music.samples.len() < music.channels * 2 {
            match music.reader.next() {
                Some(packet) => music.samples.extend(packet.iter().map(|&s| s as f32 / 32768.0)),
                _ => return false,
            }
        }
        let left = music.samples[0];
        let right = music.samples[music.channels - 1];
        output[0] += left * level;
        output[1] += right * level;
        *peak = peak.max((left * level / MUSIC_LEVEL).abs());
        music.fraction += step;
        while music.fraction >= 1.0 {
            music.fraction -= 1.0;
            for _ in 0..music.channels {
                music.samples.pop_front();
            }
        }
    }
    true
}

/// The whole frames due since sound was made up to `last`, and the time they
/// reach. The rest of a frame is left for the next round: rounds come hundreds
/// of times a second, and dropping it each time made too little sound, which the
/// device filled with gaps. After a long stall only the last part is made.
fn frames_due(last: Instant, now: Instant) -> (usize, Instant) {
    let seconds = now.duration_since(last).as_secs_f64();
    if seconds > MAX_MIX_SECONDS {
        return ((MAX_MIX_SECONDS * MIX_RATE) as usize, now);
    }
    let frames = (seconds * MIX_RATE) as usize;
    (frames, last + Duration::from_secs_f64(frames as f64 / MIX_RATE))
}

/// What goes to a device that has `queued` frames waiting, when `frames` are
/// new: the frames of silence put ahead, and how many of the oldest new ones
/// are left out. A dry device has already played silence where a long stall's
/// sound belonged, so only the end of it follows: all of it would stay behind
/// as delay.
fn feed(queued: usize, frames: usize) -> (usize, usize) {
    if queued == 0 {
        (CUSHION, frames.saturating_sub(CUSHION))
    } else if queued >= MOST_QUEUED {
        (0, frames)
    } else {
        (0, 0)
    }
}

/// Mixes what time has passed, and sends it to the device if there is one.
pub fn pump(cpu: &mut Cpu) {
    open_stream(&mut cpu.host.audio);
    let now = Instant::now();
    let (frames, reached) = frames_due(cpu.host.audio.last_mix, now);
    if frames == 0 {
        return;
    }
    cpu.host.audio.last_mix = reached;
    let mut mix = vec![0f32; frames * 2];
    let mut peak = 0f32;
    let keys: Vec<u32> = cpu.host.audio.buffers.iter().filter(|(_, b)| b.playing && b.data != 0).map(|(k, _)| *k).collect();
    for key in keys {
        let mut buffer = cpu.host.audio.buffers[&key];
        mix_buffer(cpu, &mut buffer, &mut mix, &mut peak);
        cpu.host.audio.buffers.insert(key, buffer);
    }
    mix_pcm(&mut cpu.host.audio.pcm, &mut mix, &mut peak);
    cpu.host.audio.peak = cpu.host.audio.peak.max(peak);
    let mut music_peak = 0f32;
    if let Some(mut music) = cpu.host.audio.music.take() {
        if mix_music(&mut music, cpu.host.audio.music_volume, &mut mix, &mut music_peak) {
            cpu.host.audio.music = Some(music);
        } else if music.track + 1 < music.last_track {
            let (next, last) = (music.track + 1, music.last_track);
            start_track(cpu, next, last);
        } else {
            cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
        }
    }
    music_peak = music_peak.max(super::midi::mix(cpu, &mut mix));
    cpu.host.audio.peak_music = cpu.host.audio.peak_music.max(music_peak);
    for sample in &mut mix {
        *sample = sample.clamp(-1.0, 1.0);
    }
    if let Some((path, wanted, mut samples)) = cpu.host.audio.recording.take() {
        let take = (wanted * 2 - samples.len()).min(mix.len());
        samples.extend_from_slice(&mix[..take]);
        if samples.len() >= wanted * 2 {
            write_wav(&path, &samples);
        } else {
            cpu.host.audio.recording = Some((path, wanted, samples));
        }
    }
    if let (Some(put), Some(queued)) = (cpu.host.audio.put_data, cpu.host.audio.queued) {
        let stream = cpu.host.audio.stream;
        let send = |samples: &[f32]| unsafe { put(stream, samples.as_ptr() as *const c_void, (samples.len() * 4) as c_int) };
        // Two samples of four bytes make a frame.
        let (silence, left_out) = feed(unsafe { queued(stream) }.max(0) as usize / 8, frames);
        if silence > 0 {
            send(&vec![0f32; silence * 2]);
        }
        if left_out < frames {
            send(&mix[left_out * 2..]);
        }
    }
    // The game hears about finished MIDI buffers after the mix, when it can
    // queue them again.
    super::midi::deliver(cpu);
}

/// The prefix for CD tracks now, from the game's `recompMusic`: the first whose
/// condition holds, or else the one without a condition. Incubation's cutscenes
/// use `music/Track`, whose files hold their speech and sound, and the rest of
/// the game `music/Arack`, as GOG's own CD shim does.
fn music_prefix(cpu: &Cpu) -> Option<&'static str> {
    let music = cpu.host.music;
    let matching = music.iter().find(|(_, address, value)| *address != 0 && cpu.r32(*address) == *value);
    matching.or_else(|| music.iter().find(|(_, address, _)| *address == 0)).map(|(prefix, _, _)| *prefix)
}

/// The prefix's folder and the start of its file names.
fn music_place(cpu: &Cpu, prefix: &str) -> (std::path::PathBuf, String) {
    let (folder, start) = prefix.rsplit_once('/').unwrap_or(("", prefix));
    (cpu.host.folder.join(folder), start.to_lowercase())
}

/// The highest track number any prefix has a file for: the "disc's" track count.
fn track_count(cpu: &Cpu) -> u32 {
    let mut highest = 0;
    for (prefix, _, _) in cpu.host.music {
        let (folder, start) = music_place(cpu, prefix);
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let number = name.strip_prefix(&start).and_then(|rest| rest.strip_suffix(".ogg")).and_then(|digits| digits.parse::<u32>().ok());
            highest = highest.max(number.unwrap_or(0));
        }
    }
    highest
}

/// CD track N is the disc image's own when there is one (see `cue`), or else
/// `<prefix>NN.ogg` in the game's folder.
fn start_track(cpu: &mut Cpu, track: u32, last_track: u32) {
    if let Some(disc) = super::cue::disc() {
        let sound = disc.sounds.get(track.max(1) as usize - 1).cloned().flatten();
        cpu.host.audio.music = sound.and_then(|sound| {
            use std::io::{Seek, SeekFrom};
            let mut file = std::fs::File::open(&sound.file).ok()?;
            // A track kept in an Ogg file of its own (a repacked game's disc).
            if sound.ogg {
                let reader = OggStreamReader::new(file).ok()?;
                let (channels, rate) = (reader.ident_hdr.audio_channels as usize, reader.ident_hdr.audio_sample_rate as f64);
                return Some(Music { reader: Source::Ogg(reader), samples: VecDeque::new(), channels, rate, fraction: 0.0, track, last_track });
            }
            file.seek(SeekFrom::Start(sound.offset)).ok()?;
            let reader = Source::Raw(std::io::BufReader::new(file), sound.bytes);
            Some(Music { reader, samples: VecDeque::new(), channels: 2, rate: MIX_RATE, fraction: 0.0, track, last_track })
        });
        if std::env::var_os("RECOMP_TRACE").is_some() {
            println!("  CD track {track} from the disc image: {}", if cpu.host.audio.music.is_some() { "playing" } else { "no sound" });
        }
        if cpu.host.audio.music.is_none() {
            cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
        }
        return;
    }
    let file = music_prefix(cpu).and_then(|prefix| {
        let (folder, start) = music_place(cpu, prefix);
        let name = format!("{start}{track:02}.ogg");
        if std::env::var_os("RECOMP_TRACE").is_some() {
            println!("  CD track {track} from {prefix}");
        }
        let entries = std::fs::read_dir(&folder).ok()?;
        entries.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&name)).map(|e| e.path())
    });
    cpu.host.audio.music = file.and_then(|path| {
        let reader = OggStreamReader::new(std::fs::File::open(path).ok()?).ok()?;
        let (channels, rate) = (reader.ident_hdr.audio_channels as usize, reader.ident_hdr.audio_sample_rate as f64);
        Some(Music { reader: Source::Ogg(reader), samples: VecDeque::new(), channels, rate, fraction: 0.0, track, last_track })
    });
    if cpu.host.audio.music.is_none() {
        cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
    }
}

/// For a DOS CD driver (`mscdex`): the track count, what's playing, and the
/// drive's play, stop and volume.
pub(crate) fn cd_tracks(cpu: &Cpu) -> u32 {
    track_count(cpu)
}

pub(crate) fn cd_playing(cpu: &Cpu) -> Option<u32> {
    cpu.host.audio.music.as_ref().map(|music| music.track)
}

pub(crate) fn cd_play(cpu: &mut Cpu, first: u32, end: u32) {
    start_track(cpu, first, end.max(first + 1));
}

pub(crate) fn cd_stop(cpu: &mut Cpu) {
    cpu.host.audio.music = None;
}

pub(crate) fn cd_volume(cpu: &mut Cpu, volume: u32) {
    cpu.host.audio.music_volume = volume.min(MIXER_MAXIMUM);
}

fn send_command(cpu: &mut Cpu) -> u32 {
    const STATUS_ITEM_MODE: u32 = 4;
    const STATUS_NUMBER_OF_TRACKS: u32 = 3;
    const STATUS_ITEM_FLAG: u32 = 0x100;
    const MODE_STOP: u32 = 526;
    let (command, flags, parameters) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    match command {
        MCI_OPEN => cpu.w32(parameters + 4, MCI_DEVICE),
        MCI_PLAY => {
            let (first, last) = (cpu.r32(parameters + 4), cpu.r32(parameters + 8));
            if std::env::var_os("RECOMP_TRACE").is_some() {
                println!("  CD play {first} to {last}");
            }
            start_track(cpu, first, last.max(first + 1));
        }
        MCI_STOP => cpu.host.audio.music = None,
        MCI_STATUS if flags & STATUS_ITEM_FLAG != 0 => {
            let item = cpu.r32(parameters + 8);
            let value = match item {
                STATUS_NUMBER_OF_TRACKS => track_count(cpu),
                STATUS_ITEM_MODE => MODE_STOP,
                _ => 0,
            };
            cpu.w32(parameters + 4, value);
        }
        _ => {}
    }
    0
}

pub fn find_dsound(name: &str) -> Option<GuestFn> {
    table! { name;
        "DirectSoundCreate" 3 |cpu| {
            build_tables(cpu);
            let vtable = cpu.host.audio.device_vtable;
            let at = ddraw::object(cpu, vtable);
            let out = cpu.arg(1);
            cpu.w32(out, at);
            DS_OK
        }
    }
}

/// The mixer's volume, as Windows' volume control applied it: in proportion.
pub(crate) fn music_gain(volume: u32) -> f32 {
    volume.min(MIXER_MAXIMUM) as f32 / MIXER_MAXIMUM as f32
}

const MIXER_MAXIMUM: u32 = 0xffff;
const MIXER_HANDLE: u32 = 0x4d58;
const MIXERR_INVALLINE: u32 = 1024;
const MIXERR_INVALCONTROL: u32 = 1025;
const MMSYSERR_INVALPARAM: u32 = 11;
const COMPONENTTYPE_SRC_COMPACTDISC: u32 = 0x1005;
const CONTROLTYPE_VOLUME: u32 = 0x5003_0001;
const GETLINEINFOF_COMPONENTTYPE: u32 = 3;
const GETLINECONTROLSF_ONEBYTYPE: u32 = 2;
const CD_LINE: u32 = 0x0001_0000;
const CD_VOLUME: u32 = 1;

/// One mixer with a CD audio line, whose volume control sets how loud the
/// music plays. Games such as Incubation set their music volume there, since
/// CD audio went from the drive to the sound card by cable, not through the
/// program. Other lines don't exist, and the game falls back or gives up.
fn mixer_line_info(cpu: &mut Cpu) -> u32 {
    let (line, flags) = (cpu.arg(1), cpu.arg(2));
    if flags & 0xf != GETLINEINFOF_COMPONENTTYPE || cpu.r32(line + 24) != COMPONENTTYPE_SRC_COMPACTDISC {
        return MIXERR_INVALLINE;
    }
    cpu.w32(line + 12, CD_LINE);
    cpu.w32(line + 28, 2); // Channels.
    cpu.w32(line + 32, 0); // Connections.
    cpu.w32(line + 36, 1); // Controls.
    0
}

fn mixer_line_controls(cpu: &mut Cpu) -> u32 {
    const CONTROL_SIZE: u32 = 0x94;
    let (controls, flags) = (cpu.arg(1), cpu.arg(2));
    let wanted = cpu.r32(controls + 8);
    if flags & 0xf != GETLINECONTROLSF_ONEBYTYPE || cpu.r32(controls + 4) != CD_LINE || wanted != CONTROLTYPE_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    if cpu.r32(controls + 16) < CONTROL_SIZE {
        return MMSYSERR_INVALPARAM;
    }
    let control = cpu.r32(controls + 20);
    for offset in (0..CONTROL_SIZE).step_by(4) {
        cpu.w32(control + offset, 0);
    }
    cpu.w32(control, CONTROL_SIZE);
    cpu.w32(control + 4, CD_VOLUME);
    cpu.w32(control + 8, CONTROLTYPE_VOLUME);
    for (offset, text) in [(20u32, &b"CD Volume"[..]), (36, &b"CD Audio Volume"[..])] {
        for (index, byte) in text.iter().enumerate() {
            cpu.w8(control + offset + index as u32, *byte);
        }
    }
    cpu.w32(control + 104, MIXER_MAXIMUM); // Bounds: 0 to the maximum.
    cpu.w32(control + 124, MIXER_MAXIMUM); // Steps.
    0
}

/// Reads or writes the CD volume, the same for every channel asked for.
fn mixer_control_details(cpu: &mut Cpu, set: bool) -> u32 {
    let details = cpu.arg(1);
    if cpu.r32(details + 4) != CD_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    let (channels, values) = (cpu.r32(details + 8).max(1), cpu.r32(details + 20));
    if set {
        let volume = cpu.r32(values).min(MIXER_MAXIMUM);
        cpu.host.audio.music_volume = volume;
        println!("  music volume {volume}");
    } else {
        let volume = cpu.host.audio.music_volume;
        for channel in 0..channels {
            cpu.w32(values + channel * 4, volume);
        }
    }
    0
}

pub fn find_mci(name: &str) -> Option<GuestFn> {
    table! { name;
        "mciSendCommandA" 4 |cpu| { send_command(cpu) }
        "mixerGetNumDevs" 0 |_cpu| { 1 }
        "mixerOpen" 5 |cpu| {
            let (out, device) = (cpu.arg(0), cpu.arg(1));
            if device != 0 { MMSYSERR_INVALPARAM } else { cpu.w32(out, MIXER_HANDLE); 0 }
        }
        "mixerClose" 1 |_cpu| { 0 }
        "mixerGetLineInfoA" 3 |cpu| { mixer_line_info(cpu) }
        "mixerGetLineControlsA" 3 |cpu| { mixer_line_controls(cpu) }
        "mixerGetControlDetailsA" 3 |cpu| { mixer_control_details(cpu, false) }
        "mixerSetControlDetails" 3 |cpu| { mixer_control_details(cpu, true) }
    }
}

#[cfg(test)]
mod tests {
    use super::{feed, frames_due, music_gain, CUSHION, MAX_MIX_SECONDS, MIX_RATE, MOST_QUEUED};
    use std::time::{Duration, Instant};

    #[test]
    fn a_buffer_and_its_samples_are_freed_at_its_last_release() {
        let mut cpu = crate::cpu::test_cpu();
        let (buffer, data) = (cpu.allocate(8), cpu.allocate(100));
        cpu.host.audio.buffers.insert(buffer, super::Buffer { data, size: 100, references: 2, ..super::Buffer::default() });
        assert_eq!(super::release_buffer(&mut cpu, buffer), 1);
        assert!(!cpu.host.quarantine.contains(&data));
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert!(cpu.host.audio.buffers.is_empty());
        assert!(cpu.host.quarantine.contains(&data) && cpu.host.quarantine.contains(&buffer));
        // A late Release finds nothing and frees nothing twice.
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert_eq!(cpu.host.audio.freed, 1);
    }

    #[test]
    fn frequent_rounds_make_all_the_sound_that_is_due() {
        let start = Instant::now();
        let (mut last, mut made) = (start, 0);
        // Ten seconds of rounds 1.23 ms apart, as the DOS program's come while it loads.
        for round in 1..=8130u64 {
            let (frames, reached) = frames_due(last, start + Duration::from_micros(round * 1230));
            made += frames;
            last = reached;
        }
        let due = (8130.0 * 0.00123 * MIX_RATE) as usize;
        assert!(made <= due && due - made <= 1, "{made} of {due}");
    }

    #[test]
    fn a_long_stall_makes_only_its_last_part() {
        let start = Instant::now();
        let now = start + Duration::from_secs(3);
        assert_eq!(frames_due(start, now), ((MAX_MIX_SECONDS * MIX_RATE) as usize, now));
    }

    #[test]
    fn a_dry_device_gets_a_reserve_and_a_full_one_no_more() {
        assert_eq!(feed(0, 44), (CUSHION, 0));
        assert_eq!(feed(1000, 44), (0, 0));
        assert_eq!(feed(MOST_QUEUED, 44), (0, 44));
        // After a stall, only the end of what is new follows the reserve.
        assert_eq!(feed(0, 11_025), (CUSHION, 11_025 - CUSHION));
    }

    #[test]
    fn the_sound_cards_queue_has_no_mirror_tone_near_its_rate() {
        // A 200 Hz hum at the 22050 Hz Lands of Lore II sets its card to: held frames
        // put a copy at 21850 Hz only about 37 dB down.
        use recomp_host::sound::measure;
        let frames = measure::tone(200.0, 22_050.0).iter().map(|&value| value as f32 / 32768.0).map(|value| (value, -value)).collect();
        let mut pcm = super::Pcm { frames, rate: 22_050.0, fraction: 0.0 };
        let mut mix = vec![0f32; 44_100 * 2];
        let mut peak = 0f32;
        // In rounds of uneven length, as `pump` makes them.
        for round in mix.chunks_mut(2 * 147) {
            super::mix_pcm(&mut pcm, round, &mut peak);
        }
        assert!(pcm.frames.is_empty() && (peak - 0.5).abs() < 0.001, "{} left, peak {peak}", pcm.frames.len());
        for side in 0..2 {
            let heard: Vec<f32> = mix.iter().skip(side).step_by(2).copied().collect();
            let below = measure::mirror_below(&heard, 200.0, 22_050.0, MIX_RATE);
            assert!(below < -55.0, "the mirror tone is only {below:.1} dB below the hum");
        }
    }

    #[test]
    fn the_queues_last_frame_is_held_until_the_next_comes() {
        let mut pcm = super::Pcm { frames: [(0.2, 0.4), (0.6, 0.0)].into(), rate: 22_050.0, fraction: 0.0 };
        let (mut mix, mut peak) = (vec![0f32; 10], 0f32);
        super::mix_pcm(&mut pcm, &mut mix, &mut peak);
        let expected = [0.2, 0.4, 0.4, 0.2, 0.6, 0.0, 0.6, 0.0, 0.0, 0.0];
        assert!(mix.iter().zip(expected).all(|(got, want)| (got - want).abs() < 1e-6), "{mix:?}");
    }

    #[test]
    fn a_low_rate_buffer_has_no_mirror_tone_near_its_rate() {
        use recomp_host::sound::measure;
        let mut cpu = crate::cpu::test_cpu();
        let tone = measure::tone(200.0, 11_025.0);
        let frames = tone.len() as u32;
        let data = cpu.allocate(frames * 2);
        for (frame, value) in tone.iter().enumerate() {
            cpu.w16(data + frame as u32 * 2, *value as u16);
        }
        let mut buffer = super::Buffer { data, size: frames * 2, channels: 1, bits: 16, frequency: 11_025.0, playing: true, looping: true, ..super::Buffer::default() };
        let mut mix = vec![0f32; 44_100 * 2];
        let mut peak = 0f32;
        super::mix_buffer(&cpu, &mut buffer, &mut mix, &mut peak);
        let left: Vec<f32> = mix.iter().step_by(2).copied().collect();
        let below = measure::mirror_below(&left, 200.0, 11_025.0, MIX_RATE);
        assert!(below < -55.0, "the mirror tone is only {below:.1} dB below the hum");
    }

    #[test]
    fn mixer_volume_scales_music_in_proportion() {
        assert_eq!(music_gain(0), 0.0);
        assert_eq!(music_gain(0xffff), 1.0);
        assert_eq!(music_gain(0x1_0000), 1.0);
        assert!((music_gain(25000) - 0.381).abs() < 0.001);
    }
}
