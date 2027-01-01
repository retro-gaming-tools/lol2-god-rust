//! A settings screen before the game starts: the game folder, how sharp 3D is,
//! window or fullscreen, the game's own switches, and the mods that can be
//! turned off. It uses SDL's built-in
//! 8x8 font, works with the mouse, the keyboard and a controller, and keeps the
//! choices for next time.

use crate::host::{acceleration, aspect, disc, fm_music, frame_rate, hotkeys};
use crate::host::video::{symbol, Event};
use crate::loader::{self, Game, Settings};
use crate::sys;
// Where settings and files go is the host crate's, the same code in every runtime.
pub(crate) use recomp_host::settings::{files_folder, program_folder, program_name, xdg_on};
use recomp_host::settings::{settings_beside_program, with_setting, OLD_SETTINGS_FILE, SETTINGS_HEADER, SETTINGS_OWNER, USER_SETTINGS_FILE, XDG_OFFERED};
#[cfg(test)]
use recomp_host::settings::settings_file;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::Mutex;

mod look;
mod message;
use look::{BAD, DIM, GOOD, PANEL, SELECTED, TEXT, VALUE};
// The bitmap fonts and the tab bar's behaviour are the host crate's, the same in every port.
use recomp_host::font;
use recomp_host::tabs::{self, Tab};

/// Where the tab bar sits: 4 pixels under the header's plate.
const BAR_TOP: f32 = PLATE[1] + PLATE[3] + 4.0;

type Pointer = *mut c_void;

const INIT_VIDEO: u32 = 0x20;
const INIT_GAMEPAD: u32 = 0x2000;
const WINDOW_RESIZABLE: u64 = 0x20;
const LOGICAL_LETTERBOX: c_int = 2;
const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
const ICON_SIZE: c_int = 64;
const EVENT_QUIT: u32 = 0x100;
const EVENT_KEY_DOWN: u32 = 0x300;
const EVENT_MOUSE_MOTION: u32 = 0x400;
const EVENT_MOUSE_BUTTON_DOWN: u32 = 0x401;
const EVENT_GAMEPAD_BUTTON_DOWN: u32 = 0x651;
const EVENT_GAMEPAD_ADDED: u32 = 0x653;
const EVENT_DROP_FILE: u32 = 0x1000;
const KEY_RETURN: u32 = 13;
const KEY_ESCAPE: u32 = 27;
const KEY_SPACE: u32 = 32;
const KEY_RIGHT: u32 = 0x4000_004f;
const KEY_LEFT: u32 = 0x4000_0050;
const KEY_DOWN: u32 = 0x4000_0051;
const KEY_UP: u32 = 0x4000_0052;
const BUTTON_SOUTH: u8 = 0;
const BUTTON_EAST: u8 = 1;
const BUTTON_WEST: u8 = 2;
const KEY_BACKSPACE: u32 = 8;
const KEY_DELETE: u32 = 0x7f;
const BUTTON_START: u8 = 6;
const BUTTON_UP: u8 = 11;
const BUTTON_DOWN: u8 = 12;
const BUTTON_LEFT: u8 = 13;
const BUTTON_RIGHT: u8 = 14;

/// The screen is laid out at 320x240, and scaled up to the window.
const WIDTH: f32 = 320.0;
const HEIGHT: f32 = 240.0;
const CHARACTER: f32 = 8.0;
const MARGIN: f32 = 12.0;
const LONGEST_TEXT: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / CHARACTER) as usize;
/// The window opens at the largest whole scale of 320x240 that fits the screen's usable area
/// with room for a title bar, up to this.
const WINDOW_SCALE: c_int = 4;
/// When the screen's size isn't known: 640x480, which fits a 1024x768 screen.
const FALLBACK_WINDOW_SCALE: c_int = 2;
/// Room for the window's title bar and frame, which the usable area doesn't take off.
const WINDOW_FRAME: c_int = 48;

/// The window's scale for a usable screen area of `usable` (width, height), if known.
fn window_scale(usable: Option<(c_int, c_int)>) -> c_int {
    match usable {
        Some((width, height)) if width > 0 && height > 0 => {
            let fits = (width / WIDTH as c_int).min((height - WINDOW_FRAME) / HEIGHT as c_int);
            fits.clamp(1, WINDOW_SCALE)
        }
        _ => FALLBACK_WINDOW_SCALE,
    }
}
/// The small font is 3/4 as wide as the normal one (6 pixels against 8), so the game's path
/// fits on two lines.
const SMALL: f32 = 0.75;
const SMALL_LONGEST: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / (CHARACTER * SMALL)) as usize;
const FRAME_MILLISECONDS: u32 = 16;

pub enum Outcome {
    Start(Settings),
    Quit,
    /// SDL couldn't open a window, so the game goes on with what it had.
    Unavailable(Settings),
}

/// The launcher shows unless `--play` is given, or a run is scripted or headless.
pub fn wanted(arguments: &[String]) -> bool {
    let scripted = std::env::var("RECOMP_SCRIPT").is_ok_and(|script| !script.trim().is_empty());
    let play = arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--play"));
    !play && !scripted && std::env::var_os("RECOMP_HEADLESS").is_none()
}

/// Whether this start skips the launcher, as its "Skip launcher next time" row chose, and if so
/// fills `settings` with what was saved. The launcher still opens with `--launcher`, with Shift
/// held as the program starts, and when the saved game folder no longer checks out.
pub fn skipped(game: &Game, arguments: &[String], settings: &mut Settings) -> bool {
    if arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--launcher")) {
        return false;
    }
    let gave_folder = arguments.iter().any(|argument| !argument.starts_with("--"));
    load(game, settings, gave_folder);
    if !settings.skip_launcher {
        return false;
    }
    if shift_held() {
        note("Shift held: showing the launcher");
        return false;
    }
    let (status, ok) = folder_status(game, &settings.folder);
    if !ok {
        note(&format!("launcher skipping is on, but the game folder no longer checks out ({status}): showing it"));
        return false;
    }
    // A disc image or a read-only folder needs the launcher to unpack or copy it.
    let path = std::path::Path::new(&settings.folder);
    if super::cds::is_disc(path) || !disc::is_writable(path) {
        return false;
    }
    settings.renderer = loader::usable_renderer(game, &settings.folder, settings.renderer);
    note("skipped, as chosen; --launcher or Shift at start brings it back");
    note_settings(game, settings);
    true
}

/// Whether a Shift key is held now, before any window of ours is open.
fn shift_held() -> bool {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetAsyncKeyState(key: i32) -> i16;
        }
        const VK_SHIFT: i32 = 0x10;
        unsafe { GetAsyncKeyState(VK_SHIFT) < 0 }
    }
    #[cfg(not(windows))]
    unsafe {
        // SDL knows the keyboard only for a window that has the focus, so on Linux this
        // finds Shift only where the system tells SDL at once; `--launcher` always works.
        let library = sys::open_sdl();
        if library.is_null() {
            return false;
        }
        let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
        if !init(INIT_VIDEO) {
            return false;
        }
        let pump: unsafe extern "C" fn() = symbol(library, "SDL_PumpEvents");
        let modifiers: unsafe extern "C" fn() -> u16 = symbol(library, "SDL_GetModState");
        pump();
        const SHIFT: u16 = 0x0003;
        modifiers() & SHIFT != 0
    }
}

/// Reads the hotkeys, and the folders `host::acceleration` is done with, from the saved
/// settings, for every start, the launcher's or not.
pub fn load_hotkeys(game: &Game) {
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    acceleration::read_settings(&text);
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            hotkeys::read_setting(key.trim(), value);
        }
    }
}

/// A step of the launcher in `<program>.log`, written at once in case the next one crashes.
pub(crate) fn note(text: &str) {
    crate::runlog::line(&format!("launcher: {text}"));
}

fn note_settings(game: &Game, settings: &Settings) {
    let renderer = game.renderers.get(settings.renderer).map_or("the game's only one", |(_, label)| *label);
    note(&format!(
        "game {:?}, renderer {renderer}, 3D height {}, aspect {}, fullscreen {}, vsync {}, 3D on the processor {}",
        settings.folder,
        settings.height,
        aspect::NAMES.get(settings.aspect).copied().unwrap_or("?"),
        settings.fullscreen,
        settings.vsync,
        settings.processor
    ));
}

/// Why SDL couldn't do what was asked.
fn sdl_error() -> String {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return "SDL3 couldn't be loaded".to_string();
        }
        let error: unsafe extern "C" fn() -> *const c_char = symbol(library, "SDL_GetError");
        CStr::from_ptr(error()).to_string_lossy().into_owned()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    /// Picks a folder in a folder dialog. The folder itself is shown above the rows, which
    /// is information and no row.
    Folder,
    /// Picks a disc image, or a folder by a file in it.
    File,
    /// Picks patch 1.30, for the CD version without it.
    Patch,
    /// The picture's shape (`host::aspect::next_shape`): the display's, 4:3 as the original,
    /// or wider; Glide only.
    Aspect,
    /// The 3D's size in that shape (`host::aspect::next_height`): as large as the display
    /// takes it, or a standard size; Glide only.
    Scale,
    /// Anti-aliasing of Glide on the graphics card (`recomp_msaa`): Off, 2x, 4x, 8x.
    Msaa,
    Display,
    Scaling,
    Renderer,
    /// Frames a second at most (`host::frame_rate`).
    FrameRate,
    /// What plays the game's MIDI music (`host::fm_music`).
    MidiMusic,
    /// Whether each picture waits for the display's refresh. The F7 hotkey changes it in play.
    Vsync,
    Language,
    Switch(usize),
    Mod(usize),
    /// Where settings, `recomp.log` and unpacked discs go: beside the program or in the XDG
    /// folders (Linux only).
    Files,
    /// Whether a press crouches and the next stands up, for the game's key and the controller's
    /// X (`host::controller`), instead of crouching while held.
    CrouchToggle,
    /// The original's mouse and keys, or the modern layout (`host::modern`).
    Controls,
    /// Whether the mouse looks up and down there.
    MouseTilt,
    /// Whether later starts go straight into the game. Offered once the game folder checks out.
    SkipLauncher,
    /// One of the port's own keys, on the Hotkeys tab: Enter waits for the next key.
    Hotkey(usize),
    /// Puts every hotkey back to its default.
    HotkeysReset,
    /// Start and Quit are in the footer of every tab, after the tab's rows.
    Start,
    Quit,
}

/// What the player picked or dropped, as the game's place: a disc image stays
/// as it is, any other file stands for the folder it's in, and a folder inside
/// the game, such as the one holding the program on a copy of a disc, stands
/// for the folder above it when only that one has the game's files.
fn game_place(game: &Game, picked: &str) -> String {
    let path = std::path::Path::new(picked);
    if disc::is_image(path) && disc::Disc::open(path).is_ok() {
        return picked.to_string();
    }
    let folder = if path.is_dir() { path.to_path_buf() } else { path.parent().map(|p| p.to_path_buf()).unwrap_or_default() };
    let passes = |folder: &std::path::Path| loader::check_files(game, &folder.to_string_lossy()).is_ok();
    // A mounted CD or DVD whose game is somewhere on it stands for its drive.
    if !passes(&folder) {
        if let Some(drive) = loader::disc_drive(&folder).filter(|drive| loader::check_image(game, drive).is_ok()) {
            return drive.display().to_string();
        }
    }
    // A folder that holds only the disc image, such as a `.bin` and its `.cue`, or the images
    // of the game's four CDs. A folder with the game at 1.06 is itself.
    if !passes(&folder) && !super::rtpatch::wanted(&folder.to_string_lossy()) {
        if let Some(image) = super::cds::image_in(&folder) {
            return image.display().to_string();
        }
        if let Some(image) = disc::image_in(&folder).filter(|image| disc::Disc::open(image).is_ok()) {
            return image.display().to_string();
        }
    }
    match folder.parent() {
        Some(above) if !passes(&folder) && passes(above) => above.display().to_string(),
        // A CD's `INSTALL` folder, which has the program, stands for the CD.
        Some(above) if !passes(&folder) && folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("INSTALL")) && super::cds::is_disc_folder(above) => above.display().to_string(),
        _ => folder.display().to_string(),
    }
}

/// Unpacks a chosen disc image beside the program, showing how far
/// it is, and returns that folder. A folder that already holds this image's
/// version is used as it is (see `loader::unpack_target`).
fn unpack_image(sdl: &Sdl, game: &Game, image: &str) -> Result<String, String> {
    loader::unpack_image(game, std::path::Path::new(image), &mut unpack_progress(sdl, game))
}

/// Takes what the player picked or dropped as the game, with a renderer it can
/// run, and returns what to show.
fn choose_game(game: &Game, settings: &mut Settings, picked: &str) -> (String, bool) {
    settings.folder = game_place(game, picked);
    settings.renderer = loader::usable_renderer(game, &settings.folder, settings.renderer);
    folder_status(game, &settings.folder)
}

/// What Start does before the launcher closes: unpacks a chosen disc image. The
/// image stays the choice that's saved, and `loader::run` finds its copy again.
fn prepare_start(game: &Game, settings: &Settings, progress: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let chosen = std::path::Path::new(&settings.folder);
    if super::cds::is_disc(chosen) {
        loader::unpack_image(game, chosen, progress)?;
    }
    // A game folder that can't be written to, such as a mounted disc, is copied: the game
    // saves beside its files. The disc stays the choice, and `loader::run` finds the copy.
    loader::copy_read_only(game, &settings.folder, progress)?;
    Ok(())
}

/// The page while a disc is unpacked: the title, how far it is, and a bar.
fn draw_progress(sdl: &Sdl, game: &Game, percent: u64) {
    sdl.draw_backdrop();
    draw_title(sdl, game);
    sdl.panel([MARGIN, HEIGHT / 2.0 - 28.0, WIDTH - 2.0 * MARGIN, 52.0], PANEL, look::BRONZE);
    let text = format!("Unpacking the disc: {percent}%");
    sdl.write((WIDTH - text.len() as f32 * CHARACTER) / 2.0, HEIGHT / 2.0 - 22.0, &text, TEXT);
    let [x, y, width, height] = [MARGIN + 8.0, HEIGHT / 2.0 + 4.0, WIDTH - 2.0 * MARGIN - 16.0, 12.0];
    sdl.panel([x, y, width, height], look::SHADOW, look::GOLD);
    sdl.rect([x + 2.0, y + 2.0, (width - 4.0) * percent.min(100) as f32 / 100.0, height - 4.0], look::GOLD);
}

/// Draws how far unpacking is.
fn unpack_progress<'a>(sdl: &'a Sdl, game: &'a Game) -> impl FnMut(u64, u64) + 'a {
    let mut shown = u64::MAX;
    let mut event = Event([0; 128]);
    move |written, total| {
        let percent = written * 100 / total.max(1);
        if percent == shown {
            return;
        }
        shown = percent;
        // Reading the events keeps the system from calling the window frozen.
        while unsafe { (sdl.poll)(&mut event) } {}
        draw_progress(sdl, game, percent);
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// Where a dialog opens: the chosen folder, or the folder of the chosen image, if it's there,
/// else the program's folder. A folder that doesn't exist, such as the default `game`, makes
/// some dialogs fail to open.
fn dialog_start(chosen: &str) -> CString {
    let path = std::path::Path::new(chosen);
    let folder = if path.is_dir() { Some(path.to_path_buf()) } else if path.is_file() { path.parent().map(|p| p.to_path_buf()) } else { None };
    let start = match folder {
        Some(folder) => absolute(&folder.display().to_string()),
        None => program_folder().map(|p| p.display().to_string()).unwrap_or_default(),
    };
    let start = if start.ends_with(std::path::MAIN_SEPARATOR) { start } else { format!("{start}{}", std::path::MAIN_SEPARATOR) };
    CString::new(start).unwrap_or_default()
}

/// The end of a text, at most `longest` characters, with "..." for the rest.
fn shorten_to(text: &str, longest: usize) -> String {
    let count = text.chars().count();
    if count <= longest {
        return text.to_string();
    }
    let tail: String = text.chars().skip(count - (longest - 3)).collect();
    format!("...{tail}")
}

/// A path in two lines of the small font, broken after a separator. A path too long even for
/// that loses its start, which is the least telling part.
fn path_lines(path: &str) -> [String; 2] {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= SMALL_LONGEST {
        return [path.to_string(), String::new()];
    }
    let chars = if chars.len() > 2 * SMALL_LONGEST {
        let mut short: Vec<char> = "...".chars().collect();
        short.extend(&chars[chars.len() - (2 * SMALL_LONGEST - 3)..]);
        short
    } else {
        chars
    };
    let earliest = chars.len().saturating_sub(SMALL_LONGEST);
    let split = (earliest..=SMALL_LONGEST.min(chars.len())).rev().find(|&at| at > 0 && matches!(chars[at - 1], '/' | '\\')).unwrap_or(SMALL_LONGEST.min(chars.len()));
    [chars[..split].iter().collect(), chars[split..].iter().collect()]
}

/// Where a folder chosen in SDL's dialog arrives, from its callback.
static PICKED: Mutex<Option<String>> = Mutex::new(None);

unsafe extern "C" fn folder_picked(_: *mut c_void, list: *const *const c_char, _: c_int) {
    if list.is_null() || (*list).is_null() {
        return; // Cancelled, or the system has no folder dialog.
    }
    let folder = CStr::from_ptr(*list).to_string_lossy().into_owned();
    *PICKED.lock().unwrap() = Some(folder);
}

struct Sdl {
    window: Pointer,
    renderer: Pointer,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    clear: unsafe extern "C" fn(Pointer) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    /// Many filled rectangles at once, which is how text is drawn (`font`).
    fill_rects: unsafe extern "C" fn(Pointer, *const [f32; 4], c_int) -> bool,
    /// The leather and its frame (`look`), and the call that draws a texture: the renderer,
    /// the texture, and which part goes where (null: all of it, everywhere).
    backdrop: Pointer,
    draw_texture: unsafe extern "C" fn(Pointer, Pointer, *const f32, *const f32) -> bool,
    present: unsafe extern "C" fn(Pointer) -> bool,
    poll: unsafe extern "C" fn(*mut Event) -> bool,
    convert: unsafe extern "C" fn(Pointer, *mut Event) -> bool,
    /// The file dialog: callback, its data, the window, the file kinds and
    /// their count, where to start, and whether several files may be picked.
    pick_file: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_void, c_int, *const c_char, bool),
    pick_folder: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_char, bool),
    open_gamepad: unsafe extern "C" fn(u32) -> Pointer,
    delay: unsafe extern "C" fn(u32),
    destroy_renderer: unsafe extern "C" fn(Pointer),
    destroy_window: unsafe extern "C" fn(Pointer),
    /// For the `launcher:NAME` script step: the drawn screen as a surface,
    /// turned into RGB.
    read_pixels: unsafe extern "C" fn(Pointer, *const c_void) -> Pointer,
    convert_surface: unsafe extern "C" fn(Pointer, u32) -> Pointer,
    destroy_surface: unsafe extern "C" fn(Pointer),
}

impl Sdl {
    fn open(game: &Game) -> Option<Sdl> {
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
            if !init(INIT_VIDEO) {
                return None;
            }
            init(INIT_GAMEPAD);
            let create_window: unsafe extern "C" fn(*const c_char, c_int, c_int, u64) -> Pointer = symbol(library, "SDL_CreateWindow");
            let title = CString::new(format!("{} - Rust - {} - Launcher", game.title, game.version)).unwrap();
            let primary: unsafe extern "C" fn() -> u32 = symbol(library, "SDL_GetPrimaryDisplay");
            let usable_bounds: unsafe extern "C" fn(u32, *mut [c_int; 4]) -> bool = symbol(library, "SDL_GetDisplayUsableBounds");
            let mut bounds = [0; 4];
            let usable = usable_bounds(primary(), &mut bounds).then_some((bounds[2], bounds[3]));
            // The display's size, for *Auto*'s width and the display's own height
            // on the *3D resolution* row.
            let current_mode: unsafe extern "C" fn(u32) -> *const super::video::DisplayMode = symbol(library, "SDL_GetCurrentDisplayMode");
            aspect::set_display(current_mode(primary()).as_ref().map(|mode| mode.size()));
            let scale = window_scale(usable);
            let window = create_window(title.as_ptr(), WIDTH as c_int * scale, HEIGHT as c_int * scale, WINDOW_RESIZABLE);
            if window.is_null() {
                return None;
            }
            if game.icon.len() == (ICON_SIZE * ICON_SIZE * 4) as usize {
                let create_surface: unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> Pointer = symbol(library, "SDL_CreateSurfaceFrom");
                let set_icon: unsafe extern "C" fn(Pointer, Pointer) -> bool = symbol(library, "SDL_SetWindowIcon");
                let surface = create_surface(ICON_SIZE, ICON_SIZE, PIXELFORMAT_RGBA32, game.icon.as_ptr(), ICON_SIZE * 4);
                if !surface.is_null() {
                    set_icon(window, surface);
                }
            }
            let create_renderer: unsafe extern "C" fn(Pointer, *const c_char) -> Pointer = symbol(library, "SDL_CreateRenderer");
            let renderer = create_renderer(window, std::ptr::null());
            if renderer.is_null() {
                return None;
            }
            let set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool = symbol(library, "SDL_SetRenderLogicalPresentation");
            set_logical(renderer, WIDTH as c_int, HEIGHT as c_int, LOGICAL_LETTERBOX);
            // Panels let a little of the leather through.
            const BLENDMODE_BLEND: u32 = 1;
            let set_blend: unsafe extern "C" fn(Pointer, u32) -> bool = symbol(library, "SDL_SetRenderDrawBlendMode");
            set_blend(renderer, BLENDMODE_BLEND);
            Some(Sdl {
                window,
                renderer,
                backdrop: look::backdrop_texture(library, renderer),
                draw_texture: symbol(library, "SDL_RenderTexture"),
                set_color: symbol(library, "SDL_SetRenderDrawColor"),
                clear: symbol(library, "SDL_RenderClear"),
                fill_rect: symbol(library, "SDL_RenderFillRect"),
                fill_rects: symbol(library, "SDL_RenderFillRects"),
                present: symbol(library, "SDL_RenderPresent"),
                poll: symbol(library, "SDL_PollEvent"),
                convert: symbol(library, "SDL_ConvertEventToRenderCoordinates"),
                pick_file: symbol(library, "SDL_ShowOpenFileDialog"),
                pick_folder: symbol(library, "SDL_ShowOpenFolderDialog"),
                open_gamepad: symbol(library, "SDL_OpenGamepad"),
                delay: symbol(library, "SDL_Delay"),
                destroy_renderer: symbol(library, "SDL_DestroyRenderer"),
                destroy_window: symbol(library, "SDL_DestroyWindow"),
                read_pixels: symbol(library, "SDL_RenderReadPixels"),
                convert_surface: symbol(library, "SDL_ConvertSurface"),
                destroy_surface: symbol(library, "SDL_DestroySurface"),
            })
        }
    }

    fn color(&self, (red, green, blue): (u8, u8, u8)) {
        unsafe { (self.set_color)(self.renderer, red, green, blue, 255) };
    }

    fn rect(&self, area: [f32; 4], colour: (u8, u8, u8)) {
        self.color(colour);
        unsafe { (self.fill_rect)(self.renderer, area.as_ptr()) };
    }

    /// Writes at the top left (`x`, `y`) of the first character, in a font: 16 rows for the
    /// normal size, 12 for the small one. Characters the font hasn't got come out as `?`.
    /// Every text has a dark shadow.
    fn write_in(&self, font: &font::Font, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        for (offset, colour) in [(1.0, look::SHADOW), (0.0, colour)] {
            let rectangles = font.rectangles(x + offset, y + offset, text);
            if rectangles.is_empty() {
                return;
            }
            self.color(colour);
            unsafe { (self.fill_rects)(self.renderer, rectangles.as_ptr(), rectangles.len() as c_int) };
        }
    }

    fn write(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::NORMAL, x, y, text, colour);
    }

    /// Writes in the small font: 6 pixels wide, 12 rows.
    fn write_small(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::SMALL, x, y, text, colour);
    }

    /// The folder's state, in the small font (user, 2026-12-11: the usual size was too big),
    /// after its tick or exclamation mark.
    fn write_state(&self, x: f32, y: f32, text: &str, good: bool) {
        self.sign(x, y + 2.0, good);
        self.write_small(x + STATE_INDENT, y, &state_text(text), if good { GOOD } else { BAD });
    }

    /// A row's text, which is smaller than the title's and the buttons'.
    fn write_row(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::ROW, x, y, text, colour);
    }

    /// A row's value, against its right edge.
    fn write_right(&self, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_row(WIDTH - MARGIN - 4.0 - font::ROW.text_width(text), y, text, colour);
    }

    fn close(self) {
        unsafe {
            (self.destroy_renderer)(self.renderer);
            (self.destroy_window)(self.window);
        }
    }
}

/// Room for the sign before the folder's state, and how long the text after it can be.
const STATE_INDENT: f32 = 12.0;
const STATE_LONGEST: usize = SMALL_LONGEST - 2;
/// The folder's state as it fits its line: a long one goes without "Found: ", which the tick
/// says too, and of one still too long the end is shown.
fn state_text(text: &str) -> String {
    let fits = text.chars().count() <= STATE_LONGEST;
    shorten_to(if fits { text } else { text.strip_prefix("Found: ").unwrap_or(text) }, STATE_LONGEST)
}

/// The plate the title sits on: as wide as the rows below it, and clear of the frame's line
/// (user, 2026-12-12: "a plate for the name and version of the game", its width aligned with
/// the rows).
const PLATE: [f32; 4] = [MARGIN, 7.0, WIDTH - 2.0 * MARGIN, 20.0];
/// The title's top: its letters, 16 rows, centred on the plate.
const TITLE_TOP: f32 = PLATE[1] + 2.0;
/// The panel under the two hint lines, and the first line's top.
const HINTS: [f32; 4] = [MARGIN, 211.0, WIDTH - 2.0 * MARGIN, 24.0];
const HINTS_TOP: f32 = HINTS[1];

/// The folder's state, in a line short enough for the screen.
fn folder_status(game: &Game, folder: &str) -> (String, bool) {
    if patch_wanted(folder) {
        return (PATCH_NEEDED.to_string(), false);
    }
    let path = std::path::Path::new(folder);
    if super::cds::is_disc(path) {
        let kind = if path.is_dir() { "disc copy" } else { "disc image" };
        return match loader::check_image(game, path) {
            Ok(()) => match loader::version_in(game, folder) {
                Some(name) => (format!("Found: {name}, {kind}"), true),
                None => ("Disc image found, unpacked at start".to_string(), true),
            },
            Err(problem) => {
                note(&format!("the disc image can't be used: {problem}"));
                (message::IMAGE_PROBLEM.to_string(), false)
            }
        };
    }
    match loader::check_files(game, folder) {
        Ok(()) => {
            let path = std::path::Path::new(folder);
            let disc = if disc::is_writable(path) { "" } else { ", on disc" };
            match loader::version_in(game, folder) {
                Some(name) => (format!("Found: {name}{disc}"), true),
                None if disc.is_empty() => ("Game files found".to_string(), true),
                None => ("Game found on disc, copied at start".to_string(), true),
            }
        }
        Err(text) => {
            let problem = text.lines().find(|line| line.starts_with("Missing") || line.starts_with("From a different")).unwrap_or("Game files not found");
            // A long list doesn't fit, and names a wrong folder better than any file does.
            let files = problem.split_once(": ").map_or(0, |(_, list)| list.split(", ").count());
            let short = match problem {
                _ if files <= 2 && problem.len() <= LONGEST_TEXT => problem,
                _ if problem.starts_with("Missing") => "Game files are missing",
                _ => "Game files are from a different version",
            };
            (short.to_string(), false)
        }
    }
}

/// What the message page (`message.rs`) takes from this launcher's look: the colours of a
/// problem's title, of its text and of the hint under it,
fn message_colours() -> ((u8, u8, u8), (u8, u8, u8), (u8, u8, u8)) {
    (BAD, TEXT, DIM)
}

/// the screen behind it,
fn message_backdrop(sdl: &Sdl, game: &Game) {
    sdl.draw_backdrop();
    draw_title(sdl, game);
    // Under the page's hint, which `message.rs` writes.
    sdl.panel([MARGIN, 223.0, WIDTH - 2.0 * MARGIN, 13.0], PANEL, look::SHADOW);
}

/// What follows the title in the header: ` - RUST - version`, but ` - RUST` alone in the pictures
/// of the README (`snapshot`), so that a release doesn't make them stale (user, 2026-12-20).
fn header_rest(version: &str, picture: bool) -> String {
    if picture { " - RUST".to_string() } else { format!(" - RUST - {version}") }
}

/// The line reads `TITLE - RUST - version` in every port.
fn draw_title(sdl: &Sdl, game: &Game) {
    let title = game.title.to_uppercase();
    let rest = header_rest(game.version, TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed));
    let left = (WIDTH - (title.chars().count() + rest.chars().count()) as f32 * CHARACTER) / 2.0;
    sdl.panel(PLATE, PANEL, look::GOLD);
    // Green, as the headings of the game's menus.
    sdl.write(left, TITLE_TOP, &title, GOOD);
    sdl.write(left + title.chars().count() as f32 * CHARACTER, TITLE_TOP, &rest, DIM);
}

/// and its panel and buttons.
fn message_panel(sdl: &Sdl, area: [f32; 4], chosen: bool) {
    sdl.button(area, chosen);
}

/// The page's title when adding patch 1.30 failed, which is also the folder row's line for it.
const PATCH_FAILED: &str = "Adding patch 1.30 failed";
/// The folder row's line for the CD version without its patch, and the page about it.
const PATCH_NEEDED: &str = "Version 1.06: needs patch 1.30";
const PATCH_NEEDED_TEXT: &str = "This is version 1.06 of the game, as it is on the CDs. The port runs version 1.30.\n\nChoose \"Add patch 1.30\" and pick the patch as you downloaded it: ll2_130e.zip for the English game, ll2_130f.zip for the French one, ll2_130g.zip for the German one, or the program in it (LL2-130E.EXE, LL2-130F.EXE, LL2-130G.EXE). A .7z works too. You can also drop the file on this window.\n\nThe program of 1.06 is kept as LOLG.DAT.106.";
/// What that page adds for the CDs' images.
const PATCH_UNPACKS_TEXT: &str = "\n\nThe four CDs are first unpacked into one folder (about 2 GB). The images themselves aren't changed.";

/// Remembers a file or folder dropped onto the window.
fn take_drop(event: &Event) {
    let pointer = usize::from_le_bytes(event.0[40..48].try_into().unwrap()) as *const c_char;
    if !pointer.is_null() {
        let dropped = unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
        *PICKED.lock().unwrap() = Some(dropped);
    }
}

/// Everything there is to say about game files that can't be used, which the folder row's
/// one line only sums up. Read when it's shown, since it reads a disc image again.
fn problem_text(game: &Game, folder: &str) -> Option<String> {
    let files = loader::check_files(game, folder).err()?;
    let path = std::path::Path::new(folder);
    if patch_wanted(folder) {
        let unpacked = if super::cds::is_disc(path) { PATCH_UNPACKS_TEXT } else { "" };
        return Some(format!("{PATCH_NEEDED_TEXT}{unpacked}"));
    }
    if super::cds::is_disc(path) {
        return loader::check_image(game, path).err().map(|problem| format!("{folder}\n\n{problem}"));
    }
    Some(files)
}

/// Counts names in the game folder that another name in the same folder matches when case is
/// ignored. Windows can't hold both, so copying a patch over the game there replaces the old file,
/// but on Linux both stay, such as a translation's speech beside the original's, and the game
/// gets either one.
fn case_duplicates(folder: &str) -> usize {
    let mut count = 0;
    let mut folders = vec![std::path::PathBuf::from(folder)];
    while let Some(path) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&path) else { continue };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                folders.push(entry.path());
            }
            names.push(entry.file_name().to_string_lossy().to_lowercase());
        }
        names.sort();
        let all = names.len();
        names.dedup();
        if names.len() < all {
            eprintln!("launcher: {} has names that differ only in case", path.display());
        }
        count += all - names.len();
    }
    count
}

/// A warning about the folder or disc image, in two short lines: a release nobody tried (as
/// Z's), or else files of a patch beside the ones it was meant to replace.
fn folder_warning(game: &Game, folder: &str) -> Option<[String; 2]> {
    if loader::untested_in(game, folder) {
        return Some(["Untested release: it may not work".to_string(), "Please report how it goes on GitHub".to_string()]);
    }
    match case_duplicates(folder) {
        0 => None,
        1 => Some(["Warning: 1 file is there twice".to_string(), "Patch not copied over the old one?".to_string()]),
        count => Some([format!("Warning: {count} files are there twice"), "Patch not copied over the old ones?".to_string()]),
    }
}

pub(crate) fn absolute(folder: &str) -> String {
    let full = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    // Windows gives the long-path form, which nobody types.
    full.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(full)
}

/// Where settings and files go is the host crate's (`recomp_host::settings`); these two only
/// log what it says. Called once at the start, before anything is written.
pub(crate) fn choose_folders(game: &Game, arguments: &[String]) {
    if let Err(problem) = recomp_host::settings::choose_folders(game.title, arguments) {
        note(&problem);
    }
}

/// Switches between the XDG folders and the program's (see `recomp_host::settings::set_xdg`).
fn set_xdg(game: &Game, on: bool) {
    if let Err(problem) = recomp_host::settings::set_xdg(game.title, on) {
        note(&problem);
    }
}

/// The saved settings beside the program (or in the XDG settings folder): the program's own
/// file, else the `settings.ini` of earlier builds when it's the launcher's and this game's.
fn read_beside_program(game: &Game) -> Option<String> {
    let path = settings_beside_program()?;
    std::fs::read_to_string(&path).ok().or_else(|| {
        let old = std::fs::read_to_string(path.with_file_name(OLD_SETTINGS_FILE)).ok()?;
        // Every port's launcher wrote that name with that first line. The XDG folder is
        // this game's own; beside the program, the game folder it names tells whose it is.
        let ours = |folder: &str| xdg_on() || folder_status(game, folder).1;
        (old.starts_with(SETTINGS_HEADER) && names_folder(&old, ours)).then_some(old)
    })
}

/// Whether saved settings name a game folder that `ours` takes.
fn names_folder(settings: &str, ours: impl Fn(&str) -> bool) -> bool {
    let folder = settings.lines().filter_map(|line| line.split_once('=')).find(|(key, _)| key.trim() == "folder");
    folder.is_some_and(|(_, value)| !value.trim().is_empty() && ours(value.trim()))
}

/// SDL's settings folder for the game, used when the program's folder can't be written, and
/// where earlier builds kept their settings.
fn settings_path(game: &Game) -> Option<std::path::PathBuf> {
    settings_path_for(game.title)
}

fn settings_path_for(title: &str) -> Option<std::path::PathBuf> {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return None;
        }
        let pref_path: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char = symbol(library, "SDL_GetPrefPath");
        // The title was "Extreme Assault Rust" until 2026-11-20; the folder keeps that name so
        // settings saved there are still found.
        let _ = title;
        let (owner, title) = (CString::new(SETTINGS_OWNER).unwrap(), CString::new("Extreme Assault Rust").unwrap());
        let folder = pref_path(owner.as_ptr(), title.as_ptr());
        if folder.is_null() {
            return None;
        }
        Some(std::path::PathBuf::from(CStr::from_ptr(folder).to_string_lossy().into_owned()).join(USER_SETTINGS_FILE))
    }
}

/// The folder `settings_path` is in, for `<program>.log` when the program's folder is read-only.
pub(crate) fn settings_folder(game: &Game) -> Option<std::path::PathBuf> {
    Some(settings_path(game)?.parent()?.to_path_buf())
}

/// Keeps a choice made in the game for the next start: in the settings file
/// the launcher reads, beside the program or in SDL's settings folder,
/// wherever the last start's settings are.
pub(crate) fn save_setting(title: &str, key: &str, value: &str) {
    let beside = settings_beside_program().filter(|path| path.exists());
    let Some(path) = beside.or_else(|| settings_path_for(title)) else { return };
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| SETTINGS_HEADER.to_string());
    let _ = std::fs::write(&path, with_setting(&text, key, value));
}

/// Fills in what the last run chose, where the command line didn't say.
fn load(game: &Game, settings: &mut Settings, arguments_gave_folder: bool) {
    let arguments_gave_renderer = std::env::args().any(|argument| argument.starts_with("--renderer="));
    let arguments_gave_language = std::env::args().any(|argument| argument.starts_with("--language="));
    let arguments_gave_vsync = std::env::args().any(|argument| argument.starts_with("--vsync="));
    let arguments_gave_scaling = std::env::args().any(|argument| argument.starts_with("--scaling="));
    let arguments_gave_aspect = std::env::args().any(|argument| argument.starts_with("--aspect="));
    let arguments_gave_frame_rate = std::env::args().any(|argument| argument.starts_with("--frame-rate="));
    let arguments_gave_midi_music = std::env::args().any(|argument| argument.starts_with("--midi-music="));
    let arguments_gave_crouch = std::env::args().any(|argument| argument.starts_with("--crouch-toggle="));
    let arguments_gave_controls = std::env::args().any(|argument| argument.starts_with("--controls="));
    let arguments_gave_tilt = std::env::args().any(|argument| argument.starts_with("--mouse-look-up-down="));
    let arguments_gave_msaa = std::env::args().any(|argument| argument.starts_with("--msaa="));
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "folder" if !arguments_gave_folder && !value.trim().is_empty() => settings.folder = value.trim().to_string(),
            // `scale=N`, 480·N high, is how 0.62-beta and earlier saved it.
            "scale" => settings.height = value.trim().parse::<usize>().map_or(settings.height, |scale| (480 * scale).clamp(aspect::LOWEST, aspect::HIGHEST)),
            // 0, `aspect::DISPLAY_HEIGHT`, is the display's own.
            "height" => {
                settings.height = value.trim().parse::<usize>().map_or(settings.height, |height| {
                    if height == aspect::DISPLAY_HEIGHT { height } else { height.clamp(aspect::LOWEST, aspect::HIGHEST) }
                })
            }
            "aspect" if !arguments_gave_aspect => settings.aspect = aspect::index_of(value).unwrap_or(settings.aspect),
            "fullscreen" => settings.fullscreen = value.trim() == "1",
            "scaling" if !arguments_gave_scaling => settings.one_to_one = value.trim() == "1:1",
            "vsync" if !arguments_gave_vsync => settings.vsync = value.trim() != "0",
            "msaa" if !arguments_gave_msaa => settings.msaa = recomp_msaa::step(value.trim().parse().unwrap_or(settings.msaa)),
            "frame_rate" if !arguments_gave_frame_rate => settings.frame_rate = value.trim().parse().map_or(settings.frame_rate, frame_rate::nearest),
            "midi_music" if !arguments_gave_midi_music => settings.midi_music = fm_music::Player::named(value).unwrap_or(settings.midi_music),
            "crouch_toggle" if !arguments_gave_crouch => settings.crouch_toggles = value.trim() == "1",
            "controls" if !arguments_gave_controls => settings.modern_controls = value.trim() == "modern",
            "mouse_look_up_down" if !arguments_gave_tilt => settings.mouse_tilts = value.trim() != "0",
            "skip_launcher" => settings.skip_launcher = value.trim() == "1",
            name if hotkeys::read_setting(name, value) => {}
            // The player's own keys for *Modern*, from the menu in the game.
            name if super::modern::LAYOUT.read_setting(name, value) => {}
            "renderer" if !arguments_gave_renderer => settings.renderer = loader::find_choice(game.renderers, value.trim()).unwrap_or(settings.renderer),
            "language" if !arguments_gave_language => settings.language = loader::find_choice(game.languages, value.trim()).unwrap_or(settings.language),
            name => {
                if let Some(index) = game.switches.iter().position(|(switch, _, _)| *switch == name) {
                    settings.switches[index] = value.trim() == "1";
                }
                let file = name.strip_prefix("mod.").unwrap_or_default();
                let named_on_command_line = std::env::args().any(|argument| {
                    argument.strip_prefix("--mod-off=").or_else(|| argument.strip_prefix("--mod-on=")).is_some_and(|named| named.eq_ignore_ascii_case(file))
                });
                if let Some(index) = game.mods.iter().position(|(mod_file, ..)| *mod_file == file) {
                    if !named_on_command_line {
                        settings.mods[index] = value.trim() == "1";
                    }
                }
            }
        }
    }
}

fn save(game: &Game, settings: &Settings) {
    let aspect = aspect::NAMES.get(settings.aspect).copied().unwrap_or(aspect::NAMES[0]);
    let mut text = format!(
        "{SETTINGS_HEADER}folder={}\nheight={}\naspect={aspect}\nfullscreen={}\nvsync={}\nmsaa={}\nframe_rate={}\nmidi_music={}\n",
        absolute(&settings.folder),
        settings.height,
        settings.fullscreen as u8,
        settings.vsync as u8,
        settings.msaa,
        settings.frame_rate,
        settings.midi_music.name()
    );
    if let Some((_, label)) = game.renderers.get(settings.renderer) {
        text.push_str(&format!("renderer={label}\n"));
    }
    if let Some((_, label)) = game.languages.get(settings.language) {
        text.push_str(&format!("language={label}\n"));
    }
    for ((name, _, _), on) in game.switches.iter().zip(&settings.switches) {
        text.push_str(&format!("{name}={}\n", *on as u8));
    }
    for ((file, ..), on) in game.mods.iter().zip(&settings.mods) {
        text.push_str(&format!("mod.{file}={}\n", *on as u8));
    }
    text.push_str(&format!("scaling={}\n", if settings.one_to_one { "1:1" } else { "fit" }));
    text.push_str(&format!("crouch_toggle={}\n", settings.crouch_toggles as u8));
    text.push_str(&format!("controls={}\n", if settings.modern_controls { "modern" } else { "classic" }));
    text.push_str(&format!("mouse_look_up_down={}\n", settings.mouse_tilts as u8));
    text.push_str(&format!("skip_launcher={}\n", settings.skip_launcher as u8));
    text.push_str(&acceleration::setting_line());
    text.push_str(&hotkeys::setting_lines());
    text.push_str(&super::modern::LAYOUT.setting_lines());
    // The "Files kept" row moves the settings, and later logs and unpacked discs; this run's
    // log stays where it was opened.
    if settings.xdg != xdg_on() {
        note(&format!("files kept {}", if settings.xdg { "in the XDG folders" } else { "beside the program" }));
        set_xdg(game, settings.xdg);
    }
    // A folder such as Program Files can refuse the write.
    let written = settings_beside_program().is_some_and(|path| std::fs::write(path, &text).is_ok());
    if !written {
        if let Some(path) = settings_path(game) {
            let _ = std::fs::write(path, text);
        }
    }
}

/// The folder's information on the main tab, which is no row: it can't be chosen.
const INFO_TOP: f32 = BAR_TOP + 19.0;
const INFO_HEIGHT: f32 = 51.0;
const ROW_HEIGHT: f32 = 18.0;
const ROW_GAP: f32 = 2.0;
/// Where a tab's rows start under the bar, and on the main tab under the folder's information.
const ROWS_TOP: f32 = BAR_TOP + 19.0;
const MAIN_ROWS_TOP: f32 = INFO_TOP + INFO_HEIGHT + 4.0;
/// Start and Quit sit in a footer of their own on every tab.
const FOOTER_TOP: f32 = 191.0;
const FOOTER_HEIGHT: f32 = 16.0;
const START_WIDTH: f32 = 188.0;
const FOOTER_GAP: f32 = 8.0;
/// Where the rows must end, above the footer.
const ROWS_BOTTOM: f32 = FOOTER_TOP - 4.0;

/// The tabs this game has, in the bar's order. A tab with no rows isn't shown: the main one
/// always has some, and so do the others now; a tab only for a game's switches, mods or files
/// would be left out without them.
fn tabs(game: &Game) -> Vec<Tab> {
    let mut shown = vec![Tab::Main];
    shown.extend([Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced].into_iter().filter(|tab| rows(game, *tab, "").len() > FOOTER_ROWS));
    shown
}

/// Start and Quit, the last rows of every tab.
const FOOTER_ROWS: usize = 2;

/// The rows of a tab, ending with Start and Quit. The defaults of the Advanced tab suit nearly
/// everyone: the switches and mods marked `advanced:` or `launcher-advanced`, and where files
/// are kept. Switches and mods marked `graphics:` or `sound:` are on those tabs.
fn rows(game: &Game, tab: Tab, folder: &str) -> Vec<Row> {
    let mods = |on: Tab| (0..game.mods.len()).filter(move |index| mod_label(game, *index).1 == on).map(Row::Mod);
    let switches = |on: Tab| (0..game.switches.len()).filter(move |index| switch_label(game, *index).1 == on).map(Row::Switch);
    let mut rows = Vec::new();
    match tab {
        Tab::Main => {
            rows.extend([Row::Folder, Row::File]);
            if patch_wanted(folder) {
                rows.push(Row::Patch);
            }
            if game.languages.len() > 1 {
                rows.push(Row::Language);
            }
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Graphics => {
            rows.extend([Row::Aspect, Row::Scale, Row::Msaa, Row::Display, Row::Scaling]);
            if game.renderers.len() > 1 {
                rows.push(Row::Renderer);
            }
            rows.extend([Row::FrameRate, Row::Vsync]);
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Sound => {
            rows.push(Row::MidiMusic);
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Hotkeys => {
            rows.extend((0..hotkeys::HOTKEYS.len()).map(Row::Hotkey));
            rows.push(Row::HotkeysReset);
        }
        Tab::Advanced => {
            rows.extend(switches(tab));
            rows.extend(mods(tab));
            rows.extend([Row::Controls, Row::MouseTilt, Row::CrouchToggle, Row::SkipLauncher]);
            if XDG_OFFERED {
                rows.push(Row::Files);
            }
        }
    }
    rows.extend([Row::Start, Row::Quit]);
    rows
}

/// Whether the chosen folder or the chosen CDs hold version 1.06, which lacks patch 1.30.
fn patch_wanted(folder: &str) -> bool {
    // Rows are drawn every frame, and this reads the program: kept for the folder.
    let mut known = PATCH_WANTED.lock().unwrap();
    if let Some((for_folder, wanted)) = known.as_ref() {
        if for_folder == folder {
            return *wanted;
        }
    }
    let wanted = super::rtpatch::wanted(folder) || loader::cds_want_patch(std::path::Path::new(folder));
    *known = Some((folder.to_string(), wanted));
    wanted
}

/// The patch row's texts, which share its one line (a test checks they fit).
const PATCH_LABEL: &str = "Add patch 1.30";
const PATCH_ACTION: &str = "Choose file...";
/// The two lines under the footer for that row.
const PATCH_HINT: [&str; 2] = ["Pick or drop the zip or the .exe", "ll2_130e English, 130f French, 130g German"];

/// `patch_wanted`'s last answer, and the folder it was for.
static PATCH_WANTED: Mutex<Option<(String, bool)>> = Mutex::new(None);

/// Adds patch 1.30 from `patch` (`PATCH.RTP`'s bytes) to the chosen game, unpacking a disc
/// image first, and returns what to show. An image stays the chosen game.
fn add_patch(sdl: &Sdl, game: &Game, chosen: &str, patch: &[u8]) -> (String, bool) {
    let folder = if super::cds::is_disc(std::path::Path::new(chosen)) {
        match unpack_image(sdl, game, chosen) {
            Ok(unpacked) => unpacked,
            Err(problem) => return (problem, false),
        }
    } else {
        chosen.to_string()
    };
    let added = super::rtpatch::apply_to(&folder, patch, &|program| loader::runs(game, program));
    *PATCH_WANTED.lock().unwrap() = None;
    match added {
        Ok(_) => {
            let status = folder_status(game, &folder);
            if status.1 { ("Patch 1.30 added".to_string(), true) } else { status }
        }
        Err(problem) => (problem, false),
    }
}

/// A switch's label and its tab: a label that starts `advanced:` or `graphics:` in
/// `recompSwitches` sits on that tab, such as Extreme Assault's `forbid16bitcolor`, which
/// draws less and which modern machines don't need.
fn switch_label(game: &Game, index: usize) -> (&'static str, Tab) {
    Tab::split_label(game.switches[index].2)
}

/// A mod's label and its tab: a `//! launcher-advanced:` mod is on the Advanced tab, and a
/// label may start `graphics:` or `sound:` as a switch's does.
fn mod_label(game: &Game, index: usize) -> (&'static str, Tab) {
    let (label, tab) = Tab::split_label(game.mods[index].1);
    (label, if tab == Tab::Main && game.mods[index].3 { Tab::Advanced } else { tab })
}

/// A row's rectangle. A tab's rows get shorter when there are too many to fit at the usual
/// height, down to a little more than the font; Start and Quit have the footer.
fn row_area(rows: &[Row], index: usize, tab: Tab) -> [f32; 4] {
    match rows[index] {
        Row::Start => return [MARGIN, FOOTER_TOP, START_WIDTH, FOOTER_HEIGHT],
        Row::Quit => {
            let left = MARGIN + START_WIDTH + FOOTER_GAP;
            return [left, FOOTER_TOP, WIDTH - MARGIN - left, FOOTER_HEIGHT];
        }
        _ => {}
    }
    let top = if tab == Tab::Main { MAIN_ROWS_TOP } else { ROWS_TOP };
    let count = rows.len().saturating_sub(FOOTER_ROWS).max(1);
    let pitch = ((ROWS_BOTTOM - top) / count as f32).min(ROW_HEIGHT + ROW_GAP);
    let gap = (pitch * ROW_GAP / (ROW_HEIGHT + ROW_GAP)).max(1.0);
    [MARGIN, top + index as f32 * pitch, WIDTH - 2.0 * MARGIN, pitch - gap]
}

/// A row's label.
fn label_of(game: &Game, row: Row) -> &'static str {
    match row {
        Row::Folder => "Choose folder...",
        Row::File => "Choose a disc image or game file",
        Row::Patch => PATCH_LABEL,
        Row::Aspect => "Aspect ratio",
        Row::Scale => "3D resolution",
        Row::Msaa => "Anti-aliasing",
        Row::FrameRate => "Frame rate",
        Row::MidiMusic => "MIDI music",
        Row::Display => "Display",
        Row::Scaling => "Scaling",
        Row::Renderer => "Renderer",
        Row::Vsync => "VSync",
        Row::Language => "Text language",
        Row::Switch(switch) => switch_label(game, switch).0,
        Row::Mod(index) => mod_label(game, index).0,
        Row::Files => "Files kept",
        Row::CrouchToggle => "Crouch toggle",
        Row::Controls => "Mouse and keyboard",
        Row::MouseTilt => "Mouse look up and down",
        Row::SkipLauncher => "Skip launcher next time",
        Row::Hotkey(index) => hotkeys::HOTKEYS[index].label,
        Row::HotkeysReset => "Reset to defaults",
        Row::Start => "Start game",
        Row::Quit => "Quit",
    }
}

/// The tab bar: the tabs, the open one lit, and the marks that say LB and RB change tabs.
fn draw_tab_bar(sdl: &Sdl, tabs: &[Tab], open: Tab) {
    // No line under the bar (user, 2026-12-11): the open tab is the lit one.
    for (area, tab) in tabs::areas(tabs, BAR_TOP).into_iter().zip(tabs) {
        let [x, y, width, _] = area;
        let is_open = *tab == open;
        sdl.panel(area, if is_open { SELECTED } else { PANEL }, if is_open { look::GOLD } else { look::BRONZE });
        let label = tab.label();
        sdl.write_small(x + (width - font::SMALL.text_width(label)) / 2.0, y + 1.0, label, if is_open { VALUE } else { DIM });
    }
    for (area, label) in tabs::badges(BAR_TOP).into_iter().zip(["LB", "RB"]) {
        sdl.panel(area, PANEL, DIM);
        sdl.write_small(area[0] + (area[2] - font::SMALL.text_width(label)) / 2.0, area[1] + 1.0, label, DIM);
    }
}

/// The game's folder and what was found in it, at the top of the main tab: information, not a row.
fn draw_info(sdl: &Sdl, settings: &Settings, status: &(String, bool)) {
    // A rim darker than the rows': this can't be chosen.
    sdl.panel([MARGIN, INFO_TOP, WIDTH - 2.0 * MARGIN, INFO_HEIGHT], PANEL, look::SHADOW);
    let left = MARGIN + 4.0;
    sdl.write_small(left, INFO_TOP + 1.0, "Game files", DIM);
    let [first, second] = path_lines(&absolute(&settings.folder));
    sdl.write_small(left, INFO_TOP + 13.0, &first, VALUE);
    sdl.write_small(left, INFO_TOP + 25.0, &second, VALUE);
    sdl.write_state(left, INFO_TOP + 37.0, &status.0, status.1);
}

/// The hint under the footer on tabs without a line of their own.
const TAB_HINT: [&str; 2] = ["LB/RB or Q/E: change tab", "Arrows/d-pad, Enter/A, Esc: back"];

fn draw(sdl: &Sdl, game: &Game, settings: &Settings, status: &(String, bool), warning: &Option<[String; 2]>, selected: usize, tab: Tab, tabs: &[Tab], waiting: bool) {
    sdl.draw_backdrop();
    draw_title(sdl, game);
    draw_tab_bar(sdl, tabs, tab);
    let all = rows(game, tab, &settings.folder);
    if tab == Tab::Main {
        draw_info(sdl, settings, status);
    }
    for (index, row) in all.iter().enumerate() {
        let area = row_area(&all, index, tab);
        let [x, top, width, height] = area;
        sdl.button(area, index == selected);
        // Start and Quit are the buttons of the footer, in the usual size; the rows' text is
        // smaller.
        let text_font = if matches!(row, Row::Start | Row::Quit) { &font::NORMAL } else { &font::ROW };
        let line = top + (height - text_font.height) / 2.0;
        let left = MARGIN + 4.0;
        let label = label_of(game, *row);
        let centred = x + (width - text_font.text_width(label)) / 2.0;
        // What is greyed out has nothing to choose: its label and value are dim.
        let greyed = match row {
            Row::SkipLauncher => !status.1,
            Row::Aspect | Row::Scale => fixed_resolution(game, settings),
            Row::Msaa => !card_draws(game, settings),
            _ => false,
        };
        let right = right_text(game, settings, status, *row, waiting && index == selected);
        match row {
            Row::HotkeysReset => sdl.write_row(centred, line, label, TEXT),
            Row::Quit => sdl.write(centred, line, label, TEXT),
            Row::Start => sdl.write(centred, line, label, if status.1 { GOOD } else { DIM }),
            _ => {
                sdl.write_row(left, line, label, if greyed { DIM } else { TEXT });
                if let Some(right) = right {
                    // The patch row's action is dim: it isn't a value.
                    let dim = greyed || *row == Row::Patch;
                    sdl.write_right(line, &right, if dim { DIM } else { VALUE });
                }
            }
        }
    }
    sdl.panel(HINTS, PANEL, look::SHADOW);
    for (index, (text, colour)) in footer_lines(game, settings, status, warning, tab, all.get(selected).copied(), waiting).iter().enumerate() {
        sdl.write_small((WIDTH - font::SMALL.text_width(text)) / 2.0, HINTS_TOP + index as f32 * 12.0, text, *colour);
    }
    if !TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed) {
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// What a row shows at its right, between its arrows or as its action: what `draw` writes there,
/// and what `fingerprint` lists. `waiting_here` is a hotkey row that awaits its new key.
fn right_text(game: &Game, settings: &Settings, status: &(String, bool), row: Row, waiting_here: bool) -> Option<String> {
    match row {
        Row::Patch => Some(PATCH_ACTION.to_string()),
        // Offered only once the game folder checks out.
        Row::SkipLauncher if !status.1 => Some("Off".to_string()),
        Row::Hotkey(_) if waiting_here => Some(HOTKEY_WAITING.to_string()),
        Row::Hotkey(hotkey) => Some(hotkeys::display_name(hotkeys::all()[hotkey])),
        // Greyed out, with no arrows: there's nothing to choose.
        Row::Aspect if fixed_resolution(game, settings) => Some(aspect::shape_name(0).to_string()),
        Row::Scale if fixed_resolution(game, settings) => Some(ORIGINAL_SIZE.to_string()),
        Row::Msaa if !card_draws(game, settings) => Some("Off".to_string()),
        _ => value_text(game, row, settings),
    }
}

/// The original's size, as the *3D resolution* row names it (user, 2026-12-23: "mark the
/// original resolution with (original)").
const ORIGINAL_SIZE: &str = "640 x 480 (original)";

/// Whether the original's own size is chosen, which only 4:3 has.
fn original_size(shape: usize, height: usize) -> bool {
    height != aspect::DISPLAY_HEIGHT && aspect::size_for(shape, aspect::display(), height) == (640, 480)
}

/// What a size means, under the footer while the *3D resolution* row is chosen.
fn size_hint(shape: usize, height: usize) -> [&'static str; 2] {
    if height == aspect::DISPLAY_HEIGHT {
        ["The largest that fits your display", TAB_HINT[1]]
    } else if original_size(shape, height) {
        ["The picture of the original", TAB_HINT[1]]
    } else {
        ["Larger is sharper, smaller is faster", TAB_HINT[1]]
    }
}

/// What a shape means for the picture, under the footer while the *Aspect ratio* row is chosen.
fn aspect_hint(shape: usize) -> [&'static str; 2] {
    match aspect::NAMES.get(shape).copied() {
        Some("Auto") => ["The shape of your display", TAB_HINT[1]],
        Some("16:9") => ["A third more world at the sides", TAB_HINT[1]],
        Some("16:10") => ["A fifth more world at the sides", TAB_HINT[1]],
        Some("21:9") => ["The game's widest view, about 2:1", "Bars at the sides of the display"],
        _ => ["The picture of the original", TAB_HINT[1]],
    }
}

/// What *Scaling* means, under the footer while that row is chosen. A picture of the display's
/// own size (`height`) fills it either way.
fn scaling_hint(one_to_one: bool, height: usize) -> [&'static str; 2] {
    match (one_to_one, height) {
        (false, _) => ["As large as the window or display", TAB_HINT[1]],
        (true, aspect::DISPLAY_HEIGHT) => ["Needs a 3D resolution below the display's", TAB_HINT[1]],
        (true, _) => ["Unscaled, with black around it", TAB_HINT[1]],
    }
}

/// What *Crouch toggle* means, under the footer while that row is chosen.
fn crouch_hint(toggles: bool) -> [&'static str; 2] {
    [if toggles { "Press to crouch, again to stand up" } else { "Crouches while the key or X is held" }, TAB_HINT[1]]
}

/// What the choice of *Mouse and keyboard* means, under the footer while that row is chosen.
fn controls_hint(modern: bool) -> [&'static str; 2] {
    if modern { ["Mouse turns, its buttons attack and cast", "Its keys: Controls menu, see Hotkeys"] } else { ["The mouse and keys of the original", TAB_HINT[1]] }
}

/// What the frame rate's row does to the game's own option, which would give 60 at 30 too.
const FRAME_RATE_HINT: &str = "Used instead of the game's own option";

/// The two lines under the footer. A warning takes the place of the hints, which are the least
/// needed. `chosen` is the selected row, which has a hint of its own for the patch.
fn footer_lines(game: &Game, settings: &Settings, status: &(String, bool), warning: &Option<[String; 2]>, tab: Tab, chosen: Option<Row>, waiting: bool) -> [(String, (u8, u8, u8)); 2] {
    let line = |text: &str, colour| (text.to_string(), colour);
    match (tab, warning) {
        (Tab::Main, Some([first, second])) => [line(first, VALUE), line(second, VALUE)],
        (Tab::Main, None) if chosen == Some(Row::Patch) => {
            // The port never downloads it: the player does, from here.
            [line(PATCH_HINT[0], DIM), line(PATCH_HINT[1], VALUE)]
        }
        (Tab::Main, None) => {
            let keys = if !status.1 { message::PROBLEM_HINT } else { "Arrows/d-pad, Enter/A, Esc to quit" };
            [line("Drop a disc image or folder here", DIM), line(keys, DIM)]
        }
        (Tab::Hotkeys, _) if waiting => [line(HOTKEY_WAITING_HINT[0], VALUE), line(HOTKEY_WAITING_HINT[1], DIM)],
        (Tab::Hotkeys, _) => [line(HOTKEY_HINT[0], DIM), line(HOTKEY_HINT[1], DIM)],
        (Tab::Graphics, _) if chosen == Some(Row::Aspect) && !fixed_resolution(game, settings) => {
            let [first, second] = aspect_hint(settings.aspect);
            [line(first, VALUE), line(second, DIM)]
        }
        (Tab::Graphics, _) if chosen == Some(Row::Scale) && !fixed_resolution(game, settings) => {
            let [first, second] = size_hint(settings.aspect, settings.height);
            [line(first, VALUE), line(second, DIM)]
        }
        (Tab::Graphics, _) if chosen == Some(Row::Scaling) => {
            let [first, second] = scaling_hint(settings.one_to_one, settings.height);
            [line(first, VALUE), line(second, DIM)]
        }
        (Tab::Graphics, _) if chosen == Some(Row::FrameRate) => [line(FRAME_RATE_HINT, VALUE), line(TAB_HINT[1], DIM)],
        (Tab::Graphics, _) if fixed_resolution(game, settings) => [line("Software draws 3D at 640 x 480", DIM), line(TAB_HINT[1], DIM)],
        (Tab::Advanced, _) if chosen == Some(Row::Controls) => {
            let [first, second] = controls_hint(settings.modern_controls);
            [line(first, VALUE), line(second, DIM)]
        }
        (Tab::Advanced, _) if chosen == Some(Row::CrouchToggle) => {
            let [first, second] = crouch_hint(settings.crouch_toggles);
            [line(first, VALUE), line(second, DIM)]
        }
        _ => [line(TAB_HINT[0], DIM), line(TAB_HINT[1], DIM)],
    }
}

/// A text of what a tab's picture shows, saved beside it as `NAME.txt` and kept in the README's
/// `release/launcher-rows/` folder: one line per row (label, then its right side) and per
/// footer line, and for the main tab the tabs, the status and the look (this launcher's colours
/// are constants, not a `launcherTheme`). It has no version: the picture doesn't either.
/// `./port check` compares it with a fresh one, so a picture that no longer shows the launcher
/// is found (`tools/check-launcher-pictures.py`). The game folder's path is left out, as it
/// differs from run to run.
fn fingerprint(game: &Game, settings: &Settings, status: &(String, bool), warning: &Option<[String; 2]>, tab: Tab, tabs: &[Tab], selected: usize, waiting: bool) -> String {
    let all = rows(game, tab, &settings.folder);
    let mut text = format!("tab: {}\n", tab.label());
    if tab == Tab::Main {
        let look = [look::LEATHER, PANEL, SELECTED, look::GOLD, TEXT, VALUE, GOOD, BAD, DIM].map(|(r, g, b)| format!("{r:02x}{g:02x}{b:02x}")).join(",");
        text += &format!("title: {}\ntabs: {}\nstatus: {}\ntheme: {look}\n", game.title.to_uppercase(), tabs.iter().map(|tab| tab.label()).collect::<Vec<_>>().join(", "), status.0);
    }
    for (index, row) in all.iter().enumerate() {
        let right = right_text(game, settings, status, *row, waiting && index == selected).unwrap_or_default();
        text += &format!("row: {} | {}\n", label_of(game, *row), right);
    }
    for (line, _) in footer_lines(game, settings, status, warning, tab, all.get(selected).copied(), waiting) {
        text += &format!("footer: {line}\n");
    }
    text
}

/// Set while `snapshot` draws, so the drawing stays in the renderer to be read.
static TAKING_PICTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The `launcher:NAME` script step, for the README's picture of the launcher
/// (`release/launcher.png`): with a display (`./port recomp NAME "display
/// launcher:launcher"`), the launcher is drawn once and saved as NAME.png
/// beside the run's other pictures, and the scripted run goes on without it.
pub fn snapshot(game: &Game, settings: &Settings) {
    let Ok(script) = std::env::var("RECOMP_SCRIPT") else { return };
    let Some(name) = script.split_whitespace().find_map(|step| step.strip_prefix("launcher:")) else { return };
    // The texts of an earlier run go, so that a tab the launcher no longer has leaves none.
    let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
    for entry in std::fs::read_dir(&out).into_iter().flatten().flatten() {
        let file = entry.file_name().to_string_lossy().to_string();
        if file.starts_with(name) && file.ends_with(".txt") && file.get(name.len()..name.len() + 1).is_none_or(|next| next == "." || next == "-") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    let Some(sdl) = Sdl::open(game) else {
        println!("no window for the launcher's picture");
        return;
    };
    let tabs = tabs(game);
    let all = rows(game, Tab::Main, &settings.folder);
    let start = all.iter().position(|row| *row == Row::Start).unwrap_or(0);
    let status = folder_status(game, &settings.folder);
    // The picture of one tab, and the text of what it shows beside it.
    let picture = |name: &str, tab: Tab, selected: usize, waiting: bool| {
        draw(&sdl, game, settings, &status, &None, selected, tab, &tabs, waiting);
        save_picture(&sdl, name);
        let text = fingerprint(game, settings, &status, &None, tab, &tabs, selected, waiting);
        let _ = std::fs::write(format!("{out}/{name}.txt"), text);
    };
    TAKING_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
    picture(name, Tab::Main, start, false);
    if let Some(text) = problem_text(game, &settings.folder) {
        println!("launcher message: {text}");
        message::draw(&sdl, game, "Game files", &message::lines(&text), 0, message::BACK, None);
        save_picture(&sdl, &format!("{name}-message"));
    }
    // Each other tab as NAME-graphics.png and so on; the hotkeys waiting for a key, which
    // has the longest texts.
    for tab in tabs.iter().skip(1) {
        picture(&format!("{name}-{}", tab.label().to_lowercase()), *tab, 0, *tab == Tab::Hotkeys);
    }
    draw_progress(&sdl, game, 42);
    save_picture(&sdl, &format!("{name}-progress"));
    TAKING_PICTURE.store(false, std::sync::atomic::Ordering::Relaxed);
    sdl.close();
}

/// Saves what's drawn as NAME.png beside the run's other pictures.
fn save_picture(sdl: &Sdl, name: &str) {
    const PIXELFORMAT_RGB24: u32 = 0x1710_1803;
    unsafe {
        let read = (sdl.read_pixels)(sdl.renderer, std::ptr::null());
        let rgb = if read.is_null() { read } else { (sdl.convert_surface)(read, PIXELFORMAT_RGB24) };
        if !rgb.is_null() {
            let base = rgb as *const u8;
            let (width, height, pitch) = (*(base.add(8) as *const i32), *(base.add(12) as *const i32), *(base.add(16) as *const i32));
            let pixels = *(base.add(24) as *const *const u8);
            let mut rows = Vec::with_capacity((width * height * 3) as usize);
            for y in 0..height {
                rows.extend_from_slice(std::slice::from_raw_parts(pixels.add((y * pitch) as usize), (width * 3) as usize));
            }
            let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
            crate::host::script::write_png(&format!("{out}/{name}.png"), width as u32, height as u32, &rows);
            println!("launcher saved as {name}.png");
            (sdl.destroy_surface)(rgb);
        }
        if !read.is_null() {
            (sdl.destroy_surface)(read);
        }
    }
}

/// Whether the chosen renderer draws 3D at 640x480 whatever the resolution row says. Only Glide
/// is drawn by the runtime, at any size. The chosen resolution is kept for when Glide is chosen
/// again.
fn fixed_resolution(game: &Game, settings: &Settings) -> bool {
    game.renderers.get(settings.renderer).is_some_and(|(_, label)| label.eq_ignore_ascii_case("Software"))
}

/// Whether the graphics card draws the game's 3D, which anti-aliasing needs: Glide, unless
/// `--drawing=processor` asked for the processor. The chosen level is kept for when it does.
fn card_draws(game: &Game, settings: &Settings) -> bool {
    !fixed_resolution(game, settings) && !settings.processor
}

/// The next anti-aliasing level on the launcher's row, `step` 0 or 1 up, -1 down, round.
fn msaa_after(level: i32, step: i32) -> i32 {
    let count = recomp_msaa::LEVELS.len() as i32;
    let at = recomp_msaa::choice_of(level) as i32 + if step == 0 { 1 } else { step };
    recomp_msaa::LEVELS[at.rem_euclid(count) as usize]
}

/// The value a setting row shows on its right, between its arrows.
fn value_text(game: &Game, row: Row, settings: &Settings) -> Option<String> {
    let value = match row {
        Row::Aspect | Row::Scale if fixed_resolution(game, settings) => return None,
        Row::Aspect => aspect::shape_name(settings.aspect).to_string(),
        // The display's size is noted by the launcher's window (`aspect::set_display`); with
        // none known, only that it's the display's.
        Row::Scale if settings.height == aspect::DISPLAY_HEIGHT && aspect::display().is_none() => "Display".to_string(),
        Row::Scale if original_size(settings.aspect, settings.height) => ORIGINAL_SIZE.to_string(),
        // Without its shape, which the row above names (user, 2026-12-23).
        Row::Scale => {
            let (width, height) = aspect::size_for(settings.aspect, aspect::display(), settings.height);
            let display = if settings.height == aspect::DISPLAY_HEIGHT { "Display " } else { "" };
            format!("{display}{width} x {height}")
        }
        Row::Msaa if !card_draws(game, settings) => return None,
        Row::Msaa => recomp_msaa::LABELS[recomp_msaa::choice_of(settings.msaa)].to_string(),
        Row::FrameRate => settings.frame_rate.to_string(),
        Row::MidiMusic => settings.midi_music.label().to_string(),
        Row::Display => (if settings.fullscreen { "Fullscreen" } else { "Window" }).to_string(),
        Row::Scaling => (if settings.one_to_one { "Actual size" } else { "Fit to screen" }).to_string(),
        Row::Renderer => game.renderers.get(settings.renderer)?.1.to_string(),
        Row::Vsync => (if settings.vsync { "On" } else { "Off" }).to_string(),
        Row::Language => game.languages.get(settings.language)?.1.to_string(),
        Row::Switch(switch) => (if settings.switches[switch] { "On" } else { "Off" }).to_string(),
        Row::Mod(index) => (if settings.mods[index] { "On" } else { "Off" }).to_string(),
        Row::Files => (if settings.xdg { "Home (XDG)" } else { "Beside program" }).to_string(),
        Row::CrouchToggle => (if settings.crouch_toggles { "On" } else { "Off" }).to_string(),
        Row::Controls => (if settings.modern_controls { "Modern" } else { "Classic" }).to_string(),
        Row::MouseTilt if !settings.modern_controls => return None,
        Row::MouseTilt => (if settings.mouse_tilts { "On" } else { "Off" }).to_string(),
        Row::SkipLauncher => (if settings.skip_launcher { "On" } else { "Off" }).to_string(),
        _ => return None,
    };
    Some(format!("< {value} >"))
}

/// The step a click at `x` on a row means: down on its `<`, up on its `>`, and
/// otherwise what Enter does.
fn click_step(game: &Game, row: Row, settings: &Settings, x: f32) -> i32 {
    let right = WIDTH - MARGIN - 4.0;
    let Some(text) = value_text(game, row, settings) else { return 0 };
    let character = font::ROW.width;
    let left = right - font::ROW.text_width(&text);
    // A little wider than the arrow itself, which is one character.
    if (left - character..left + 1.5 * character).contains(&x) {
        -1
    } else if (right - 1.5 * character..right + character).contains(&x) {
        1
    } else {
        0
    }
}

/// Changes a setting by one step, or does what a button row does. Returns the
/// outcome when the launcher is done.
fn change(sdl: &Sdl, game: &Game, row: Row, step: i32, settings: &mut Settings, ready: bool) -> Option<bool> {
    note(&format!("pressed {row:?}, step {step}"));
    match row {
        Row::Folder => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_folder)(folder_picked, std::ptr::null_mut(), sdl.window, start.as_ptr(), false) };
        }
        // A file: the disc image, or any file of a game that's in a folder. The
        // patch row's file is told apart by what it holds, so it shares this.
        Row::File | Row::Patch => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_file)(folder_picked, std::ptr::null_mut(), sdl.window, std::ptr::null(), 0, start.as_ptr(), false) };
        }
        Row::Aspect | Row::Scale if fixed_resolution(game, settings) => {}
        Row::Aspect => {
            settings.aspect = aspect::next_shape(settings.aspect, step);
            settings.height = aspect::height_in(settings.aspect, aspect::display(), settings.height);
        }
        Row::Scale => settings.height = aspect::next_height(settings.aspect, aspect::display(), settings.height, step),
        Row::Msaa if !card_draws(game, settings) => {}
        Row::Msaa => settings.msaa = msaa_after(settings.msaa, step),
        Row::FrameRate => settings.frame_rate = frame_rate::after(settings.frame_rate),
        Row::MidiMusic => settings.midi_music = settings.midi_music.after(),
        Row::Display => settings.fullscreen = !settings.fullscreen,
        Row::Scaling => settings.one_to_one = !settings.one_to_one,
        Row::Vsync => settings.vsync = !settings.vsync,
        Row::Renderer => {
            // Past any the folder can't run, such as Glide on the German disc.
            let count = game.renderers.len() as i32;
            let step = if step == 0 { 1 } else { step };
            let mut next = settings.renderer as i32;
            for _ in 0..count {
                next = (next + step).rem_euclid(count);
                if loader::renderer_available(game, &settings.folder, next as usize) {
                    break;
                }
            }
            settings.renderer = next as usize;
            loader::choose_renderer(game, settings.renderer);
        }
        Row::Language => {
            let count = game.languages.len() as i32;
            settings.language = (settings.language as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Switch(index) => settings.switches[index] = !settings.switches[index],
        Row::Mod(index) => settings.mods[index] = !settings.mods[index],
        Row::Files => settings.xdg = !settings.xdg,
        Row::CrouchToggle => settings.crouch_toggles = !settings.crouch_toggles,
        Row::Controls => settings.modern_controls = !settings.modern_controls,
        Row::MouseTilt if settings.modern_controls => settings.mouse_tilts = !settings.mouse_tilts,
        Row::SkipLauncher if ready => settings.skip_launcher = !settings.skip_launcher,
        Row::HotkeysReset if step == 0 => {
            hotkeys::reset();
            note("hotkeys reset");
        }
        Row::Start if step == 0 && ready => return Some(true),
        Row::Quit if step == 0 => return Some(false),
        _ => {}
    }
    None
}

/// The Hotkeys tab's texts, each short enough for its line at full size
/// (`hotkey_texts_fit_the_screen`).
const HOTKEY_WAITING: &str = "Press a key or button";
const HOTKEY_WAITING_HINT: [&str; 2] = ["Press a key or button", "Esc/B: cancel"];
const HOTKEY_HINT: [&str; 2] = ["Enter/A: change   Del/X: none", "LB/RB or Q/E: tab, Esc/B: back"];

/// What a key or button does on the Hotkeys tab while a hotkey waits for its new key: the
/// next key or button becomes the hotkey's, and Escape or B cancels. Returns the new text for
/// the log, if one was set.
fn hotkey_answer(index: usize, kind: u32, key: u32, button: u8) -> Option<u32> {
    match kind {
        EVENT_KEY_DOWN if key != KEY_ESCAPE => {
            hotkeys::set(index, key);
            Some(key)
        }
        EVENT_GAMEPAD_BUTTON_DOWN if button != BUTTON_EAST => {
            hotkeys::set(index, hotkeys::pad(button));
            Some(hotkeys::pad(button))
        }
        _ => None,
    }
}

pub fn show(game: &Game, mut settings: Settings) -> Outcome {
    let gave_folder = std::env::args().skip(1).any(|argument| !argument.starts_with("--"));
    load(game, &mut settings, gave_folder);
    settings.renderer = loader::usable_renderer(game, &settings.folder, settings.renderer);
    loader::choose_renderer(game, settings.renderer);
    note_settings(game, &settings);
    note("opening the window");
    let Some(sdl) = Sdl::open(game) else {
        note(&format!("no window: {}", sdl_error()));
        return Outcome::Unavailable(settings);
    };
    note("window open, checking the game");
    let tabs = tabs(game);
    let mut tab = Tab::Main;
    let mut all = rows(game, tab, &settings.folder);
    let start_row = all.iter().position(|row| *row == Row::Start).unwrap_or(0);
    // Whether the chosen hotkey waits for its key.
    let mut waiting = false;
    let mut status = folder_status(game, &settings.folder);
    note(&status.0);
    let mut warning = folder_warning(game, &settings.folder);
    // Why starting or patching failed, with the row's line for it, until other files are
    // picked.
    let mut failure: Option<(&str, String)> = None;
    // Start is ready to press, unless the folder needs choosing first.
    let mut selected = if status.1 { start_row } else { 0 };
    let mut event = Event([0; 128]);
    let finished = loop {
        let mut result = None;
        let mut show_problem = false;
        while unsafe { (sdl.poll)(&mut event) } {
            unsafe { (sdl.convert)(sdl.renderer, &mut event) };
            let kind = event.u32_at(0);
            // A hotkey waits for its key: every key and button is the answer, the ones that
            // change tabs and rows too, and only Escape and B cancel.
            if waiting {
                if kind == EVENT_QUIT {
                    result = Some(false);
                    break;
                }
                if let Row::Hotkey(hotkey) = all[selected] {
                    let answer = hotkey_answer(hotkey, kind, event.u32_at(28), event.0[20]);
                    if let Some(key) = answer {
                        note(&format!("hotkey {} set to {}", hotkeys::HOTKEYS[hotkey].name, hotkeys::display_name(key)));
                    }
                    if answer.is_some() || matches!(kind, EVENT_KEY_DOWN | EVENT_GAMEPAD_BUTTON_DOWN) {
                        waiting = false;
                    }
                }
                continue;
            }
            // Delete, Backspace or X turns the chosen hotkey off: no key triggers it.
            let clear = match kind {
                EVENT_KEY_DOWN => matches!(event.u32_at(28), KEY_DELETE | KEY_BACKSPACE),
                EVENT_GAMEPAD_BUTTON_DOWN => event.0[20] == BUTTON_WEST,
                _ => false,
            };
            if clear {
                if let Row::Hotkey(hotkey) = all[selected] {
                    hotkeys::set(hotkey, hotkeys::NONE);
                    note(&format!("hotkey {} turned off", hotkeys::HOTKEYS[hotkey].name));
                }
                continue;
            }
            // LB and RB, Q and E, Page Up and Page Down, Ctrl+Tab, or a click on a tab.
            let tab_step = match kind {
                EVENT_KEY_DOWN => tabs::key_step(event.u32_at(28), event.0[32]),
                EVENT_GAMEPAD_BUTTON_DOWN => tabs::button_step(event.0[20]),
                _ => None,
            };
            let clicked = if kind == EVENT_MOUSE_BUTTON_DOWN { tabs::at(&tabs, BAR_TOP, event.f32_at(28), event.f32_at(32)).map(|index| tabs[index]) } else { None };
            if let Some(next) = clicked.or_else(|| tab_step.map(|step| tabs::stepped(&tabs, tab, step))) {
                if next != tab {
                    tab = next;
                    all = rows(game, tab, &settings.folder);
                    selected = 0;
                    note(&format!("tab {}", tab.label()));
                }
                continue;
            }
            let action = match kind {
                EVENT_QUIT => Some((None, 0, true)),
                EVENT_KEY_DOWN => match event.u32_at(28) {
                    KEY_UP => Some((Some(-1), 0, false)),
                    KEY_DOWN => Some((Some(1), 0, false)),
                    KEY_LEFT => Some((None, -1, false)),
                    KEY_RIGHT => Some((None, 1, false)),
                    KEY_RETURN | KEY_SPACE => Some((None, 0, false)),
                    KEY_ESCAPE => Some((None, 0, true)),
                    _ => None,
                },
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                    None
                }
                EVENT_GAMEPAD_BUTTON_DOWN => match event.0[20] {
                    BUTTON_UP => Some((Some(-1), 0, false)),
                    BUTTON_DOWN => Some((Some(1), 0, false)),
                    BUTTON_LEFT => Some((None, -1, false)),
                    BUTTON_RIGHT => Some((None, 1, false)),
                    BUTTON_SOUTH => Some((None, 0, false)),
                    BUTTON_START => {
                        // Start game, from any tab.
                        selected = all.iter().position(|row| *row == Row::Start).unwrap_or(start_row);
                        Some((None, 0, false))
                    }
                    BUTTON_EAST => Some((None, 0, true)),
                    _ => None,
                },
                kind @ (EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN) => {
                    let (x, y) = (event.f32_at(28), event.f32_at(32));
                    let hit = (0..all.len()).find(|index| {
                        let [left, top, width, height] = row_area(&all, *index, tab);
                        (left..left + width).contains(&x) && (top..top + height).contains(&y)
                    });
                    match hit {
                        Some(index) => {
                            selected = index;
                            (kind == EVENT_MOUSE_BUTTON_DOWN).then(|| (None, click_step(game, all[index], &settings, x), false))
                        }
                        None => None,
                    }
                }
                EVENT_DROP_FILE => {
                    take_drop(&event);
                    None
                }
                _ => None,
            };
            let Some((movement, step, quit)) = action else { continue };
            // Escape and B go back to the main tab before they leave the launcher, and
            // closing the window always quits.
            if quit && kind != EVENT_QUIT && tab != Tab::Main {
                tab = Tab::Main;
                all = rows(game, tab, &settings.folder);
                selected = 0;
                continue;
            }
            if quit {
                result = Some(false);
                break;
            }
            if let Some(movement) = movement {
                selected = (selected as i32 + movement).rem_euclid(all.len() as i32) as usize;
                continue;
            }
            let row = all[selected];
            // Left and right move between the two buttons of the footer.
            if step != 0 && matches!(row, Row::Start | Row::Quit) {
                if (row == Row::Start) == (step > 0) {
                    selected = all.iter().position(|other| *other != row && matches!(other, Row::Start | Row::Quit)).unwrap_or(selected);
                }
                continue;
            }
            // A hotkey's row waits for its new key.
            if step == 0 && matches!(row, Row::Hotkey(_)) {
                waiting = true;
                continue;
            }
            // Start with files that can't be used says why.
            if row == Row::Start && step == 0 && !status.1 {
                show_problem = true;
                break;
            }
            let done = change(&sdl, game, row, step, &mut settings, status.1);
            // Where files are kept holds from the moment it's picked, not only from the
            // start: unpacking, copying and patching write there, and an unpacked disc is
            // looked for there. Saving takes it up.
            if row == Row::Files {
                save(game, &settings);
                // The folders couldn't be made: the row says what's so.
                settings.xdg = xdg_on();
                *PATCH_WANTED.lock().unwrap() = None;
                settings.renderer = loader::usable_renderer(game, &settings.folder, settings.renderer);
                loader::choose_renderer(game, settings.renderer);
                status = folder_status(game, &settings.folder);
                note(&status.0);
                failure = None;
                all = rows(game, tab, &settings.folder);
                selected = all.iter().position(|row| *row == Row::Files).unwrap_or(0);
            }
            if let Some(done) = done {
                result = Some(done);
                break;
            }
            // Renderers that are programs of their own are versions of their own too.
            if all[selected] == Row::Renderer {
                status = folder_status(game, &settings.folder);
            }
        }
        if let Some(picked) = PICKED.lock().unwrap().take() {
            // Patch 1.30, picked or dropped, goes into the chosen game. Anything else is a
            // game to choose.
            note(&format!("picked {picked:?}"));
            let patch = super::rtpatch::patch_data(std::path::Path::new(&picked));
            failure = None;
            if let Some(patch) = patch.transpose() {
                note("adding patch 1.30");
                status = match patch {
                    Ok(patch) => add_patch(&sdl, game, &settings.folder, &patch),
                    Err(problem) => (problem, false),
                };
                if !status.1 {
                    failure = Some((PATCH_FAILED, std::mem::replace(&mut status.0, PATCH_FAILED.to_string())));
                    note(failure.as_ref().map_or("", |(_, problem)| problem));
                }
            } else {
                status = choose_game(game, &mut settings, &picked);
            }
            note(&status.0);
            show_problem = !status.1;
            settings.renderer = loader::usable_renderer(game, &settings.folder, settings.renderer);
            loader::choose_renderer(game, settings.renderer);
            warning = folder_warning(game, &settings.folder);
            // The folder's rows and what was found are on the main tab.
            tab = Tab::Main;
            waiting = false;
            all = rows(game, tab, &settings.folder);
            let next = if status.1 { Row::Start } else { Row::Patch };
            selected = all.iter().position(|row| *row == next).unwrap_or(0);
        }
        // If unpacking a disc image fails the launcher stays, with the reason
        // where the folder's state is shown.
        if result == Some(true) {
            note("preparing the start");
            if let Err(problem) = prepare_start(game, &settings, &mut unpack_progress(&sdl, game)) {
                note(&problem);
                let title = if super::cds::is_disc(std::path::Path::new(&settings.folder)) { message::UNPACK_FAILED } else { message::COPY_FAILED };
                status = (title.to_string(), false);
                failure = Some((title, problem));
                show_problem = true;
                selected = 0;
                result = None;
            }
        }
        if show_problem && result.is_none() {
            let told = match &failure {
                Some((title, problem)) => Some((*title, problem.clone())),
                None => problem_text(game, &settings.folder).map(|problem| ("Game files", problem)),
            };
            if let Some((title, text)) = told {
                if message::show(&sdl, game, title, &text) {
                    result = Some(false);
                }
            }
        }
        if let Some(done) = result {
            break done;
        }
        draw(&sdl, game, &settings, &status, &warning, selected, tab, &tabs, waiting);
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    };
    note(if finished { "closing to start the game" } else { "closing, the player quit" });
    note_settings(game, &settings);
    sdl.close();
    close(game, settings, finished)
}

/// What the launcher hands on when it closes, to start the game (`finished`)
/// or not. The settings are kept either way: a row changed and then left with
/// Quit (or Escape) stays changed at the next start (user, 2026-12-12: "clicking
/// quit should save the settings", as Drakan's and the shared launcher do).
fn close(game: &Game, settings: Settings, finished: bool) -> Outcome {
    save(game, &settings);
    if finished {
        Outcome::Start(settings)
    } else {
        Outcome::Quit
    }
}

#[cfg(test)]
mod image_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_plate_is_as_wide_as_the_rows_and_clears_the_frame_and_tabs() {
        let row = row_area(&[Row::Folder], 0, Tab::Main);
        assert_eq!((PLATE[0], PLATE[2]), (row[0], row[2]));
        // Clear of the frame's line above, and the tab bar 4 pixels below.
        assert!(PLATE[1] > 4.0);
        assert_eq!(BAR_TOP - (PLATE[1] + PLATE[3]), 4.0);
        // The letters (16 high) fit inside the plate's rim.
        assert!(TITLE_TOP > PLATE[1] && TITLE_TOP + 16.0 < PLATE[1] + PLATE[3]);
        // The longest title there will be fits the plate.
        let line = "LANDS OF LORE II - RUST - 0.62-beta";
        assert!(line.len() as f32 * CHARACTER <= PLATE[2] - 8.0);
        // The hints' panel holds its two lines and starts under the buttons.
        assert!(HINTS[1] >= FOOTER_TOP + FOOTER_HEIGHT && HINTS_TOP + 24.0 <= HINTS[1] + HINTS[3]);
    }

    #[test]
    fn a_found_games_version_is_shown_whole() {
        assert_eq!(state_text("Found: CD 1.30 (English), disc image"), "Found: CD 1.30 (English), disc image");
        // The longest: GOG's version in a folder that can't be written to.
        assert_eq!(state_text("Found: GOG release, patch 1.30 (English), on disc"), "GOG release, patch 1.30 (English), on disc");
        assert!(state_text(&"x".repeat(90)).chars().count() <= STATE_LONGEST);
        assert!(MARGIN + 4.0 + STATE_INDENT + STATE_LONGEST as f32 * font::SMALL.width <= WIDTH - MARGIN);
    }

    #[test]
    fn picture_header_has_no_version() {
        assert_eq!(header_rest("0.70-beta", false), " - RUST - 0.70-beta");
        assert_eq!(header_rest("0.70-beta", true), " - RUST");
        // Whatever the version, the picture's header is the same, so a release doesn't change it.
        assert_eq!(header_rest("0.60-beta", true), header_rest("0.70-beta", true));
    }

    #[test]
    fn hotkey_texts_fit_the_screen() {
        // A line centred, or from the left margin, stays inside the frame.
        for line in HOTKEY_WAITING_HINT.into_iter().chain(HOTKEY_HINT).chain(TAB_HINT) {
            assert!(font::SMALL.text_width(line) <= WIDTH - 2.0 * MARGIN, "{line:?}");
        }
        // A hotkey's name shares its row with the wait for its key.
        for hotkey in hotkeys::HOTKEYS.iter() {
            assert!(hotkey.label.len() + 1 + HOTKEY_WAITING.len() <= LONGEST_TEXT, "{}", hotkey.label);
        }
    }

    /// A game with these switches and nothing else, for the tabs' rows.
    fn game_with(switches: &'static [(&'static str, u32, &'static str)]) -> Game {
        Game {
            title: "Test",
            version: "0",
            needs: "",
            command: "",
            switches,
            renderers: &[("XA_3DFX.EXE", "Glide"), ("XA.EXE", "Software")],
            languages: &[],
            mods: &[],
            modules: &[],
            tables: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            install: &[],
            cd_tracks: &[],
            normal_exits: &[],
        }
    }

    #[test]
    fn a_switch_is_on_the_tab_its_label_names() {
        let game = game_with(&[("plain", 0, "Plain"), ("low", 0, "graphics: Only low resolutions"), ("quiet", 0, "advanced: Quiet")]);
        let on = |tab| rows(&game, tab, "/nowhere");
        assert!(on(Tab::Main).contains(&Row::Switch(0)));
        assert!(on(Tab::Graphics).contains(&Row::Switch(1)));
        assert!(on(Tab::Advanced).contains(&Row::Switch(2)));
        assert!(!on(Tab::Main).contains(&Row::Switch(1)));
        assert_eq!(label_of(&game, Row::Switch(1)), "Only low resolutions");
    }

    #[test]
    fn graphics_has_the_renderer_and_vsync() {
        let game = game_with(&[]);
        let graphics = rows(&game, Tab::Graphics, "/nowhere");
        assert_eq!(graphics, [Row::Aspect, Row::Scale, Row::Msaa, Row::Display, Row::Scaling, Row::Renderer, Row::FrameRate, Row::Vsync, Row::Start, Row::Quit]);
        // None of them is on the main tab, which has the game's folder, the disc and the rest.
        let main = rows(&game, Tab::Main, "/nowhere");
        for row in [Row::Aspect, Row::Scale, Row::Msaa, Row::Display, Row::Scaling, Row::Renderer, Row::FrameRate, Row::Vsync] {
            assert!(!main.contains(&row));
        }
        assert_eq!(&main[..2], [Row::Folder, Row::File]);
    }

    /// Off unless asked for; the row steps Off, 2x, 4x, 8x both ways, and is greyed out (with
    /// the choice kept) when the processor draws.
    #[test]
    fn anti_aliasing_starts_off_and_the_row_steps_through_the_levels() {
        let game = game_with(&[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert_eq!(settings.msaa, 1);
        assert_eq!(label_of(&game, Row::Msaa), "Anti-aliasing");
        assert_eq!(value_text(&game, Row::Msaa, &settings).as_deref(), Some("< Off >"));
        let mut shown = Vec::new();
        for _ in 0..4 {
            settings.msaa = msaa_after(settings.msaa, 0);
            shown.push(value_text(&game, Row::Msaa, &settings).unwrap());
        }
        assert_eq!(shown, ["< 2x >", "< 4x >", "< 8x >", "< Off >"]);
        assert_eq!(msaa_after(1, -1), 8);
        assert_eq!(msaa_after(4, -1), 2);
        assert_eq!(loader::settings_from_arguments(&game, &["--msaa=4".to_string()]).msaa, 4);
        assert_eq!(loader::settings_from_arguments(&game, &["--msaa=3".to_string()]).msaa, 2);
        settings.msaa = 4;
        settings.processor = true;
        assert_eq!(value_text(&game, Row::Msaa, &settings), None);
        assert_eq!(settings.msaa, 4);
    }

    #[test]
    fn the_frame_rate_row_starts_at_the_best_and_steps() {
        let game = game_with(&[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert_eq!(value_text(&game, Row::FrameRate, &settings).as_deref(), Some("< 60 >"));
        settings.frame_rate = frame_rate::after(settings.frame_rate);
        assert_eq!(value_text(&game, Row::FrameRate, &settings).as_deref(), Some("< 30 >"));
        assert!(font::SMALL.text_width(FRAME_RATE_HINT) <= WIDTH - 2.0 * MARGIN - 8.0);
        // No row for it, as in the other ports: always 16x (user, 2026-12-22).
        assert_eq!(settings.anisotropy, 16);
    }

    /// As large as fits, as before there was a row, unless chosen or asked for (GitHub issue #3).
    #[test]
    fn scaling_starts_at_fit() {
        let game = game_with(&[]);
        let given = |arguments: &[String]| value_text(&game, Row::Scaling, &loader::settings_from_arguments(&game, arguments));
        assert_eq!(label_of(&game, Row::Scaling), "Scaling");
        assert_eq!(given(&[]).as_deref(), Some("< Fit to screen >"));
        assert_eq!(given(&["--scaling=1:1".to_string()]).as_deref(), Some("< Actual size >"));
        for hint in [(false, 1200), (true, 1200), (true, aspect::DISPLAY_HEIGHT)].map(|(one, height)| scaling_hint(one, height)).into_iter().flatten() {
            assert!(font::SMALL.text_width(hint) <= WIDTH - 2.0 * MARGIN - 8.0, "{hint}");
        }
    }

    /// Off, as the original's key works, unless chosen or asked for.
    #[test]
    fn crouch_toggle_starts_off() {
        let game = game_with(&[]);
        let given = |arguments: &[String]| value_text(&game, Row::CrouchToggle, &loader::settings_from_arguments(&game, arguments));
        assert_eq!(label_of(&game, Row::CrouchToggle), "Crouch toggle");
        assert_eq!(given(&[]).as_deref(), Some("< Off >"));
        assert_eq!(given(&["--crouch-toggle=on".to_string()]).as_deref(), Some("< On >"));
        for hint in [false, true].map(crouch_hint).into_iter().flatten() {
            assert!(font::SMALL.text_width(hint) <= WIDTH - 2.0 * MARGIN - 8.0, "{hint}");
        }
    }

    /// The original's, unless chosen or asked for; up and down only counts for the modern layout.
    #[test]
    fn the_controls_start_as_the_originals() {
        let game = game_with(&[]);
        let given = |arguments: &[&str]| {
            let arguments: Vec<String> = arguments.iter().map(|argument| argument.to_string()).collect();
            let settings = loader::settings_from_arguments(&game, &arguments);
            [Row::Controls, Row::MouseTilt].map(|row| value_text(&game, row, &settings))
        };
        let some = |text: &str| Some(text.to_string());
        assert_eq!(given(&[]), [some("< Classic >"), None]);
        assert_eq!(given(&["--controls=modern"]), [some("< Modern >"), some("< On >")]);
        assert_eq!(given(&["--controls=modern", "--mouse-look-up-down=off"]), [some("< Modern >"), some("< Off >")]);
        for hint in [false, true].map(controls_hint).into_iter().flatten() {
            assert!(font::SMALL.text_width(hint) <= WIDTH - 2.0 * MARGIN - 8.0, "{hint}");
        }
    }

    /// Every tab has a row of its own, whatever the game adds: Sound since *MIDI music*,
    /// Advanced has *Skip launcher*.
    #[test]
    fn every_tab_is_shown_without_switches_or_mods() {
        let game = game_with(&[]);
        assert_eq!(tabs(&game), [Tab::Main, Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced]);
        assert!(tabs(&game).into_iter().all(|tab| rows(&game, tab, "/nowhere").len() > FOOTER_ROWS));
    }

    #[test]
    fn the_midi_music_row_starts_at_the_soundfont_and_changes_to_fm() {
        let game = game_with(&[("loud", 0, "sound: Loud")]);
        assert_eq!(rows(&game, Tab::Sound, "/nowhere"), [Row::MidiMusic, Row::Switch(0), Row::Start, Row::Quit]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert_eq!(value_text(&game, Row::MidiMusic, &settings).as_deref(), Some("< Soundfont >"));
        settings.midi_music = settings.midi_music.after();
        assert_eq!(value_text(&game, Row::MidiMusic, &settings).as_deref(), Some("< FM (OPL3) >"));
        let given = loader::settings_from_arguments(&game, &["--midi-music=fm".to_string()]);
        assert_eq!(given.midi_music, fm_music::Player::Fm);
        // Label and value share the row's one line.
        for player in [fm_music::Player::Soundfont, fm_music::Player::Fm] {
            assert!(label_of(&game, Row::MidiMusic).len() + 5 + player.label().len() <= LONGEST_TEXT);
        }
    }

    #[test]
    fn skip_launcher_is_on_the_advanced_tab_not_the_main_one() {
        let game = game_with(&[]);
        assert!(!rows(&game, Tab::Main, "/nowhere").contains(&Row::SkipLauncher));
        let advanced = rows(&game, Tab::Advanced, "/nowhere");
        assert_eq!(advanced[..4], [Row::Controls, Row::MouseTilt, Row::CrouchToggle, Row::SkipLauncher]);
        assert_eq!(advanced.contains(&Row::Files), XDG_OFFERED);
        assert_eq!(label_of(&game, Row::SkipLauncher), "Skip launcher next time");
    }

    #[test]
    fn every_tab_ends_with_start_and_quit_in_the_footer() {
        // This game has no switches of its own, so two are made up for Advanced. Graphics has
        // a renderer here too, which makes eight rows: they are lower, but clear of their text.
        let game = game_with(&[("a", 0, "advanced: A"), ("b", 0, "advanced: B")]);
        assert_eq!(rows(&game, Tab::Graphics, "/nowhere").len(), 10);
        for tab in tabs(&game) {
            let all = rows(&game, tab, "/nowhere");
            assert_eq!(&all[all.len() - 2..], [Row::Start, Row::Quit], "{tab:?}");
            let [_, start_top, start_width, _] = row_area(&all, all.len() - 2, tab);
            let [quit_left, quit_top, quit_width, _] = row_area(&all, all.len() - 1, tab);
            assert_eq!(start_top, quit_top);
            assert!(MARGIN + start_width <= quit_left && quit_left + quit_width <= WIDTH - MARGIN, "{tab:?}");
            // The rows above them keep clear of each other and of the footer.
            let mut bottom = if tab == Tab::Main { INFO_TOP + INFO_HEIGHT } else { BAR_TOP + tabs::BAR_HEIGHT };
            for index in 0..all.len() - 2 {
                let [_, top, _, height] = row_area(&all, index, tab);
                assert!(top >= bottom && height >= font::ROW.height + 2.0, "{tab:?} row {index}");
                bottom = top + height;
            }
            assert!(bottom <= FOOTER_TOP, "{tab:?}");
        }
    }

    #[test]
    fn the_hotkeys_tab_has_a_row_for_each_key() {
        let game = game_with(&[]);
        let all = rows(&game, Tab::Hotkeys, "/nowhere");
        assert_eq!(all.len(), hotkeys::HOTKEYS.len() + 1 + FOOTER_ROWS);
        assert_eq!(all[hotkeys::HOTKEYS.len()], Row::HotkeysReset);
        // The longest label shares its row with the wait for a key.
        for index in 0..hotkeys::HOTKEYS.len() {
            assert!(label_of(&game, Row::Hotkey(index)).len() + 1 + HOTKEY_WAITING.len() <= LONGEST_TEXT);
        }
    }

    #[test]
    fn vsync_starts_off_and_the_row_toggles_it() {
        let game = game_with(&[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert!(!settings.vsync);
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< Off >"));
        settings.vsync = true;
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< On >"));
    }

    /// A row for the shape, with the original's among them (user, 2026-12-23), and one for the
    /// size in that shape. (From 2026-12-14 one row listed every size of every shape.)
    #[test]
    fn the_shape_and_the_size_have_a_row_each() {
        let game = game_with(&[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        let shown = |settings: &Settings| [Row::Aspect, Row::Scale].map(|row| value_text(&game, row, settings).unwrap());
        // The display's own at first; with no display known (no window in tests) only that
        // it's the display's.
        assert_eq!((settings.aspect, settings.height), (aspect::AUTO, aspect::DISPLAY_HEIGHT));
        assert_eq!(shown(&settings), ["< Auto >", "< Display >"]);
        let labels = [Row::Aspect, Row::Scale].map(|row| label_of(&game, row));
        assert_eq!(labels, ["Aspect ratio", "3D resolution"]);
        settings.aspect = 0;
        assert_eq!(shown(&settings), ["< 4:3 (original) >", "< Display >"]);
        settings.height = 768;
        assert_eq!(shown(&settings), ["< 4:3 (original) >", "< 1024 x 768 >"]);
        (settings.aspect, settings.height) = (2, 1080);
        assert_eq!(shown(&settings), ["< 16:9 >", "< 1920 x 1080 >"]);
        // As much of a 21:9 display as the game can fill, said as it is.
        settings.aspect = 3;
        assert_eq!(shown(&settings), ["< 21:9 >", "< 2204 x 1080 >"]);
        // The original's size is marked, at its own shape.
        (settings.aspect, settings.height) = (0, aspect::LOWEST);
        assert_eq!(shown(&settings), ["< 4:3 (original) >", "< 640 x 480 (original) >"]);
        // The longest values fit beside their labels, and the hints under the footer.
        for (label, longest) in labels.into_iter().zip(["< 4:3 (original) >", "< Display 3840 x 2160 >"]) {
            assert!(font::ROW.text_width(label) + font::ROW.text_width(longest) + 2.0 * font::ROW.width <= WIDTH - 2.0 * MARGIN - 8.0);
        }
        let hints = (0..aspect::NAMES.len()).map(aspect_hint).chain([aspect::DISPLAY_HEIGHT, aspect::LOWEST, 1080].map(|height| size_hint(0, height)));
        for hint in hints.flatten() {
            assert!(font::SMALL.text_width(hint) <= WIDTH - 2.0 * MARGIN - 8.0, "{hint}");
        }
        // The software renderer draws 640 x 480: no choice to make.
        settings.renderer = 1;
        assert_eq!([Row::Aspect, Row::Scale].map(|row| value_text(&game, row, &settings)), [None, None]);
        // `--aspect=` on the command line, in any case.
        let given = loader::settings_from_arguments(&game, &["--aspect=21:9".to_string()]);
        assert_eq!(given.aspect, 3);
        let given = loader::settings_from_arguments(&game, &["--aspect=AUTO".to_string()]);
        assert_eq!(given.aspect, aspect::AUTO);
        // A size on the command line alone is that size at 4:3, as before there were shapes.
        let given = loader::settings_from_arguments(&game, &["--height=768".to_string()]);
        assert_eq!(aspect::size_for(given.aspect, None, given.height), (1024, 768));
    }

    #[test]
    fn patch_texts_fit() {
        // The row's label and action, with a space between (user, 2026-11-20: the first label
        // ran into the action), the folder row's lines, and the hints, which have the whole width.
        assert!(PATCH_LABEL.len() + 1 + PATCH_ACTION.len() <= LONGEST_TEXT);
        assert!([PATCH_NEEDED, PATCH_FAILED].iter().all(|text| text.len() <= LONGEST_TEXT));
        assert!(PATCH_HINT.iter().all(|text| font::SMALL.text_width(text) <= WIDTH - 2.0 * MARGIN));
    }

    #[test]
    fn window_fits_the_screen() {
        // 1024x768 with a taskbar: 640x480.
        assert_eq!(window_scale(Some((1024, 728))), 2);
        // With no taskbar, 960x720 and its title bar just fit.
        assert_eq!(window_scale(Some((1024, 768))), 3);
        assert_eq!(window_scale(Some((1920, 1040))), 4);
        assert_eq!(window_scale(Some((3840, 2100))), 4);
        assert_eq!(window_scale(Some((800, 560))), 2);
        assert_eq!(window_scale(Some((640, 400))), 1);
        assert_eq!(window_scale(None), FALLBACK_WINDOW_SCALE);
        assert_eq!(window_scale(Some((0, 0))), FALLBACK_WINDOW_SCALE);
    }

    fn fingerprint_of(game: &Game, settings: &Settings, tab: Tab) -> String {
        fingerprint(game, settings, &(String::from("Found: test"), true), &None, tab, &tabs(game), 0, false)
    }

    #[test]
    fn the_fingerprint_lists_every_row_of_every_tab_and_no_version() {
        let _list = hotkeys::list_lock();
        let game = Game { version: "9.87-beta", ..game_with(&[("loud", 0, "sound: Loud"), ("low", 0, "graphics: Low"), ("quiet", 0, "advanced: Quiet")]) };
        let settings = loader::settings_from_arguments(&game, &[]);
        for tab in tabs(&game) {
            let text = fingerprint_of(&game, &settings, tab);
            let all = rows(&game, tab, &settings.folder);
            let listed: Vec<&str> = text.lines().filter_map(|line| line.strip_prefix("row: ")).collect();
            assert_eq!(listed.len(), all.len(), "{tab:?}");
            for (line, row) in listed.iter().zip(&all) {
                assert!(line.starts_with(label_of(&game, *row)), "{tab:?} {line}");
            }
            assert!(text.starts_with(&format!("tab: {}\n", tab.label())), "{tab:?}");
            assert_eq!(text.lines().filter(|line| line.starts_with("footer: ")).count(), 2, "{tab:?}");
            assert!(!text.contains("9.87"), "{tab:?} has the version");
        }
        // The main tab also has what decides the look: the tabs, the status and the colours.
        let main = fingerprint_of(&game, &settings, Tab::Main);
        assert!(main.contains("tabs: Main, ") && main.contains("status: Found: test\n") && main.contains("theme: ") && main.contains("title: TEST\n"));
    }

    #[test]
    fn the_fingerprint_changes_with_a_value_or_the_hint() {
        let _list = hotkeys::list_lock();
        let game = game_with(&[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        let before = fingerprint_of(&game, &settings, Tab::Graphics);
        assert!(before.contains("row: VSync | < Off >\n"));
        settings.vsync = true;
        let after = fingerprint_of(&game, &settings, Tab::Graphics);
        assert!(after.contains("row: VSync | < On >\n"));
        assert_ne!(before, after);
        // The row with a hotkey's key waiting differs from the one that doesn't.
        let status = (String::new(), true);
        let waiting = fingerprint(&game, &settings, &status, &None, Tab::Hotkeys, &tabs(&game), 0, true);
        let idle = fingerprint(&game, &settings, &status, &None, Tab::Hotkeys, &tabs(&game), 0, false);
        assert!(waiting.contains(HOTKEY_WAITING) && !idle.contains(HOTKEY_WAITING));
    }
}
