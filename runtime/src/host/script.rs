//! Scripted input and screenshots, so a game can be driven with no display.
//!
//! `RECOMP_SCRIPT` holds steps separated by spaces: `wait:SECONDS`, `shot:NAME`
//! (written to `RECOMP_OUT`), `move:X,Y`, `click:X,Y`, `key:CODE` (a virtual
//! key), `type:TEXT` (characters, as typed), `fps` (the
//! frame rate since the last `fps`; `fps:LEAST,MOST` fails the run outside these), `stick:X,Y` (the left stick, from -1 to 1),
//! `pad:south`, `pad:east` or `pad:start` (a controller button), `trigger:rt` or
//! `trigger:lt` (a trigger pressed and released), `peek:ADDRESS[>OFFSET…]` (prints the
//! 32-bit value there, in hex, read through pointers on the way), `poke:ADDRESS,VALUE`
//! (writes one, both in hex), `answer:yes` or `answer:no` (how questions a
//! mod asks are answered, since there's no window to click) and `quit`. `close-window` ends
//! the run as the window's own X does; no step after it is run.
//! `until-changed:SHOT,PERCENT,SECONDS` and `until-memory:ADDRESS[>OFFSET…]=VALUE,SECONDS`
//! (hex but SECONDS) wait for the game instead of the clock: until the screen differs
//! that much from `shot:SHOT`, or a value in the game's memory equals VALUE; the run
//! fails after SECONDS. `until:NAME,SECONDS` waits for a state a port's mod names with
//! `set_condition`; `until:level,SECONDS` is there without a mod: a level is loaded and
//! has run for a second. `click-until:X,Y,ADDRESS[>OFFSET…]=VALUE,SECONDS` clicks again every
//! 3 s until the value is there, for a menu that shows before it takes input. (From
//! Drakan's runtime, 2026-12-12.)
//! `rows:X,Y,W,H,LEVEL,PERCENT` fails the run unless PERCENT of an area's rows show
//! something of brightness LEVEL (a figure in front of black, drawn whole), and
//! `memory:NAME,ADDRESS,LENGTH` (hex) saves a piece of the game's memory as `NAME.bin`,
//! to compare two builds.
//! `mouse:X,Y` moves the mouse itself by that many game pixels, `button:N,1` and `button:N,0`
//! press and let go of one of its buttons (1 left, 2 middle, 3 right) and `wheel:N` turns its
//! wheel, up being more than 0, as the window's events do. `stall:SECONDS` stops everything for
//! that long, as a frame does that takes too long.
//! For a game with a Windows menu bar: `command:ID` sends a menu command (in
//! hex), `menu` prints the menu as the game has it now, `pick:0,2` picks the
//! entry at those places in its lists, and `dialog:ID` prints a dialog
//! template (in hex).
//! With a display, as under `RECOMP_DISPLAY=1`, `stats` shows or hides the
//! frame counter, `counter:LEAST,MOST` fails the run unless its number is in between,
//! and `window:NAME` saves what the window shows, with the
//! counter or a mod's question over the picture, where `shot` saves the
//! game's frame alone.

use crate::cpu::Cpu;
use crate::host::{ddraw, gamepad};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_CHAR: u32 = 0x102;
const MK_LBUTTON: u32 = 1;

pub struct Script {
    pub steps: VecDeque<String>,
    pub next_step: Instant,
    pub output: String,
    pub fps_mark: (u64, Instant),
    /// What `host::ask` answers with no window: yes unless `answer:no` said otherwise.
    pub answer: bool,
    /// Whether the run has a script at all.
    pub scripted: bool,
    /// When the `until-…` step at the front began waiting.
    pub waiting: Option<Instant>,
    /// When `click-until:` last clicked.
    pub clicked: Option<Instant>,
    /// The game states a port's mods name for `until:NAME`, with `set_condition`.
    pub conditions: Vec<(&'static str, Condition)>,
    /// The game function a `call:` step wants, and its arguments, for `between_frames`.
    pub call: Option<Vec<u32>>,
}

/// The function and arguments of `call:ADDRESS[,ARGUMENT...]`, all hex.
fn call_of(value: &str) -> Option<Vec<u32>> {
    value.split(',').map(|part| u32::from_str_radix(part, 16).ok()).collect()
}

/// Runs what a `call:` step asked for. The Glide swap calls this at its end: the step itself
/// can come anywhere in the game's code, where a function of the game's wouldn't expect
/// to be started. The script goes on meanwhile, so it can play what the function opens.
pub fn between_frames(cpu: &mut Cpu) {
    let Some(call) = cpu.host.script.call.take() else { return };
    let saved = super::timers::Registers::of(cpu);
    println!("call {call:x?}");
    super::call_guest(cpu, call[0], &call[1..]);
    println!("call {:x} returned", call[0]);
    saved.restore(cpu);
}

/// A game state a mod can tell, such as "a mission runs".
pub type Condition = fn(&Cpu) -> bool;

/// Names a game state for the script's `until:NAME,SECONDS`. A second call
/// with the same name replaces the first.
pub fn set_condition(cpu: &mut Cpu, name: &'static str, condition: Condition) {
    let conditions = &mut cpu.host.script.conditions;
    conditions.retain(|(known, _)| *known != name);
    conditions.push((name, condition));
}

/// How often an `until-…` step looks again.
const UNTIL_POLL: Duration = Duration::from_millis(100);

/// How long `click-until:` waits for its click to count before clicking again.
const CLICK_AGAIN: Duration = Duration::from_secs(3);

impl Script {
    pub fn from_environment() -> Script {
        let text = std::env::var("RECOMP_SCRIPT").unwrap_or_default();
        Script {
            steps: text.split_whitespace().map(str::to_string).collect(),
            next_step: Instant::now(),
            output: std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string()),
            fps_mark: (0, Instant::now()),
            answer: true,
            scripted: !text.trim().is_empty(),
            waiting: None,
            call: None,
            clicked: None,
            conditions: vec![("level", super::controller::level_runs)],
        }
    }
}

/// A place in the game's 640x480 pixels. Beside its columns, in a wide view, x is negative
/// or past 639.
fn pair(value: &str) -> (i32, i32) {
    let (x, y) = value.split_once(',').unwrap_or((value, "0"));
    (x.parse().unwrap_or(0), y.parse().unwrap_or(0))
}

/// `ADDRESS>OFFSET>OFFSET…` in hex: the value at ADDRESS, then for each offset the
/// value at what was read plus the offset. None when a pointer on the way is 0
/// (not set up yet) or the text isn't hex.
fn read_chain(cpu: &Cpu, chain: &str) -> Option<u32> {
    let mut parts = chain.split('>').map(|part| u32::from_str_radix(part, 16).ok());
    let mut value = cpu.r32(parts.next()??);
    for offset in parts {
        if value == 0 {
            return None;
        }
        value = cpu.r32(value.wrapping_add(offset?));
    }
    Some(value)
}

/// Moves the pointer to a place, and clicks there if asked: for the window's messages
/// and for a DOS program's mouse handler.
fn move_and_click(cpu: &mut Cpu, x: i32, y: i32, click: bool) {
    let (first, last) = super::glide::pointer_columns(cpu);
    let (x, y) = (x.clamp(first, last), y.clamp(0, 479));
    cpu.host.pointer = (x as u32, y as u32);
    // A DOS program that moves its own pointer by the mouse's
    // movement follows ours exactly once both sit in an edge,
    // so a move into an edge pushes on past it.
    if cpu.host.timers.dos {
        const PAST: i32 = 1000;
        let push = |at: i32, first: i32, last: i32| if at <= first { -PAST } else if at >= last { PAST } else { 0 };
        crate::host::dos::push_past_edge(cpu, push(x, first, last), push(y, 0, 479));
    }
    let position = (x as u32 & 0xffff) | ((y as u32) << 16);
    cpu.host.post((WM_MOUSEMOVE, 0, position));
    if click {
        cpu.host.post((WM_LBUTTONDOWN, MK_LBUTTON, position));
        cpu.host.post((WM_LBUTTONUP, 0, position));
        // A DOS program's mouse handler hears the left button go
        // down and up.
        crate::host::dos::mouse_button_state(cpu, 1);
        crate::host::dos::mouse_button_state(cpu, 0);
    }
}

fn print_menu(items: &[crate::host::video::menu::Item], depth: usize) {
    for (place, item) in items.iter().enumerate() {
        let state = format!("{}{}", if item.disabled { " greyed" } else { "" }, if item.checked { " ticked" } else { "" });
        let what = if item.separator { "line".to_string() } else { format!("{:?} {:x}", item.text, item.command) };
        println!("menu {}{place} {what}{state}", "  ".repeat(depth));
        print_menu(&item.children, depth + 1);
    }
}

/// How many different colours an RGB picture has, counting up to 256.
pub(crate) fn colours(pixels: &[u8]) -> usize {
    let mut seen = std::collections::HashSet::new();
    for pixel in pixels.chunks_exact(3) {
        seen.insert((pixel[0], pixel[1], pixel[2]));
        if seen.len() >= 256 {
            break;
        }
    }
    seen.len()
}

thread_local! {
    /// Every `shot` of the run by name, for `changed:` to compare with.
    static SHOTS: std::cell::RefCell<std::collections::HashMap<String, (u32, u32, Vec<u8>)>> = Default::default();
}

/// The picture on screen as RGB: Glide's or DirectDraw's, or a DOS program's
/// VGA or VESA picture when it isn't using Glide.
fn picture_now(cpu: &mut Cpu) -> Option<(u32, u32, Vec<u8>)> {
    ddraw::current_frame(cpu).or_else(|| {
        let picture = cpu.host.timers.dos.then(|| super::vga::frame(cpu)).flatten()?;
        let bytes = picture.iter().flat_map(|p| [((p >> 11) as u32 * 255 / 31) as u8, ((p >> 5 & 63) as u32 * 255 / 63) as u8, ((p & 31) as u32 * 255 / 31) as u8]);
        Some((super::GAME_WIDTH as u32, super::GAME_HEIGHT as u32, bytes.collect()))
    })
}

/// The width in game pixels of Glide's pictures (`host::aspect`), 640 before
/// Glide opens or without it.
fn canvas_of(cpu: &Cpu) -> u32 {
    cpu.host.glide.as_ref().map_or(super::GAME_WIDTH, |glide| glide.canvas) as u32
}

fn remember(name: &str, width: u32, height: u32, pixels: &[u8]) {
    SHOTS.with(|shots| shots.borrow_mut().insert(name.to_string(), (width, height, pixels.to_vec())));
}

/// The share of pixels, from 0 to 1, that differ between two RGB pictures.
/// Pictures of different sizes differ entirely.
pub(crate) fn changed_share(a: (u32, u32, &[u8]), b: (u32, u32, &[u8])) -> f64 {
    if a.0 != b.0 || a.1 != b.1 || a.2.len() != b.2.len() || a.2.is_empty() {
        return 1.0;
    }
    let differing = a.2.chunks_exact(3).zip(b.2.chunks_exact(3)).filter(|(x, y)| x != y).count();
    differing as f64 / (a.2.len() / 3) as f64
}

/// The brightness of each pixel in an area given in game pixels (640x480),
/// from 0 to 255, from an RGB picture of any size. `canvas` is the width in
/// game pixels of a Glide picture (`host::aspect`): on a wider canvas the
/// game's 640 columns are its middle. A picture of 4:3's shape is taken as
/// 640 wide whatever `canvas` says, as one from before Glide opened is.
pub(crate) fn area_brightness((width, height, pixels): (u32, u32, &[u8]), [x, y, w, h]: [u32; 4], canvas: u32) -> Vec<f64> {
    let canvas = if width * 3 == height * 4 { 640 } else { canvas.max(640) };
    let (sx, sy) = (width as f64 / canvas as f64, height as f64 / 480.0);
    let margin = ((canvas - 640) / 2) as f64;
    let mut values = Vec::new();
    for gy in y..(y + h).min(480) {
        for gx in x..(x + w).min(640) {
            let (px, py) = (((gx as f64 + margin + 0.5) * sx) as u32, ((gy as f64 + 0.5) * sy) as u32);
            let at = ((py.min(height - 1) * width + px.min(width - 1)) * 3) as usize;
            let (r, g, b) = (pixels[at] as f64, pixels[at + 1] as f64, pixels[at + 2] as f64);
            values.push(0.299 * r + 0.587 * g + 0.114 * b);
        }
    }
    values
}

/// The share, from 0 to 1, of an area's rows with a pixel at least as bright
/// as `level`. `values` is `area_brightness`'s, `width` the area's.
pub(crate) fn filled_rows(values: &[f64], width: usize, level: f64) -> f64 {
    let rows = values.chunks(width.max(1));
    let count = rows.len().max(1);
    rows.filter(|row| row.iter().any(|value| *value >= level)).count() as f64 / count as f64
}

/// The mean and standard deviation of some values.
pub(crate) fn mean_and_spread(values: &[f64]) -> (f64, f64) {
    let count = values.len().max(1) as f64;
    let mean = values.iter().sum::<f64>() / count;
    let spread = (values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / count).sqrt();
    (mean, spread)
}

/// How much of a picture looks like TV static, from 0 to 1: the share of
/// neighbouring game pixels in the middle of the screen whose brightness
/// jumps by more than 60. A 3D scene or a menu stays far below a tenth;
/// Extreme Assault's static, in 2x2 blocks, measures about 0.3.
pub(crate) fn static_share(picture: (u32, u32, &[u8]), canvas: u32) -> f64 {
    let values = area_brightness(picture, [120, 120, 400, 240], canvas);
    let jumps = values.windows(2).filter(|pair| (pair[0] - pair[1]).abs() > 60.0).count();
    jumps as f64 / values.len().max(2) as f64
}

#[cfg(test)]
mod tests {
    #[test]
    fn area_measures() {
        // A 4x2 picture scaled to the game's 640x480: left half black, right white.
        let pixels: Vec<u8> = (0..8).flat_map(|i| if i % 4 < 2 { [0u8; 3] } else { [255u8; 3] }).collect();
        let values = super::area_brightness((4, 2, &pixels), [0, 0, 640, 480], 640);
        let (mean, spread) = super::mean_and_spread(&values);
        assert!((mean - 127.5).abs() < 0.5 && (spread - 127.5).abs() < 0.5);
        assert_eq!(super::mean_and_spread(&super::area_brightness((4, 2, &pixels), [0, 0, 320, 480], 640)), (0.0, 0.0));
        // Noise: alternating pixels at the game's size.
        let noise: Vec<u8> = (0..640 * 480).flat_map(|i| if (i + i / 640) % 2 == 0 { [0u8; 3] } else { [255u8; 3] }).collect();
        assert!(super::static_share((640, 480, &noise), 640) > 0.9);
        assert!(super::static_share((4, 2, &pixels), 640) < 0.01);
        // The same 640x480 noise in the middle of a black 854-wide canvas is found
        // at the same game positions, and a 4:3 picture ignores the canvas.
        let wide: Vec<u8> = (0..854 * 480).flat_map(|i| {
            let (x, y) = (i % 854, i / 854);
            if (107..747).contains(&x) && (x - 107 + y) % 2 == 0 { [255u8; 3] } else { [0u8; 3] }
        }).collect();
        assert!(super::static_share((854, 480, &wide), 854) > 0.9);
        assert_eq!(super::mean_and_spread(&super::area_brightness((854, 480, &wide), [0, 0, 1, 480], 854)).0 > 0.0, true);
        assert!(super::static_share((640, 480, &noise), 854) > 0.9);
    }

    #[test]
    fn a_call_step_names_a_function_and_its_arguments() {
        assert_eq!(super::call_of("10a46ac,17"), Some(vec![0x10a46ac, 0x17]));
        assert_eq!(super::call_of("10a46ac"), Some(vec![0x10a46ac]));
        assert_eq!(super::call_of("10a46ac,room"), None);
        assert_eq!(super::call_of(""), None);
    }

    #[test]
    fn filled_rows_tells_a_whole_figure_from_one_with_rows_missing() {
        // A figure 40 wide and 80 high on black, whole and with one row in eight.
        let picture = |every: usize| -> Vec<u8> {
            (0..640 * 480).flat_map(|i| {
                let (x, y) = (i % 640, i / 640);
                if (220..260).contains(&x) && (185..265).contains(&y) && y % every == 0 { [90u8, 40, 30] } else { [0u8; 3] }
            }).collect()
        };
        let share = |pixels: &[u8]| super::filled_rows(&super::area_brightness((640, 480, pixels), [200, 185, 100, 80], 640), 100, 30.0);
        assert_eq!(share(&picture(1)), 1.0);
        assert_eq!(share(&picture(8)), 0.125);
        assert_eq!(super::filled_rows(&[], 100, 30.0), 0.0);
    }

    #[test]
    fn changed_share_counts_differing_pixels() {
        let a = [0u8; 12];
        let mut b = a;
        b[3] = 9;
        assert_eq!(super::changed_share((2, 2, &a), (2, 2, &a)), 0.0);
        assert_eq!(super::changed_share((2, 2, &a), (2, 2, &b)), 0.25);
        assert_eq!(super::changed_share((2, 2, &a), (4, 1, &b)), 1.0);
    }

    #[test]
    fn read_chain_follows_pointers_and_stops_at_null() {
        let mut cpu = crate::cpu::test_cpu();
        cpu.w32(0x1000, 0x2000);
        cpu.w32(0x2010, 0x3000);
        cpu.w32(0x3004, 0x2a);
        assert_eq!(super::read_chain(&cpu, "1000"), Some(0x2000));
        assert_eq!(super::read_chain(&cpu, "1000>10>4"), Some(0x2a));
        assert_eq!(super::read_chain(&cpu, "1100>10"), None);
        assert_eq!(super::read_chain(&cpu, "zz"), None);
    }

    #[test]
    fn colours_counts_distinct_pixels() {
        assert_eq!(super::colours(&[0; 30]), 1);
        assert_eq!(super::colours(&[0, 0, 0, 1, 0, 0, 0, 0, 0]), 2);
        let many: Vec<u8> = (0..1000u32).flat_map(|i| [i as u8, (i >> 8) as u8, 0]).collect();
        assert_eq!(super::colours(&many), 256);
    }
}

/// Writes a PNG with stored blocks: it needs no compression library.
pub(crate) fn write_png(path: &str, width: u32, height: u32, pixels: &[u8]) {
    fn crc(data: &[u8]) -> u32 {
        let mut value = 0xffff_ffffu32;
        for &byte in data {
            value ^= byte as u32;
            for _ in 0..8 {
                value = if value & 1 != 0 { (value >> 1) ^ 0xedb8_8320 } else { value >> 1 };
            }
        }
        !value
    }
    fn chunk(file: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        file.extend((data.len() as u32).to_be_bytes());
        let start = file.len();
        file.extend(kind);
        file.extend(data);
        let check = crc(&file[start..]);
        file.extend(check.to_be_bytes());
    }
    let mut raw = Vec::new();
    for row in pixels.chunks((width * 3) as usize) {
        raw.push(0);
        raw.extend(row);
    }
    let mut stream = vec![0x78, 1];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (index, block) in blocks.iter().enumerate() {
        stream.push(u8::from(index + 1 == blocks.len()));
        stream.extend((block.len() as u16).to_le_bytes());
        stream.extend((!(block.len() as u16)).to_le_bytes());
        stream.extend(*block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    stream.extend(((b << 16) | a).to_be_bytes());
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend(width.to_be_bytes());
    header.extend(height.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    chunk(&mut file, b"IHDR", &header);
    chunk(&mut file, b"IDAT", &stream);
    chunk(&mut file, b"IEND", &[]);
    if let Err(error) = std::fs::write(path, file) {
        println!("couldn't write {path}: {error}");
    }
}

/// Runs every step that's due. Called each time the game looks for messages.
pub fn advance(cpu: &mut Cpu) {
    while Instant::now() >= cpu.host.script.next_step {
        let Some(step) = cpu.host.script.steps.pop_front() else { return };
        let (name, value) = step.split_once(':').unwrap_or((&step, ""));
        match name {
            "wait" => {
                let seconds: f64 = value.parse().unwrap_or(0.0);
                cpu.host.script.next_step = Instant::now() + Duration::from_secs_f64(seconds);
            }
            // `look:NAME`: keeps the picture for later checks, as `shot` does,
            // without writing a file, for bursts.
            "look" => {
                if let Some((width, height, pixels)) = picture_now(cpu) {
                    remember(value, width, height, &pixels);
                }
            }
            "shot" => match picture_now(cpu) {
                Some((width, height, pixels)) => {
                    let path = format!("{}/{value}.png", cpu.host.script.output);
                    write_png(&path, width, height, &pixels);
                    // Checks fail a black or flat frame by this count.
                    println!("frame {} saved as {value}.png, {} colours", cpu.host.draw.frames, colours(&pixels));
                    remember(value, width, height, &pixels);
                }
                None => println!("no frame yet for {value}"),
            },
            "window" => match cpu.host.video.as_mut().and_then(|video| video.window_picture()) {
                Some((width, height, pixels)) => {
                    let path = format!("{}/{value}.png", cpu.host.script.output);
                    write_png(&path, width, height, &pixels);
                    println!("window saved as {value}.png");
                }
                None => println!("no window drawn with OpenGL for {value}"),
            },
            "stats" => crate::host::video::toggle_stats(cpu),
            // `mark:NAME`: what the game asks of the host from here on belongs
            // to NAME, listed in the log (see `surface`).
            "mark" => crate::host::surface::mark(value),
            "move" | "click" => {
                let (x, y) = pair(value);
                move_and_click(cpu, x, y, name == "click");
            }
            // `click-until:X,Y,ADDRESS[>OFFSET…]=VALUE,SECONDS` (hex but X, Y and
            // SECONDS): clicks, and clicks again every 3 s until the value is
            // there, such as the next menu's number; the run fails after SECONDS.
            // A menu can show before it takes input (Drakan's main menu ignored
            // a click 2 s after it appeared when the game started slowly).
            "click-until" => {
                let mut parts = value.splitn(3, ',');
                let (x, y) = (parts.next().unwrap_or("0").parse().unwrap_or(0i32), parts.next().unwrap_or("0").parse().unwrap_or(0i32));
                let rest = parts.next().unwrap_or("");
                let (condition, seconds) = rest.rsplit_once(',').unwrap_or((rest, "60"));
                let limit = Duration::from_secs_f64(seconds.parse().unwrap_or(60.0));
                let (chain, wanted) = condition.split_once('=').unwrap_or((condition, "0"));
                let wanted = u32::from_str_radix(wanted, 16).unwrap_or(0);
                let since = *cpu.host.script.waiting.get_or_insert_with(Instant::now);
                if read_chain(cpu, chain) == Some(wanted) {
                    cpu.host.script.waiting = None;
                    cpu.host.script.clicked = None;
                    println!("click-until:{condition} after {:.1} s: ok", since.elapsed().as_secs_f64());
                    continue;
                }
                if since.elapsed() > limit {
                    println!("expect failed: click-until:{condition} not reached in {seconds} s");
                    std::process::exit(3);
                }
                if cpu.host.script.clicked.map_or(true, |at| at.elapsed() >= CLICK_AGAIN) {
                    if cpu.host.script.clicked.is_some() {
                        println!("click-until: {x},{y} again, {chain} is still {:?}", read_chain(cpu, chain));
                    }
                    cpu.host.script.clicked = Some(Instant::now());
                    move_and_click(cpu, x, y, true);
                }
                let again = step.clone();
                cpu.host.script.steps.push_front(again);
                cpu.host.script.next_step = Instant::now() + UNTIL_POLL;
                return;
            }
            // `until-changed:SHOT,PERCENT,SECONDS`: waits until the screen differs that
            // much from an earlier shot, then goes on; the run fails after SECONDS.
            // Fixed waits made zones flaky when three ran at once and the game was
            // slower (Drakan, 2026-12-12).
            // `until-memory:ADDRESS[>OFFSET…]=VALUE,SECONDS`, hex but SECONDS: waits until the
            // 32-bit value equals VALUE. Each `>OFFSET` reads a pointer first and adds the
            // offset, so a zone can wait on an engine's state.
            // `until:NAME,SECONDS`: waits for a game state a mod named with `set_condition`.
            "until" | "until-changed" | "until-memory" => {
                let (condition, seconds) = value.rsplit_once(',').unwrap_or((value, "60"));
                let limit = Duration::from_secs_f64(seconds.parse().unwrap_or(60.0));
                let met = if name == "until" {
                    let found = cpu.host.script.conditions.iter().find(|(known, _)| *known == condition).map(|(_, test)| *test);
                    let Some(test) = found else {
                        println!("expect failed: no mod tells the state until:{condition}");
                        std::process::exit(3);
                    };
                    test(cpu)
                } else if name == "until-memory" {
                    let (chain, wanted) = condition.split_once('=').unwrap_or((condition, "0"));
                    let wanted = u32::from_str_radix(wanted, 16).unwrap_or(0);
                    read_chain(cpu, chain) == Some(wanted)
                } else {
                    let (shot, percent) = condition.split_once(',').unwrap_or((condition, "20"));
                    let percent: f64 = percent.parse().unwrap_or(20.0);
                    let earlier = SHOTS.with(|shots| shots.borrow().get(shot).cloned());
                    match (earlier, picture_now(cpu)) {
                        (Some((w, h, old)), Some((width, height, now))) => changed_share((w, h, &old), (width, height, &now)) * 100.0 >= percent,
                        _ => false,
                    }
                };
                let since = *cpu.host.script.waiting.get_or_insert_with(Instant::now);
                if met {
                    cpu.host.script.waiting = None;
                    println!("{name}:{condition} after {:.1} s: ok", since.elapsed().as_secs_f64());
                } else if since.elapsed() > limit {
                    println!("expect failed: {name}:{condition} not reached in {seconds} s");
                    std::process::exit(3);
                } else {
                    let again = step.clone();
                    cpu.host.script.steps.push_front(again);
                    cpu.host.script.next_step = Instant::now() + UNTIL_POLL;
                    return;
                }
            }
            // `mousedown:X,Y` and `mouseup` hold and let go of the left button,
            // for a DOS game that walks while it is held (Lands of Lore II); `click`
            // lets go at once.
            "mousedown" => {
                let (x, y) = pair(value);
                move_and_click(cpu, x, y, false);
                crate::host::dos::mouse_button_state(cpu, 1);
            }
            "mouseup" => crate::host::dos::mouse_button_state(cpu, 0),
            "stall" => {
                println!("stall:{value} after {} looks for a key without one since the last frame", cpu.host.pad.controller.no_key);
                std::thread::sleep(Duration::from_secs_f64(value.parse().unwrap_or(1.0)));
            }
            "mouse" => {
                let (x, y) = pair(value);
                if !crate::host::modern::mouse_moved(cpu, x as f32, y as f32) {
                    let (at_x, at_y) = cpu.host.pointer;
                    move_and_click(cpu, at_x as i32 + x, at_y as i32 + y, false);
                }
            }
            "button" => {
                let (number, down) = pair(value);
                if !crate::host::modern::mouse_button(cpu, number as u8, down != 0) && number != 2 {
                    gamepad::click(cpu, if number == 1 { gamepad::MK_LBUTTON } else { gamepad::MK_RBUTTON }, down != 0);
                }
            }
            "wheel" => crate::host::modern::wheel(cpu, value.parse().unwrap_or(0.0)),
            // `keydown:CODE` and `keyup:CODE` (a virtual key code, as `key:`): a held
            // key, such as an arrow, for a DOS program that reads scan codes.
            "keydown" | "keyup" => {
                if let Some(scancode) = crate::host::dinput::code_of_virtual_key(value.parse().unwrap_or(0)) {
                    crate::host::controller::player_key(cpu, scancode, name == "keydown");
                }
            }
            "key" if cpu.host.timers.dos => {
                // A DOS program reads scan codes from its keyboard interrupt.
                let code = value.parse().unwrap_or(0);
                if let Some(scancode) = crate::host::dinput::code_of_virtual_key(code) {
                    crate::host::controller::player_key(cpu, scancode, true);
                    crate::host::controller::player_key(cpu, scancode, false);
                }
            }
            "key" => {
                let code = value.parse().unwrap_or(0);
                cpu.host.post((WM_KEYDOWN, code, 0));
                // As the keyboard does: these keys are characters as well.
                if matches!(code, 8 | 9 | 13 | 27) {
                    cpu.host.post((WM_CHAR, code, 0));
                }
                cpu.host.post((WM_KEYUP, code, 0));
            }
            "type" => {
                for character in value.chars().filter(char::is_ascii) {
                    let code = character.to_ascii_uppercase() as u32;
                    cpu.host.post((WM_KEYDOWN, code, 0));
                    cpu.host.post((WM_CHAR, character as u32, 0));
                    cpu.host.post((WM_KEYUP, code, 0));
                }
            }
            "stick" => {
                let (x, y) = value.split_once(',').unwrap_or((value, "0"));
                gamepad::set_axis(cpu, 0, x.parse().unwrap_or(0.0));
                gamepad::set_axis(cpu, 1, y.parse().unwrap_or(0.0));
            }
            // `peek:ADDRESS[>OFFSET…]`, hex, read through pointers as `until-memory:` does.
            "peek" => match read_chain(cpu, value) {
                Some(found) => println!("peek {value} = {found:#x}"),
                None => println!("peek {value}: a null pointer on the way"),
            },
            // `expect:ADDRESS,VALUE[,MASK]`, all in hex: ends the run with an
            // error when the 32-bit value there, masked, differs, so a check
            // can prove the game reached the level or loaded the save it should.
            "expect" => {
                let mut parts = value.split(',').map(|part| u32::from_str_radix(part, 16).unwrap_or(0));
                let (at, wanted, mask) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(u32::MAX));
                let found = cpu.r32(at) & mask;
                if found != wanted & mask {
                    println!("expect failed: {at:x} holds {found:#x}, not {wanted:#x}");
                    std::process::exit(3);
                }
                println!("expect {at:x} = {found:#x}: ok");
            }
            // `pointer:PERCENT`: ends the run with an error when more than PERCENT of
            // the pictures shown since the last `pointer:` step lacked a pointer that
            // was still to be drawn on them (`host::front_pointer`), or none was shown.
            "pointer" => {
                let most: f64 = value.parse().unwrap_or(1.0);
                let front = cpu.host.glide.as_mut().map(|glide| &mut glide.front_pointer);
                let (shown, without, drawn) = front.map_or((0, 0, 0), |front| {
                    (std::mem::take(&mut front.shown), std::mem::take(&mut front.shown_without), std::mem::take(&mut front.times_drawn))
                });
                println!("{shown} pictures shown, {without} without their pointer, which was drawn {drawn} times");
                if shown == 0 || drawn == 0 || without as f64 > shown as f64 * most / 100.0 {
                    println!("expect failed: the pointer isn't whole on {}% of the pictures", 100.0 - most);
                    std::process::exit(3);
                }
            }
            // `glide:open` and `glide:closed`: end the run with an error when the game
            // draws the other way, in software or through Glide. A zone meant for one
            // of them would pass in the other: both draw the same scene.
            "glide" => {
                let found = if cpu.host.glide.is_some() { "open" } else { "closed" };
                if found != value {
                    println!("expect failed: Glide is {found}, not {value}");
                    std::process::exit(3);
                }
                println!("glide {found}: ok");
            }
            // `changed:NAME,PERCENT`: ends the run with an error unless at
            // least PERCENT of the pixels differ from the `shot:NAME` taken
            // earlier, so an animated menu doesn't pass for a new level.
            "changed" => {
                let (name, percent) = value.split_once(',').unwrap_or((value, "20"));
                let percent: f64 = percent.parse().unwrap_or(20.0);
                let earlier = SHOTS.with(|shots| shots.borrow().get(name).cloned());
                let share = match (earlier, picture_now(cpu)) {
                    (Some((w, h, old)), Some((width, height, now))) => changed_share((w, h, &old), (width, height, &now)) * 100.0,
                    _ => 0.0,
                };
                if share < percent {
                    println!("expect failed: only {share:.1}% of the screen changed from {name}, not {percent}%");
                    std::process::exit(3);
                }
                println!("changed {share:.1}% from {name}: ok");
            }
            // `varied:X,Y,W,H,MIN` and `bright:X,Y,W,H,MIN`, in game pixels:
            // end the run with an error unless the area's brightness spreads
            // by at least MIN (a see-through box or HUD panel, not a solid
            // one), or averages at least MIN (no dark band where the 3D shows).
            "varied" | "bright" => {
                let numbers: Vec<f64> = value.split(',').map(|part| part.trim().parse().unwrap_or(0.0)).collect();
                let area = [0, 1, 2, 3].map(|index| numbers.get(index).copied().unwrap_or(0.0) as u32);
                let least = numbers.get(4).copied().unwrap_or(0.0);
                let canvas = canvas_of(cpu);
                let measured = picture_now(cpu).map(|(width, height, pixels)| {
                    let (mean, spread) = mean_and_spread(&area_brightness((width, height, &pixels), area, canvas));
                    if name == "varied" { spread } else { mean }
                });
                let measured = measured.unwrap_or(0.0);
                if measured < least {
                    println!("expect failed: {name} {value} measured {measured:.1}");
                    std::process::exit(3);
                }
                println!("{name} {value} measured {measured:.1}: ok");
            }
            // `rows:X,Y,W,H,LEVEL,PERCENT`, in game pixels: ends the run with
            // an error unless PERCENT of the area's rows have a pixel of
            // brightness LEVEL or more. For a figure in front of black: one
            // drawn with rows missing, or not there, falls short (Lands of
            // Lore II's soldier, one row in eight, 2026-12-22).
            "rows" => {
                let numbers: Vec<f64> = value.split(',').map(|part| part.trim().parse().unwrap_or(0.0)).collect();
                let number = |index: usize| numbers.get(index).copied().unwrap_or(0.0);
                let area = [0, 1, 2, 3].map(|index| number(index) as u32);
                let canvas = canvas_of(cpu);
                let share = picture_now(cpu).map_or(0.0, |(width, height, pixels)| {
                    filled_rows(&area_brightness((width, height, &pixels), area, canvas), area[2] as usize, number(4)) * 100.0
                });
                if share < number(5) {
                    println!("expect failed: rows {value} measured {share:.1}%");
                    std::process::exit(3);
                }
                println!("rows {value} measured {share:.1}%: ok");
            }
            // `blended:MIN`: ends the run with an error unless Glide's last
            // frame blended at least MIN pixels of 2D through the pixel
            // pipeline (Extreme Assault's shadows, see-through boxes, radar
            // and HUD), whatever the scene behind them.
            "blended" => {
                let least: u64 = value.trim().parse().unwrap_or(1);
                let found = super::glide::blended_last_frame(cpu);
                if found < least {
                    println!("expect failed: the last frame blended {found} pixels of 2D, not {least}");
                    std::process::exit(3);
                }
                println!("blended {found} pixels: ok");
            }
            // `copied:MAX`: ends the run with an error when Glide's last frame
            // copied more than MAX pixels of 2D. Extreme Assault's HUD is a
            // small part of the screen; a 640x480 copy of the 3D drawn back
            // over the scene (301,235 pixels) made missions look 640x480.
            "copied" => {
                let most: u64 = value.trim().parse().unwrap_or(u64::MAX);
                let found = super::glide::copied_last_frame(cpu);
                if found > most {
                    println!("expect failed: the last frame copied {found} pixels of 2D, more than {most}");
                    std::process::exit(3);
                }
                println!("copied {found} pixels: ok");
            }
            // `noisy:PREFIX`: ends the run with an error unless one of the
            // shots whose names start with PREFIX shows TV static, as Extreme
            // Assault's briefings do at each cut. A burst of shots catches it.
            "noisy" => {
                let canvas = canvas_of(cpu);
                let best = SHOTS.with(|shots| {
                    shots.borrow().iter().filter(|(shot, _)| shot.starts_with(value)).map(|(_, (w, h, pixels))| static_share((*w, *h, pixels), canvas)).fold(0.0, f64::max)
                });
                // Extreme Assault's static comes in 2x2 blocks, so at most
                // every second pair of neighbours jumps: it measures about 30%.
                if best < 0.15 {
                    println!("expect failed: no shot {value}* shows static (most {:.0}%)", best * 100.0);
                    std::process::exit(3);
                }
                println!("noisy {value}: {:.0}% static: ok", best * 100.0);
            }
            // Writes a 32-bit value, both in hex, such as a level number, so a
            // check can start where the game would otherwise take hours to reach.
            "poke" => {
                let (at, wanted) = value.split_once(',').unwrap_or((value, "0"));
                let (at, wanted) = (u32::from_str_radix(at, 16).unwrap_or(0), u32::from_str_radix(wanted, 16).unwrap_or(0));
                cpu.w32(at, wanted);
                println!("poke {at:x} = {wanted:#x}");
            }
            // `call:ADDRESS[,ARGUMENT...]` (hex): the game runs that function of its own
            // between two frames, such as one a map trigger would (`between_frames`).
            "call" => match call_of(value) {
                Some(call) => cpu.host.script.call = Some(call),
                None => {
                    println!("expect failed: call:{value} isn't an address and arguments in hex");
                    std::process::exit(3);
                }
            },
            // `memory:NAME,ADDRESS,LENGTH` (hex): saves that part of the game's
            // memory as NAME.bin, to compare two builds or runs outside the game.
            "memory" => {
                let mut parts = value.split(',');
                let name = parts.next().unwrap_or("memory");
                let mut number = || u32::from_str_radix(parts.next().unwrap_or("0"), 16).unwrap_or(0);
                let (at, length) = (number(), number());
                let path = format!("{}/{name}.bin", cpu.host.script.output);
                match std::fs::write(&path, cpu.bytes(at, length)) {
                    Ok(()) => println!("memory {at:x} to {:x} saved as {name}.bin", at.wrapping_add(length)),
                    Err(error) => println!("memory {at:x}: can't write {path}: {error}"),
                }
            }
            // Holds a controller axis, numbered as SDL does (0 and 1 the left
            // stick's x and y, 2 and 3 the right's), at a value from -1 to 1,
            // until another `axis` step moves it.
            "axis" => {
                let (axis, amount) = value.split_once(',').unwrap_or((value, "0"));
                let (axis, amount) = (axis.parse().unwrap_or(0), amount.parse().unwrap_or(0.0));
                println!("axis {axis} at {amount}, the pointer at {:?}", cpu.host.pointer);
                gamepad::set_axis(cpu, axis, amount);
            }
            // Holds or lets go of a controller button, by SDL's number (0 is
            // south, 1 east, 2 west, 3 north): `hold:0,1` and `hold:0,0`.
            "hold" => {
                let (button, down) = value.split_once(',').unwrap_or((value, "1"));
                gamepad::set_button(cpu, button.parse().unwrap_or(0), down != "0");
            }
            "trigger" => {
                let axis = if value == "lt" { gamepad::AXIS_LEFT_TRIGGER } else { gamepad::AXIS_RIGHT_TRIGGER };
                println!("trigger {value} at {:?}", cpu.host.pointer);
                gamepad::set_axis(cpu, axis, 1.0);
                gamepad::set_axis(cpu, axis, 0.0);
            }
            "pad" => {
                let button = match value {
                    "east" => gamepad::BUTTON_EAST,
                    "start" => gamepad::BUTTON_START,
                    _ => gamepad::BUTTON_SOUTH,
                };
                println!("pad {value} at {:?}", cpu.host.pointer);
                gamepad::set_button(cpu, button, true);
                gamepad::set_button(cpu, button, false);
            }
            // Presses one of the port's hotkeys, by its name in `host/hotkeys.rs`.
            "hotkey" => crate::host::video::script_hotkey(cpu, value),
            // Opens the port's menu and presses these in it (`video::options` has their names).
            "controls-menu" => crate::host::controls_menu::open(cpu, Some(value)),
            // The keyboard layout for names typed after it: `layout:german`.
            "layout" => crate::host::typing::script_layout(value),
            "audio" => {
                println!("sound peak {:.3}, music peak {:.3}", cpu.host.audio.peak, cpu.host.audio.peak_music);
                cpu.host.audio.peak = 0.0;
                cpu.host.audio.peak_music = 0.0;
            }
            // The number F10 shows, which can differ from what `fps` measures.
            "counter" => {
                let counted = crate::host::video::counted_fps(cpu);
                println!("the frame counter shows {counted:?}");
                let (least, most) = value.split_once(',').unwrap_or((value, value));
                let (least, most) = (least.parse().unwrap_or(0), most.parse().unwrap_or(0));
                if !counted.is_some_and(|counted| (least..=most).contains(&counted)) {
                    println!("expect failed: the frame counter shows {counted:?}, not {least} to {most}");
                    std::process::exit(3);
                }
            }
            "fps" => {
                // Without acceleration the game draws to VESA memory, where only its own count tells frames.
                let frames = cpu.host.glide.as_ref().map_or_else(|| crate::host::controller::level_frames(cpu), |glide| cpu.host.draw.frames + glide.frames);
                let (last_frames, last_time) = std::mem::replace(&mut cpu.host.script.fps_mark, (frames, Instant::now()));
                let seconds = last_time.elapsed().as_secs_f64();
                // The game's count starts again with each level, and Glide's is another one.
                let drawn = frames.saturating_sub(last_frames);
                let rate = drawn as f64 / seconds;
                println!("{rate:.1} frames a second");
                if let Some((least, most)) = value.split_once(',').and_then(|(least, most)| Some((least.parse::<f64>().ok()?, most.parse::<f64>().ok()?))) {
                    if rate < least || rate > most {
                        println!("expect failed: {rate:.1} frames a second, not {least} to {most}");
                        std::process::exit(3);
                    }
                }
                if let Some(glide) = cpu.host.glide.as_mut() {
                    let [drawing, flat, locks, scans, scan_count] = std::mem::take(&mut glide.spent);
                    println!("{:.0}% scanning 2D at {:.1} mode changes a frame", scans / seconds * 100.0, scan_count / drawn.max(1) as f64);
                    println!("{:.0}% of the time drawing, {:.0}% on 2D, {:.1} 2D locks a frame", drawing / seconds * 100.0, flat / seconds * 100.0, locks / drawn.max(1) as f64);
                    println!("longest frame {:.0} ms", std::mem::take(&mut glide.longest_frame) * 1000.0);
                }
                let waited = std::mem::take(&mut cpu.host.waited);
                let presented = std::mem::take(&mut cpu.host.presented);
                println!("{:.0}% asleep, {:.0}% putting frames on screen", waited / seconds * 100.0, presented / seconds * 100.0);
                let (reads, retrace) = std::mem::take(&mut cpu.host.retrace);
                println!("{reads} VGA status reads, {:.0}% asleep in them", retrace / seconds * 100.0);
                // How evenly frames reached the screen, which an average hides.
                let mut shown = std::mem::take(&mut cpu.host.shown_frames);
                if !shown.is_empty() {
                    shown.sort_by(f32::total_cmp);
                    let at = |share: f32| shown[((shown.len() - 1) as f32 * share) as usize];
                    println!(
                        "frames shown {:.1} ms apart in the middle, 10% to 90% {:.1} to {:.1}, 1% {:.1}, longest {:.1}",
                        at(0.5), at(0.1), at(0.9), at(0.99), shown[shown.len() - 1]
                    );
                }
            }
            "profile" => {
                cpu.hits.clear();
                cpu.profiling = true;
            }
            "hits" => {
                cpu.profiling = false;
                let low: u32 = u32::from_str_radix(value, 16).unwrap_or(0);
                let mut hits: Vec<(u32, u64)> = cpu.hits.iter().map(|(a, n)| (*a, *n)).filter(|(a, _)| *a >= low && *a < low + 0x0100_0000).collect();
                hits.sort();
                for (address, count) in hits {
                    println!("hit {:06x} {count}", address - low + 0x40_0000);
                }
            }
            // A menu command, by its id in hexadecimal, as picking it from a
            // Windows menu bar sends it.
            "command" => {
                const WM_COMMAND: u32 = 0x111;
                let id = u32::from_str_radix(value, 16).unwrap_or(0);
                cpu.host.messages.push_back((WM_COMMAND, id, 0));
            }
            // The game's menu as the panel would list it, with what the game
            // has greyed out or ticked.
            "menu" => match cpu.host.menus.get(&cpu.host.menu_shown) {
                Some(items) => print_menu(items, 0),
                None => println!("the window has no menu"),
            },
            // The values on the guest stack that point into the program's code:
            // a rough call stack of where the game is waiting for messages.
            "stack" => {
                let base = cpu.host.modules.first().map_or(0x40_0000, |module| module.base);
                let found: Vec<String> = (0..256u32)
                    .map(|index| cpu.r32(cpu.esp.wrapping_add(index * 4)))
                    .filter(|value| (base + 0x1000..base + 0x9_e400).contains(value))
                    .map(|value| format!("{value:x}"))
                    .collect();
                println!("stack {}", found.join(" "));
            }
            // A tap of Alt, which opens the game's menu anywhere.
            "alt" => cpu.host.menu_wanted = true,
            // Taken before the game starts: see `launcher::snapshot`.
            "launcher" => {}
            // The menu's own last row, Quit, which ends the program.
            "menu-quit" => {
                println!("the player quit from the menu");
                std::process::exit(0);
            }
            // Records the next SECONDS of sound, as mixed, to NAME.wav.
            "record" => {
                let (name, seconds) = value.split_once(',').unwrap_or((value, "10"));
                let path = format!("{}/{name}.wav", cpu.host.script.output);
                crate::host::audio::record(cpu, path, seconds.parse().unwrap_or(10.0));
            }
            // A dialog template of the program, by its number in hexadecimal.
            "dialog" => crate::host::dialog_box::print(cpu, u32::from_str_radix(value, 16).unwrap_or(0)),
            // For the dialog that is open: `press:ID` presses a control,
            // `slide:ID,VALUE` moves a slider and `line:ID,LINE` selects a
            // line of a list. Ids are in hexadecimal.
            "press" | "slide" | "line" => {
                use crate::host::dialog_box::{ask, Asked};
                let (id, number) = value.split_once(',').unwrap_or((value, "0"));
                let id = u32::from_str_radix(id, 16).unwrap_or(0);
                let asked = match name {
                    "press" => Asked::Press(id),
                    "slide" => Asked::Slide(id, number.parse().unwrap_or(0)),
                    _ => Asked::Line(id, number.parse().unwrap_or(0)),
                };
                if !ask(cpu, asked) {
                    println!("no dialog is open for {step}");
                }
            }
            // Picks an entry of the menu by its place in each list, counted
            // from 0, such as `pick:0,0`, as the panel does for a player.
            "pick" => {
                const WM_COMMAND: u32 = 0x111;
                let mut list = cpu.host.menus.get(&cpu.host.menu_shown).map_or(&[][..], |items| &items[..]);
                let mut picked = None;
                for place in value.split(',') {
                    picked = place.parse().ok().and_then(|place: usize| list.get(place));
                    list = picked.map_or(&[][..], |item| &item.children[..]);
                }
                match picked.filter(|item| item.children.is_empty() && !item.separator && !item.disabled) {
                    Some(item) => {
                        println!("picked {} ({:x})", item.text, item.command);
                        let command = item.command;
                        cpu.host.messages.push_back((WM_COMMAND, command, 0));
                    }
                    None => println!("nothing to pick at {value}"),
                }
            }
            "answer" => cpu.host.script.answer = value != "no",
            // Shows one of the port's messages, to look at (`question.png`).
            "message" if value == "reset" => crate::loader::tell_of_reset(cpu),
            "close-window" => {
                println!("the script ended the run by closing the window");
                cpu.host.script.steps.clear();
                super::closing::window(cpu);
            }
            "quit" => {
                println!("the script ended the run");
                std::process::exit(0);
            }
            _ => println!("unknown script step: {step}"),
        }
    }
}
