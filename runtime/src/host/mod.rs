//! Replacements for the Windows functions a game imports.

pub mod acceleration;
pub mod aspect;
pub mod audio;
pub mod bindings;
pub mod bnk;
pub mod cds;
pub mod closing;
pub mod cue;
pub mod ddraw;
pub mod dialog_box;
pub mod draw_lists;
pub mod dos;
pub mod dinput;
pub mod fm_music;
pub mod frame_rate;
pub mod front_pointer;
pub mod controller;
pub mod controls_menu;
pub mod item_cells;
pub mod options_menu;
pub mod westwood;
pub mod modern;
pub mod player;
pub mod pointers;
pub mod talk;
pub mod gamepad;
pub mod game_keys;
mod gl;
pub mod glide;
pub mod hotkeys;
mod glide_gl;
mod glide_raster;
mod kernel32;
pub mod loaded;
pub mod midi;
pub mod xmidi;
mod mscdex;
pub mod opl3;
pub mod pc;
pub mod realmode;
pub mod soundcard;
pub mod surface;
pub mod vga;
pub mod launcher;
mod other;
pub mod pool;
pub mod disc;
pub mod ports;
pub mod registry;
pub mod rtpatch;
pub mod script;
mod sevenzip;
pub mod timers;
pub mod typing;
mod user32;
pub mod video;
pub mod wide_hud;

use crate::cpu::{Cpu, GuestFn, Host, IMPORT_BASE};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;

/// Builds a lookup from names to functions. Each entry is a name, the number of
/// stack arguments it pops, and a body that returns the value for EAX.
macro_rules! table {
    ($name:expr; $($key:literal $arguments:literal |$cpu:ident| $body:block)*) => {
        match $name {
            $($key => Some((|$cpu: &mut Cpu| {
                let body = |$cpu: &mut Cpu| -> u32 { $body };
                let result = body($cpu);
                $cpu.finish(result, $arguments);
            }) as GuestFn),)*
            _ => None,
        }
    };
}
pub(crate) use table;

/// The screen the game addresses.
pub const GAME_WIDTH: usize = 640;
pub const GAME_HEIGHT: usize = 480;
/// The game's clock in milliseconds, as `GetTickCount` gives it, for mods.
pub fn tick_count(cpu: &mut Cpu) -> u32 {
    kernel32::tick_count(cpu)
}

/// For a mod that replaces a game's frame limiter: the game wants at most
/// `fps` frames a second. The runtime then waits at the next swap or flip
/// instead, just before the frame is shown, so frames reach the screen evenly
/// however long each took to draw, and in step with the display's refresh.
/// The limiter itself should return at once. A period nobody renews for a
/// quarter of a second lapses, and frames are paced by the refresh alone.
///
/// Some screens show frames without a swap or flip, such as DirectDraw menus
/// that draw straight to the primary surface. When no frame was paced since
/// the last call, this waits itself, a period after that call, as the game's
/// own limiter did; otherwise those screens would run as fast as they can.
pub fn pace_frames(cpu: &mut Cpu, fps: f64) {
    use std::time::Instant;
    if fps <= 0.0 {
        return;
    }
    let period = std::time::Duration::from_secs_f64(1.0 / fps);
    if let Some((previous, called)) = cpu.host.frame_period.filter(|_| !cpu.host.paced_since_limiter) {
        let target = called + previous.min(period);
        let now = Instant::now();
        if target > now {
            sleep(cpu, target - now);
        }
    }
    let now = Instant::now();
    // Keep the beat from the last target unless the game fell behind it, so
    // sleeping late now and then doesn't slow the average.
    let mark = match cpu.host.frame_period {
        Some((previous, called)) if !cpu.host.paced_since_limiter && now < called + previous * 2 => (called + previous).max(now - period / 2),
        _ => now,
    };
    cpu.host.frame_period = Some((period, mark));
    cpu.host.paced_since_limiter = false;
}

/// Whether the player left an optional mod on, by its file name in `mods/`.
/// A mod with a launcher row checks this first, and calls the original when
/// it's off, so turning it off gives the game as it was.
pub fn mod_enabled(cpu: &Cpu, file: &str) -> bool {
    !cpu.host.mods_off.contains(&file)
}

/// Shows a short line over the game for three seconds, in the frame
/// counter's style, such as what a hotkey chose. Scripted runs log it.
pub fn show_note(cpu: &mut Cpu, text: &str) {
    println!("note: {text}");
    if let Some(video) = cpu.host.video.as_mut() {
        video.show_note(text);
    }
}

/// Asks the player a yes or no question in a box, for mods. See `video::ask`.
pub fn ask(cpu: &mut Cpu, title: &str, text: &str, yes: &str, no: &str) -> bool {
    video::ask(cpu, title, text, yes, no)
}

/// The game's command line, as `recompCommand` and the launcher made it, such
/// as `Incubation.exe -english -3dfx`. Mods can read a language switch from it.
pub fn command(cpu: &Cpu) -> String {
    std::env::var("RECOMP_COMMAND").unwrap_or_else(|_| cpu.host.command.to_string())
}

/// Where a game path, such as `DATA\\TXT\\German\\GUI\\Campaign.lcl`, is on disk,
/// ignoring case as Windows does. For mods that read game files themselves.
pub fn game_path(cpu: &Cpu, guest: &str) -> PathBuf {
    kernel32::host_path(cpu, guest)
}

/// Opens bytes a mod made as a read-only file, and returns its handle, which
/// `ReadFile`, `SetFilePointer`, `GetFileSize` and `CloseHandle` take as usual.
pub fn open_memory(cpu: &mut Cpu, path: PathBuf, data: Vec<u8>) -> u32 {
    let handle = cpu.host.handle();
    cpu.host.files.insert(handle, OpenFile { file: FileData::Memory(std::io::Cursor::new(data)), path });
    handle
}

/// Calls a function of the game that takes its arguments on the stack and pops
/// them itself, such as a callback it handed to Windows, and returns its result.
pub fn call_guest(cpu: &mut Cpu, function: u32, arguments: &[u32]) -> u32 {
    let saved = (cpu.ebx, cpu.esi, cpu.edi, cpu.ebp);
    for argument in arguments.iter().rev() {
        cpu.push(*argument);
    }
    cpu.push(0); // Its `ret` pops this and the arguments.
    cpu.call(function);
    returned_to_runtime(cpu, function);
    (cpu.ebx, cpu.esi, cpu.edi, cpu.ebp) = saved;
    cpu.eax
}

/// Logs a game function the runtime called that returned somewhere else than
/// the runtime: a reset of the game's stack that unwound past it, or a return
/// address the generated code misread.
pub(crate) fn returned_to_runtime(cpu: &Cpu, function: u32) {
    if cpu.returned_to != 0 {
        println!("{function:#x}, called by the runtime, went back to {:#x} instead", cpu.returned_to);
    }
}

/// Sleeps, and counts the time for the script's `fps` step. For mods too.
pub fn sleep(cpu: &mut Cpu, time: std::time::Duration) {
    let started = std::time::Instant::now();
    std::thread::sleep(time);
    cpu.host.waited += started.elapsed().as_secs_f64();
}

pub struct LoadedModule {
    pub name: String,
    pub base: u32,
    pub entry: u32,
    pub exports: Vec<crate::pe::Export>,
    pub started: bool,
}

pub struct OpenFile {
    pub file: FileData,
    pub path: PathBuf,
}

/// An open file's bytes: on disk, or made by a mod and kept in memory.
pub enum FileData {
    Disk(std::fs::File),
    Memory(std::io::Cursor<Vec<u8>>),
}

impl FileData {
    pub fn len(&self) -> u64 {
        match self {
            FileData::Disk(file) => file.metadata().map_or(0, |m| m.len()),
            FileData::Memory(data) => data.get_ref().len() as u64,
        }
    }

    pub fn set_len(&mut self, size: u64) {
        match self {
            FileData::Disk(file) => { let _ = file.set_len(size); }
            FileData::Memory(data) => data.get_mut().resize(size as usize, 0),
        }
    }
}

impl std::io::Read for FileData {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self { FileData::Disk(f) => f.read(buf), FileData::Memory(m) => m.read(buf) }
    }
}

impl std::io::Write for FileData {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self { FileData::Disk(f) => f.write(buf), FileData::Memory(m) => m.write(buf) }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self { FileData::Disk(f) => f.flush(), FileData::Memory(m) => m.flush() }
    }
}

impl std::io::Seek for FileData {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        match self { FileData::Disk(f) => f.seek(to), FileData::Memory(m) => m.seek(to) }
    }
}

pub struct Search {
    pub entries: Vec<(String, bool, u64)>,
    pub position: usize,
}

/// One of the game's last file reads or seeks, for the log when a request goes wrong:
/// a refused allocation is most often a count read from the wrong place in a file
/// (from Drakan's runtime, 2026-12-12).
#[derive(Clone, Copy)]
pub struct FileStep {
    pub seek: bool,
    pub handle: u32,
    /// Where the read started, or where the seek went.
    pub position: u64,
    /// Bytes asked for, and bytes that came (a seek: 0 and 0).
    pub asked: u32,
    pub came: u32,
}

/// How many of the last file steps are kept.
const FILE_TRAIL: usize = 12;

const HEAP_START: u32 = 0x2000_0000;
const VIRTUAL_START: u32 = 0x6000_0000;
/// How many freed heap blocks wait before they're handed out again.
const HEAP_QUARANTINE: usize = 4096;
/// Freed blocks of this size and up (samples) wait in a queue of their own...
const HEAP_LARGE_BLOCK: u32 = 16 << 10;
/// ...which gives back its oldest once it holds more than this.
const HEAP_QUARANTINE_BYTES: u64 = 8 << 20;
/// The third word of a heap block's header: in use, in the quarantine, or free.
const BLOCK_IN_USE: u32 = 0x4b4f_4c42;
const BLOCK_WAITING: u32 = 0x5449_4157;
const BLOCK_FREE: u32 = 0x4545_5246;

/// Everything the runtime keeps for the game between calls.
pub struct State {
    pub folder: PathBuf,
    pub modules: Vec<LoadedModule>,
    pub last_error: u32,
    pub heap_next: u32,
    /// The highest `heap_next` has been, for the log's growth lines.
    pub heap_peak: u32,
    /// Freed blocks out of the quarantine, by address, with their sizes (rounded, the
    /// header not counted). Neighbours are joined into one.
    pub free: BTreeMap<u32, u32>,
    /// The same blocks by size, for the smallest that fits.
    pub free_by_size: BTreeSet<(u32, u32)>,
    /// A free of something that isn't a block in use was logged.
    pub logged_bad_free: bool,
    /// Blocks freed lately, oldest first, not handed out again yet.
    pub quarantine: VecDeque<u32>,
    /// Freed big blocks waiting (see `HEAP_LARGE_BLOCK`), oldest first.
    pub quarantine_large: VecDeque<u32>,
    /// The sizes of the blocks in `quarantine_large`, added up.
    pub quarantine_bytes: u64,
    /// Where the programs are that the game loaded from its data files (see `loaded`).
    pub loaded: Vec<std::ops::Range<u32>>,
    pub virtual_next: u32,
    pub tls: Vec<u32>,
    pub files: HashMap<u32, OpenFile>,
    /// The last FILE_TRAIL reads and seeks, oldest first.
    pub file_trail: VecDeque<FileStep>,
    pub searches: HashMap<u32, Search>,
    pub next_handle: u32,
    pub command_line: u32,
    pub command_line_wide: u32,
    pub environment: u32,
    pub environment_wide: u32,
    pub started: std::time::Instant,
    pub window: u32,
    pub window_shown: bool,
    pub window_procedure: u32,
    pub messages: VecDeque<(u32, u32, u32)>,
    pub pointer: (u32, u32),
    pub pad: gamepad::Pad,
    /// The clock's last value, and how many reads in a row have returned it.
    pub clock_reads: (u32, u32),
    pub display: (u32, u32),
    pub draw: ddraw::Draw,
    pub script: script::Script,
    pub video: Option<video::Video>,
    pub audio: audio::Audio,
    pub glide: Option<glide::Glide>,
    pub title: &'static str,
    pub command: &'static str,
    pub icon: &'static [u8],
    /// CD music: a file prefix such as `music/Track`, to which `NN.ogg` is
    /// added, a guest address and the value it must hold for that prefix to be
    /// used. An address of 0 is the prefix used otherwise.
    pub music: &'static [(&'static str, u32, u32)],
    /// For the script's `fps` step: seconds asleep, and seconds putting frames on screen.
    pub waited: f64,
    pub presented: f64,
    /// For the `fps` step: reads of the VGA status port, and seconds asleep in them.
    pub retrace: (u64, f64),
    /// How long the game wants each frame to take, from its frame limiter
    /// through `pace_frames`, and when it last said so.
    pub frame_period: Option<(std::time::Duration, std::time::Instant)>,
    /// Whether a swap or flip waited for that period since `pace_frames` was
    /// last called. If not, the next call waits instead.
    pub paced_since_limiter: bool,
    /// Time between frames reaching the screen, in milliseconds, since the
    /// script's last `fps` step, which reports how even they were.
    pub shown_frames: Vec<f32>,
    /// The optional mods the player turned off, by file name.
    pub mods_off: Vec<&'static str>,
    pub registry: registry::Registry,
    /// The menus the game loaded, by handle, as it changed them since.
    pub menus: HashMap<u32, Vec<video::menu::Item>>,
    /// The menu the window has, or 0 for none.
    pub menu_shown: u32,
    /// Whether to show that menu the next time the game looks for messages.
    pub menu_due: bool,
    /// The player asked for the menu, with a tap of Alt or the controller's
    /// Back button, as Alt opened a menu bar on Windows at any time.
    pub menu_wanted: bool,
    /// Alt is down, and nothing else was pressed since: its release opens the menu.
    pub alt_alone: bool,
    /// The program's key table: flags, key and menu command of each entry.
    pub accelerators: Vec<(u16, u16, u16)>,
    /// The volume label of the game's CD, which is drive D:, or empty for none.
    pub cd: &'static str,
    pub input: dinput::Input,
    pub timers: timers::Timers,
    /// DOS and DOS/4GW, for a DOS program: see `dos`.
    pub dos: dos::Dos,
    /// The PC's timer, interrupt controller and keyboard: see `pc`.
    pub pc: pc::Pc,
    /// The sound card HMI's library thinks it drives (see `soundcard`).
    pub card: soundcard::Card,
    /// The VGA and VESA BIOS, for a DOS program: see `vga`.
    pub vga: vga::Vga,
    /// The dialog boxes that are open, the newest last.
    pub dialogs: Vec<dialog_box::Open>,
    /// Timers set with `SetTimer`, for the window or a dialog.
    pub window_timers: Vec<dialog_box::Timer>,
}

impl State {
    pub fn new(folder: &str) -> State {
        State {
            folder: PathBuf::from(folder),
            modules: Vec::new(),
            last_error: 0,
            heap_next: HEAP_START,
            heap_peak: HEAP_START,
            free: BTreeMap::new(),
            free_by_size: BTreeSet::new(),
            logged_bad_free: false,
            quarantine: VecDeque::new(),
            quarantine_large: VecDeque::new(),
            quarantine_bytes: 0,
            loaded: Vec::new(),
            virtual_next: VIRTUAL_START,
            tls: Vec::new(),
            files: HashMap::new(),
            file_trail: VecDeque::with_capacity(FILE_TRAIL),
            searches: HashMap::new(),
            next_handle: 0x100,
            command_line: 0,
            command_line_wide: 0,
            environment: 0,
            environment_wide: 0,
            started: std::time::Instant::now(),
            window: 0,
            window_shown: false,
            window_procedure: 0,
            messages: VecDeque::new(),
            pointer: (320, 240),
            pad: gamepad::Pad::default(),
            clock_reads: (0, 0),
            display: (640, 480),
            draw: ddraw::Draw::default(),
            script: script::Script::from_environment(),
            video: None,
            audio: audio::Audio::default(),
            glide: None,
            title: "",
            command: "",
            icon: &[],
            music: &[],
            waited: 0.0,
            presented: 0.0,
            retrace: (0, 0.0),
            frame_period: None,
            paced_since_limiter: false,
            shown_frames: Vec::new(),
            mods_off: Vec::new(),
            registry: registry::Registry::default(),
            menus: HashMap::new(),
            menu_shown: 0,
            menu_due: false,
            menu_wanted: false,
            alt_alone: false,
            accelerators: Vec::new(),
            cd: "",
            input: dinput::Input::default(),
            timers: timers::Timers::default(),
            dos: dos::Dos::default(),
            pc: pc::Pc::default(),
            card: soundcard::Card::default(),
            vga: vga::Vga::default(),
            dialogs: Vec::new(),
            window_timers: Vec::new(),
        }
    }

    /// Queues an input message for the window, and keeps what it says about
    /// keys and buttons for games that poll DirectInput instead.
    pub fn post(&mut self, message: (u32, u32, u32)) {
        self.input.note(message.0, message.1);
        self.messages.push_back(message);
    }

    pub fn handle(&mut self) -> u32 {
        self.next_handle += 4;
        self.next_handle
    }
}

impl Cpu {
    /// The nth stack argument of an import, counted from 0.
    #[inline(always)]
    pub fn arg(&self, index: u32) -> u32 {
        self.r32(self.esp.wrapping_add(4 + index * 4))
    }

    /// Returns from an import, popping the return address and `arguments` values.
    #[inline(always)]
    pub fn finish(&mut self, result: u32, arguments: u32) {
        self.eax = result;
        self.returned_to = self.r32(self.esp);
        self.esp = self.esp.wrapping_add(4 + arguments * 4);
    }

    pub fn string(&self, mut at: u32) -> String {
        let mut bytes = Vec::new();
        if at != 0 {
            loop {
                let byte = self.r8(at);
                if byte == 0 {
                    break;
                }
                bytes.push(byte);
                at += 1;
            }
        }
        bytes.iter().map(|&b| b as char).collect()
    }

    pub fn wide_string(&self, mut at: u32) -> String {
        let mut text = String::new();
        if at != 0 {
            loop {
                let unit = self.r16(at);
                if unit == 0 {
                    break;
                }
                text.push(char::from_u32(unit as u32).unwrap_or('?'));
                at += 2;
            }
        }
        text
    }

    pub fn write_string(&mut self, at: u32, text: &str) {
        for (index, character) in text.chars().enumerate() {
            self.w8(at + index as u32, character as u32 as u8);
        }
        self.w8(at + text.chars().count() as u32, 0);
    }

    pub fn write_wide(&mut self, at: u32, text: &str) {
        for (index, character) in text.chars().enumerate() {
            self.w16(at + index as u32 * 2, character as u32 as u16);
        }
        self.w16(at + text.chars().count() as u32 * 2, 0);
    }

    pub fn fill(&mut self, at: u32, size: u32, value: u8) {
        unsafe { std::ptr::write_bytes(self.memory.add(at as usize), value, size as usize) }
    }

    /// Makes sure memory exists before the system writes to it. On Windows a
    /// page is committed by a fault, which system calls don't raise. Volatile
    /// keeps the compiler from removing a write of the value just read.
    pub fn touch(&mut self, at: u32, size: u32) {
        const PAGE: u32 = 4096;
        for page in (at & !(PAGE - 1)..at.saturating_add(size)).step_by(PAGE as usize) {
            let address = unsafe { self.memory.add(page.max(at) as usize) };
            unsafe { address.write_volatile(address.read_volatile()) };
        }
    }

    pub fn bytes(&self, at: u32, size: u32) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.memory.add(at as usize), size as usize) }
    }

    pub fn bytes_mut(&mut self, at: u32, size: u32) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.memory.add(at as usize), size as usize) }
    }

    /// What the game has freed but the heap holds back, for the log: the used
    /// heap minus this is what the game still has (or leaked).
    fn heap_waiting(&self) -> String {
        let listed = self.host.free.len();
        let listed_bytes: u64 = self.host.free.values().map(|&size| size as u64).sum();
        let largest = self.host.free_by_size.last().map_or(0, |&(size, _)| size);
        let quarantined_bytes: u64 = self.host.quarantine.iter().map(|block| self.r32(block - 16) as u64).sum::<u64>() + self.host.quarantine_bytes;
        // What the game (and the runtime for it) really has: the figure that must not
        // climb from one load of a level to the next.
        let used = (self.host.heap_next - HEAP_START) as u64;
        let held = used.saturating_sub(listed_bytes + quarantined_bytes);
        format!(
            "{} MiB in use; {listed} freed blocks ({} MiB, the largest {} KiB), {} blocks ({} MiB) in quarantine; runtime holds {}",
            held >> 20,
            listed_bytes >> 20,
            largest >> 10,
            self.host.quarantine.len() + self.host.quarantine_large.len(),
            quarantined_bytes >> 20,
            self.host.audio.held()
        )
    }

    /// The game's heap (the Windows program's `HeapAlloc`, `GlobalAlloc` and the
    /// runtime's own blocks; the DOS program has its own memory). Each block has a
    /// 16-byte header: its size (rounded to 16), the size asked for, and whether it is
    /// in use. A freed block waits in the quarantine, then joins its free neighbours;
    /// a request takes the smallest free block that fits and leaves the rest free.
    /// Until 2026-12-11 freed blocks were kept by exact size, reused only for that size
    /// and at once: in Drakan's copy, after many level loads 78 of 128 MiB were freed
    /// blocks of the wrong sizes, and the heap filled anyway.
    pub fn allocate(&mut self, size: u32) -> u32 {
        // A size near 4 GiB wrapped when rounded: the heap handed out a block for 0 bytes,
        // and the caller zeroed the size asked for, past the end of guest memory over the
        // runtime's own data (Drakan, a garbage count while loading, 2026-11-30 to 12-12).
        // Windows and DOS/4GW fail such a request, and so does this heap: 0, logged.
        let Some(rounded) = size.max(1).checked_add(15).map(|size| size & !15).filter(|&rounded| rounded < VIRTUAL_START - HEAP_START) else {
            self.refuse(size);
            return 0;
        };
        let block = match self.host.free_by_size.range((rounded, 0)..).next().copied() {
            Some((free, block)) => {
                self.take_free(block, free);
                if free - rounded >= 32 {
                    // The rest, with its own header, stays free.
                    let rest = block + rounded + 16;
                    self.w32(rest - 16, free - rounded - 16);
                    self.insert_free(rest, free - rounded - 16);
                    self.w32(block - 16, rounded);
                }
                block
            }
            None => self.grow(size, rounded),
        };
        // The size asked for this time: a reused block may have been smaller when it was
        // first handed out, and a reallocation copies this many bytes. Stale, it cut the
        // end off Drakan's save directory and the save didn't load (shared runtime,
        // 8bf8afa).
        self.w32(block - 12, size);
        self.w32(block - 8, BLOCK_IN_USE);
        block
    }

    /// Notes a file read or seek for `refuse`'s log line.
    pub fn note_file_step(&mut self, step: FileStep) {
        let trail = &mut self.host.file_trail;
        if trail.len() == FILE_TRAIL {
            trail.pop_front();
        }
        trail.push_back(step);
    }

    /// A request the heap can't meet: logged with where the game asked from, and the
    /// game's last file reads, since a bad size is most often a count read from the
    /// wrong place.
    fn refuse(&mut self, size: u32) {
        let caller = self.r32(self.esp);
        let steps: Vec<String> = self
            .host
            .file_trail
            .iter()
            .map(|step| {
                let name = self.host.files.get(&step.handle).and_then(|open| open.path.file_name()).map_or("(closed)".into(), |name| name.to_string_lossy());
                if step.seek {
                    format!("seek {name} to {:#x}", step.position)
                } else {
                    format!("read {name} at {:#x}: {} of {} bytes", step.position, step.came, step.asked)
                }
            })
            .collect();
        let line = format!("heap: refused {size} bytes ({size:#x}), asked from {caller:#x}; last file steps: {}", steps.join("; "));
        // Also on stderr: a run with no log file (the checks' zones) still shows it.
        eprintln!("{line}");
        crate::runlog::line(&line);
    }

    /// A new block at the top of the heap.
    fn grow(&mut self, size: u32, rounded: u32) -> u32 {
        let block = self.host.heap_next + 16;
        let before = self.host.heap_next;
        self.host.heap_next = block + rounded;
        if self.host.heap_next >= VIRTUAL_START {
            crate::runlog::line(&format!(
                "heap: full while asking for {size} bytes; {} MiB used, {}",
                (before - HEAP_START) >> 20,
                self.heap_waiting()
            ));
        }
        assert!(self.host.heap_next < VIRTUAL_START, "the game's heap is full");
        // One line each time the heap passes another 16 MiB of its highest so far, so a
        // log shows how fast it grows.
        if self.host.heap_next > self.host.heap_peak {
            if (self.host.heap_peak - HEAP_START) >> 24 != (self.host.heap_next - HEAP_START) >> 24 {
                let line = format!("heap: {} MiB used, {}", (self.host.heap_next - HEAP_START) >> 20, self.heap_waiting());
                // Also on stderr: the checks' runs have no log file.
                eprintln!("{line}");
                crate::runlog::line(&line);
            }
            self.host.heap_peak = self.host.heap_next;
        }
        self.w32(block - 16, rounded);
        block
    }

    fn take_free(&mut self, block: u32, size: u32) {
        self.host.free.remove(&block);
        self.host.free_by_size.remove(&(size, block));
    }

    /// A free block joined with the free blocks right before and after it; at the top
    /// of the heap it goes back to the unused space.
    fn insert_free(&mut self, mut block: u32, mut size: u32) {
        let next = block + size + 16;
        if let Some(&after) = self.host.free.get(&next) {
            self.take_free(next, after);
            size += 16 + after;
        }
        if let Some((&before, &before_size)) = self.host.free.range(..block).next_back() {
            if before + before_size + 16 == block {
                self.take_free(before, before_size);
                size += 16 + before_size;
                block = before;
            }
        }
        self.w32(block - 8, BLOCK_FREE);
        if block + size == self.host.heap_next {
            self.host.heap_next = block - 16;
            return;
        }
        self.w32(block - 16, size);
        self.host.free.insert(block, size);
        self.host.free_by_size.insert((size, block));
    }

    pub fn release(&mut self, block: u32) {
        if block == 0 {
            return;
        }
        // Only a block of this heap, in use: a second free of a block would hand it
        // out twice.
        if !(HEAP_START + 16..self.host.heap_next).contains(&block) || self.r32(block - 8) != BLOCK_IN_USE {
            if !std::mem::replace(&mut self.host.logged_bad_free, true) {
                crate::runlog::line(&format!("heap: a free of {block:#x}, not a block in use, ignored (logged once)"));
            }
            return;
        }
        self.w32(block - 8, BLOCK_WAITING);
        // A freed block is handed out again only after this many later frees, as in
        // the shared runtime: Drakan calls methods of objects it has already freed,
        // which Windows' heap tolerates because the memory keeps its contents for a
        // while. Big blocks (sound samples, since sound buffers are freed,
        // 2026-12-11) wait in a queue of their own, which gives back its oldest once
        // it holds more than HEAP_QUARANTINE_BYTES.
        let size = self.r32(block - 16);
        if size >= HEAP_LARGE_BLOCK {
            self.host.quarantine_large.push_back(block);
            self.host.quarantine_bytes += size as u64;
            while self.host.quarantine_bytes > HEAP_QUARANTINE_BYTES && self.host.quarantine_large.len() > 1 {
                let oldest = self.host.quarantine_large.pop_front().unwrap();
                let size = self.r32(oldest - 16);
                self.host.quarantine_bytes -= size as u64;
                self.insert_free(oldest, size);
            }
            return;
        }
        self.host.quarantine.push_back(block);
        if self.host.quarantine.len() > HEAP_QUARANTINE {
            let oldest = self.host.quarantine.pop_front().unwrap();
            let size = self.r32(oldest - 16);
            self.insert_free(oldest, size);
        }
    }

    pub fn block_size(&self, block: u32) -> u32 {
        self.r32(block - 12)
    }

    /// A pointer to a host function, for GetProcAddress and for COM tables.
    pub fn thunk(&mut self, name: &str, function: Option<GuestFn>) -> u32 {
        self.imports.push(Host { name: name.to_string(), function });
        IMPORT_BASE + self.imports.len() as u32 - 1
    }

    /// Runs a DLL's start-up routine once, as Windows does when it loads one.
    pub fn start_module(&mut self, index: usize) {
        if std::mem::replace(&mut self.host.modules[index].started, true) {
            return;
        }
        let (base, entry) = (self.host.modules[index].base, self.host.modules[index].entry);
        if entry == 0 {
            return;
        }
        const PROCESS_ATTACH: u32 = 1;
        self.push(0);
        self.push(PROCESS_ATTACH);
        self.push(base);
        self.push(0);
        self.call(entry);
    }
}

/// The Rust version of an import, if there is one yet.
pub fn find(dll: &str, name: &str) -> Option<GuestFn> {
    match dll {
        "kernel32.dll" => kernel32::find(name),
        "user32.dll" => user32::find_user(name),
        "gdi32.dll" => user32::find_gdi(name),
        "ddraw.dll" => ddraw::find(name),
        "dinput.dll" => dinput::find(name),
        "glide2x.dll" => glide::find(name),
        "advapi32.dll" => registry::find(name),
        "dsound.dll" => audio::find_dsound(name),
        "dplayx.dll" => other::find_dplay(name),
        "audio.dll" => other::find_audio(name),
        "winmm.dll" => other::find_winmm(name),
        "comctl32.dll" => other::find_comctl(name),
        "msvfw32.dll" => other::find_video_for_windows(name),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::HEAP_QUARANTINE;
    use crate::cpu::test_cpu;

    #[test]
    fn a_reused_block_reports_the_size_asked_this_time() {
        let mut cpu = test_cpu();
        let small = cpu.allocate(20);
        assert_eq!(cpu.block_size(small), 20);
        cpu.release(small);
        // Push the block through the quarantine so it can be reused.
        for _ in 0..HEAP_QUARANTINE {
            let other = cpu.allocate(1000);
            cpu.release(other);
        }
        let again = cpu.allocate(30); // same 32-byte slot, bigger request
        assert_eq!(again, small);
        assert_eq!(cpu.block_size(again), 30);
    }

    #[test]
    fn a_freed_block_keeps_its_contents_until_later_frees() {
        let mut cpu = test_cpu();
        let object = cpu.allocate(64);
        cpu.w32(object, 0x1234_5678);
        cpu.release(object);
        for _ in 0..HEAP_QUARANTINE - 1 {
            let other = cpu.allocate(64);
            assert_ne!(other, object, "handed out again while in quarantine");
            cpu.w32(other, 0);
            cpu.release(other);
        }
        assert_eq!(cpu.r32(object), 0x1234_5678);
        // One more free lets the oldest block out of the quarantine.
        let last = cpu.allocate(64);
        cpu.release(last);
        assert_eq!(cpu.allocate(64), object);
    }

    /// Frees each block and pushes it through the quarantine.
    fn free_now(cpu: &mut crate::cpu::Cpu, blocks: &[u32]) {
        for &block in blocks {
            cpu.release(block);
        }
        // Small blocks kept in use, so the ones pushed through don't join the others.
        let fillers: Vec<u32> = (0..HEAP_QUARANTINE).map(|_| cpu.allocate(1)).collect();
        for filler in fillers {
            cpu.release(filler);
        }
    }

    #[test]
    fn a_freed_block_is_split_for_a_smaller_request() {
        let mut cpu = test_cpu();
        let big = cpu.allocate(8 * 1024);
        let _keep = cpu.allocate(16); // keeps `big` off the top of the heap
        free_now(&mut cpu, &[big]);
        let small = cpu.allocate(5 * 1024);
        assert_eq!(small, big, "the freed block is reused for another size");
        let rest = cpu.allocate(2 * 1024);
        assert_eq!(rest, big + 5 * 1024 + 16, "the rest of it, after a new header");
        assert_eq!(cpu.block_size(rest), 2 * 1024);
    }

    #[test]
    fn freed_neighbours_are_joined() {
        let mut cpu = test_cpu();
        let blocks: Vec<u32> = (0..3).map(|_| cpu.allocate(1000)).collect();
        let _keep = cpu.allocate(16);
        free_now(&mut cpu, &blocks);
        // Three 1008-byte blocks and two headers between them.
        let joined = cpu.allocate(3 * 1008 + 2 * 16);
        assert_eq!(joined, blocks[0]);
    }

    #[test]
    fn a_free_block_at_the_top_goes_back_to_the_heap() {
        let mut cpu = test_cpu();
        // Fillers below the block, freed after it, push it out of the quarantine.
        let fillers: Vec<u32> = (0..HEAP_QUARANTINE).map(|_| cpu.allocate(1)).collect();
        let block = cpu.allocate(4096);
        cpu.release(block);
        for filler in fillers {
            cpu.release(filler);
        }
        assert_eq!(cpu.host.heap_next, block - 16, "the heap shrank back");
        assert!(cpu.host.free.keys().all(|&b| b < cpu.host.heap_next));
        assert_eq!(cpu.allocate(64), block, "the next block starts there again");
    }

    #[test]
    fn big_blocks_leave_the_quarantine_by_size_small_ones_by_count() {
        let mut cpu = test_cpu();
        let small: Vec<u32> = (0..100).map(|_| cpu.allocate(32)).collect();
        for &block in &small {
            cpu.release(block);
        }
        // Forty 1 MiB textures: only about 8 MiB of them wait.
        let big: Vec<u32> = (0..40).map(|_| cpu.allocate(1 << 20)).collect();
        for &block in &big {
            cpu.release(block);
        }
        assert!(cpu.host.quarantine_bytes <= super::HEAP_QUARANTINE_BYTES);
        assert_eq!(cpu.host.quarantine_large.len(), 8);
        assert!(cpu.host.quarantine_large.contains(&big[39]) && !cpu.host.quarantine_large.contains(&big[0]));
        // The small ones still wait: the textures didn't push them out.
        assert!(small.iter().all(|block| cpu.host.quarantine.contains(block)));
        // One block bigger than the limit waits too, alone.
        let huge = cpu.allocate(64 << 20);
        cpu.release(huge);
        assert_eq!(cpu.host.quarantine_large.iter().copied().collect::<Vec<_>>(), vec![huge]);
        let counted: u64 = cpu.host.quarantine_large.iter().map(|&block| cpu.r32(block - 16) as u64).sum();
        assert_eq!(counted, cpu.host.quarantine_bytes);
    }

    #[test]
    fn a_second_free_of_a_block_is_ignored() {
        let mut cpu = test_cpu();
        let block = cpu.allocate(100);
        let _keep = cpu.allocate(16);
        cpu.release(block);
        cpu.release(block);
        cpu.release(0x1234);
        assert_eq!(cpu.host.quarantine.iter().filter(|&&b| b == block).count(), 1);
    }

    #[test]
    fn many_loads_of_mixed_sizes_do_not_grow_the_heap() {
        let mut cpu = test_cpu();
        let mut peak = Vec::new();
        for round in 0..20u32 {
            // A level's textures: sizes differ a little from load to load.
            let blocks: Vec<u32> = (0..2000u32).map(|i| cpu.allocate(1024 + (i * 7 + round * 13) % 60_000)).collect();
            for block in blocks {
                cpu.release(block);
            }
            peak.push(cpu.host.heap_peak);
        }
        assert!(peak[19] - peak[2] < (peak[2] - super::HEAP_START) / 4, "the heap kept growing: {peak:x?}");
    }

    #[test]
    fn blocks_are_aligned_and_do_not_overlap() {
        let mut cpu = test_cpu();
        let blocks: Vec<u32> = [1, 15, 16, 17, 100].iter().map(|&size| cpu.allocate(size)).collect();
        for pair in blocks.windows(2) {
            assert_eq!(pair[0] % 16, 0);
            assert!(pair[1] >= pair[0] + cpu.block_size(pair[0]));
        }
    }

    /// Drakan read a garbage count while loading and asked for nearly 4 GiB: rounded up, the
    /// size wrapped to 0, the heap handed out a block, and GlobalAlloc zeroed 4 GiB from it,
    /// over the runtime's own memory. Such a request fails now, and the heap goes on.
    #[test]
    fn a_request_too_big_for_the_heap_fails_and_changes_nothing() {
        let mut cpu = test_cpu();
        let before = cpu.allocate(16);
        let top = cpu.host.heap_next;
        for size in [u32::MAX, 0xffff_fff8, 0xffff_fff1, super::VIRTUAL_START - super::HEAP_START] {
            assert_eq!(cpu.allocate(size), 0, "{size:#x}");
        }
        assert_eq!(cpu.host.heap_next, top);
        let after = cpu.allocate(16);
        assert!(after > before && after != 0);
    }

    /// DOS/4GW's answer to a memory block it can't give: carry set, error 0x8013, and
    /// nothing filled from address 0.
    #[test]
    fn a_dpmi_block_too_big_fails_with_the_carry_set() {
        let mut cpu = test_cpu();
        cpu.w32(0x100, 0x1234_5678);
        // AX=0501h, BX:CX = 0xffff_fff0 bytes.
        cpu.eax = 0x0501;
        cpu.ebx = 0xffff;
        cpu.ecx = 0xfff0;
        super::dos::interrupt(&mut cpu, 0x31);
        assert!(cpu.cf);
        assert_eq!(cpu.eax & 0xffff, 0x8013);
        assert_eq!(cpu.r32(0x100), 0x1234_5678);
    }
}
