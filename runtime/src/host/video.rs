//! The window, through SDL3, which is loaded when the game starts. Without it
//! the game still runs, with no window, for tests.

use crate::cpu::Cpu;
use crate::host::gamepad;
use crate::host::gl::{self, Cover, Gl};
use crate::sys;
use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_void, CString};
use std::time::{Duration, Instant};

mod dialog;
mod menu_art;
pub mod controls;
pub mod menu;
pub mod options;

const INIT_VIDEO: u32 = 0x20;
const INIT_GAMEPAD: u32 = 0x2000;
const WINDOW_FULLSCREEN: u64 = 0x1;
const WINDOW_OPENGL: u64 = 0x2;
const WINDOW_RESIZABLE: u64 = 0x20;
const GL_CONTEXT_MAJOR_VERSION: c_int = 17;
const GL_CONTEXT_MINOR_VERSION: c_int = 18;
const GL_CONTEXT_PROFILE_MASK: c_int = 20;
const GL_CONTEXT_PROFILE_CORE: c_int = 1;
/// Where an SDL_Surface keeps its pixels.
const SURFACE_PIXELS: usize = 24;
const LOGICAL_LETTERBOX: c_int = 2;
const PIXELFORMAT_RGB565: u32 = 0x1515_1002;
const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
const PIXELFORMAT_XRGB8888: u32 = 0x1616_1804;
const ICON_SIZE: c_int = 64;
const TEXTUREACCESS_STREAMING: c_int = 1;
const EVENT_QUIT: u32 = 0x100;
const EVENT_KEY_DOWN: u32 = 0x300;
const EVENT_KEY_UP: u32 = 0x301;
const EVENT_MOUSE_MOTION: u32 = 0x400;
const EVENT_MOUSE_BUTTON_DOWN: u32 = 0x401;
const EVENT_MOUSE_BUTTON_UP: u32 = 0x402;
const EVENT_MOUSE_WHEEL: u32 = 0x403;
const EVENT_GAMEPAD_AXIS: u32 = 0x650;
const EVENT_GAMEPAD_BUTTON_DOWN: u32 = 0x651;
const EVENT_GAMEPAD_BUTTON_UP: u32 = 0x652;
const EVENT_GAMEPAD_ADDED: u32 = 0x653;
const EVENT_GAMEPAD_REMOVED: u32 = 0x654;
const WINDOW_SCALE: c_int = 2;
const WIDTH: c_int = crate::host::GAME_WIDTH as c_int;
const HEIGHT: c_int = crate::host::GAME_HEIGHT as c_int;
/// Longer than a frame at 30 a second, so a game that flips is shown only at its flips.
const NOT_FLIPPING: Duration = Duration::from_millis(50);
/// How often a game that draws to the front buffer without flipping is shown.
const REFRESH: Duration = Duration::from_micros(16_667);
/// A level that hasn't drawn for this long isn't shown any more: a menu, the map or a film is.
const LEVEL_STILL: Duration = Duration::from_millis(500);

/// Times the frames of a game that draws straight to the screen, for the frame counter.
/// Nothing announces such a frame, and the window is refreshed about 60 times a second
/// whatever the game does, so a level at 30 showed as 58 (user, 2026-12-23).
struct LevelFrames {
    /// The game's own count of them, and when it last changed.
    count: u64,
    changed: Instant,
}

impl LevelFrames {
    /// How many frames to add to the counter, and how long each took. `refreshed` is the time
    /// since the last refresh when the window is due for one: without a level those are counted.
    fn times(&mut self, count: u64, now: Instant, refreshed: Option<Duration>) -> Option<(u32, Duration)> {
        let since = now.duration_since(self.changed);
        if count == self.count {
            return refreshed.filter(|_| since >= LEVEL_STILL).map(|time| (1, time));
        }
        // The count starts again with each level.
        let drawn = count.checked_sub(self.count).map_or(1, |drawn| drawn.clamp(1, recomp_hud::FRAMES as u64)) as u32;
        (self.count, self.changed) = (count, now);
        // The first frame after a menu or a film took no longer than the others.
        (since < LEVEL_STILL).then(|| (drawn, since / drawn))
    }
}
/// The refresh assumed when the display doesn't say, or there's no window.
pub const DEFAULT_REFRESH: Duration = REFRESH;
const MK_LBUTTON: u32 = 1;
const MK_RBUTTON: u32 = 2;
const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_CHAR: u32 = 0x102;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
const BLEND_NONE: u32 = 0;
const BLEND_ALPHA: u32 = 1;
const MESSAGEBOX_ERROR: u32 = 0x10;

/// An SDL_Event is a union of at most 128 bytes.
#[repr(C, align(8))]
pub(crate) struct Event(pub(crate) [u8; 128]);

impl Event {
    pub(crate) fn u32_at(&self, at: usize) -> u32 {
        u32::from_le_bytes(self.0[at..at + 4].try_into().unwrap())
    }
    pub(crate) fn f32_at(&self, at: usize) -> f32 {
        f32::from_bits(self.u32_at(at))
    }
    fn set_f32(&mut self, at: usize, value: f32) {
        self.0[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
}

/// The window drawn with OpenGL, which Glide then draws with too. Pictures
/// reach the window as textures, and the frame counter and the dialog are
/// drawn by SDL into a surface that goes over them.
struct GlScreen {
    gl: &'static Gl,
    cover: Cover,
    /// For pictures that come as pixels: DirectDraw's, or the rasterizer's.
    frame: u32,
    /// The surface's pixels on the card.
    overlay: u32,
    /// 640x480, drawn to through `Video::renderer`.
    surface: Pointer,
    /// The texture last shown, which the dialog dims.
    shown: u32,
    /// Whether the surface went over it.
    overlay_shown: bool,
    /// The overlay's pixels (`Video::hud`) on the card.
    hud_texture: u32,
    /// Whether the overlay goes over the picture.
    hud_shown: bool,
    swap: unsafe extern "C" fn(Pointer) -> bool,
    size: unsafe extern "C" fn(Pointer, *mut c_int, *mut c_int) -> bool,
    size_in_pixels: unsafe extern "C" fn(Pointer, *mut c_int, *mut c_int) -> bool,
    flush: unsafe extern "C" fn(Pointer) -> bool,
}

/// What to put in the window.
enum Picture {
    /// A texture, with the game's top row first.
    Texture(u32),
    /// Pixels: their size, OpenGL format and type.
    Pixels(*const c_void, c_int, c_int, u32, u32),
    /// What was shown last.
    Last,
}

impl GlScreen {
    /// Makes the window's OpenGL context and what drawing to it needs. None,
    /// with the reason printed, if this machine's OpenGL won't do. Software
    /// OpenGL is turned down unless `forced`, since the rasterizer is faster.
    unsafe fn open(library: Pointer, window: Pointer, forced: bool) -> Option<(GlScreen, Pointer, bool)> {
        let create_context: unsafe extern "C" fn(Pointer) -> Pointer = symbol(library, "SDL_GL_CreateContext");
        let destroy_context: unsafe extern "C" fn(Pointer) -> bool = symbol(library, "SDL_GL_DestroyContext");
        let address: unsafe extern "C" fn(*const c_char) -> Pointer = symbol(library, "SDL_GL_GetProcAddress");
        let set_interval: unsafe extern "C" fn(c_int) -> bool = symbol(library, "SDL_GL_SetSwapInterval");
        let create_surface: unsafe extern "C" fn(c_int, c_int, u32) -> Pointer = symbol(library, "SDL_CreateSurface");
        let software_renderer: unsafe extern "C" fn(Pointer) -> Pointer = symbol(library, "SDL_CreateSoftwareRenderer");
        let context = create_context(window);
        // The OpenGL driver may have put in its own fault handlers.
        crate::sys::catch_faults();
        if context.is_null() {
            println!("no OpenGL 3.3 here, so the processor draws");
            return None;
        }
        let made = (|| {
            let gl = Gl::load(address)?;
            // Anti-aliasing's functions, from the same context (none: it stays off).
            recomp_msaa::load(address);
            let (renderer, version) = (gl.string(gl::RENDERER), gl.string(gl::VERSION));
            if !forced && gl::is_software(&renderer) {
                println!("OpenGL here is software ({renderer}), so the processor draws");
                return None;
            }
            println!("OpenGL {version} on {renderer}");
            let cover = match Cover::new(&gl) {
                Ok(cover) => cover,
                Err(problem) => {
                    println!("OpenGL can't be used, so the processor draws: {problem}");
                    return None;
                }
            };
            let surface = create_surface(WIDTH, HEIGHT, PIXELFORMAT_RGBA32);
            let renderer = if surface.is_null() { surface } else { software_renderer(surface) };
            if renderer.is_null() {
                return None;
            }
            let (frame, overlay, hud_texture) = (gl.texture(gl::LINEAR), gl.texture(gl::NEAREST), gl.texture(gl::NEAREST));
            let screen = GlScreen {
                gl: Box::leak(Box::new(gl)),
                cover,
                frame,
                overlay,
                surface,
                shown: 0,
                overlay_shown: false,
                hud_texture,
                hud_shown: false,
                swap: symbol(library, "SDL_GL_SwapWindow"),
                size: symbol(library, "SDL_GetWindowSize"),
                size_in_pixels: symbol(library, "SDL_GetWindowSizeInPixels"),
                flush: symbol(library, "SDL_FlushRenderer"),
            };
            Some((screen, renderer))
        })();
        let Some((screen, renderer)) = made else {
            destroy_context(context);
            return None;
        };
        let vsync = if std::env::var_os("RECOMP_NO_VSYNC").is_none() {
            // Not adaptive vsync (-1), which shows a late frame at once and
            // so tears it; the launcher's VSync row is the way out of
            // waiting for the refresh.
            set_interval(1)
        } else {
            set_interval(0);
            false
        };
        Some((screen, renderer, vsync))
    }

    /// The window's size in pixels or in points, which differ where the display is scaled.
    fn window_size(&self, window: Pointer, in_pixels: bool) -> (c_int, c_int) {
        let (mut width, mut height) = (0, 0);
        unsafe { (if in_pixels { self.size_in_pixels } else { self.size })(window, &mut width, &mut height) };
        (width, height)
    }
}

/// Where the game's 640x480 is in a picture: its size, and the game's
/// columns in it, their first and how many, all in the picture's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Columns {
    picture: (c_int, c_int),
    first: c_int,
    count: c_int,
}

impl Columns {
    /// The game's own picture, before Glide opens.
    const GAME: Columns = Columns { picture: (WIDTH, HEIGHT), first: 0, count: WIDTH };

    /// A window position in the picture's area `area` as a game position.
    fn to_game(&self, area: (c_int, c_int, c_int, c_int), x: f32, y: f32) -> (f32, f32) {
        let (left, top, width, height) = area;
        let across = self.picture.0 as f32 / width as f32;
        (((x - left as f32) * across - self.first as f32) * WIDTH as f32 / self.count as f32, (y - top as f32) * HEIGHT as f32 / height as f32)
    }

    /// A movement in window pixels as one in game pixels.
    fn moved(&self, area: (c_int, c_int, c_int, c_int), dx: f32, dy: f32) -> (f32, f32) {
        let (_, _, width, height) = area;
        (dx * self.picture.0 as f32 / width as f32 * WIDTH as f32 / self.count as f32, dy * HEIGHT as f32 / height as f32)
    }

    /// A game position as a window position.
    fn to_window(&self, area: (c_int, c_int, c_int, c_int), x: f32, y: f32) -> (f32, f32) {
        let (left, top, width, height) = area;
        let in_picture = self.first as f32 + x * self.count as f32 / WIDTH as f32;
        (left as f32 + in_picture * width as f32 / self.picture.0 as f32, top as f32 + y * height as f32 / HEIGHT as f32)
    }

    /// Where to put the whole picture so that the game's columns alone fill the
    /// largest 4:3 area of a window this size (user, 2026-12-14: "do it like in
    /// fakk 2 where we scale the menu to fit the height"): the picture's area,
    /// reaching past that box on both sides, and the box. Frames whose sides are
    /// black anyway (a menu, a briefing) are shown this way, so a menu fills the
    /// display's height whatever shape the 3D has.
    fn middle_filling(&self, window: (c_int, c_int)) -> ((c_int, c_int, c_int, c_int), (c_int, c_int, c_int, c_int)) {
        let shown = gl::letterbox(window, (self.count, self.picture.1));
        let (x, y, width, height) = shown;
        let left = (self.first as i64 * width as i64 / self.count as i64) as c_int;
        let whole = (self.picture.0 as i64 * width as i64 / self.count as i64) as c_int;
        ((x - left, y, whole, height), shown)
    }

    /// Where the whole picture goes in a window of this many pixels. As large as its shape
    /// fits, and for a frame with black sides (`middle_only`) so that its game columns fill the
    /// largest 4:3 area. With `one_to_one` (the launcher's *Scaling*) each of its pixels is one
    /// of the window's, in the middle, while the whole picture fits.
    fn placed(&self, window: (c_int, c_int), middle_only: bool, one_to_one: bool) -> (c_int, c_int, c_int, c_int) {
        let (width, height) = self.picture;
        if one_to_one && width <= window.0 && height <= window.1 {
            ((window.0 - width) / 2, (window.1 - height) / 2, width, height)
        } else if middle_only && self.first > 0 {
            self.middle_filling(window).0
        } else {
            gl::letterbox(window, self.picture)
        }
    }

    /// The part of the picture's area that holds the game's columns.
    fn middle(&self, area: (c_int, c_int, c_int, c_int)) -> (c_int, c_int, c_int, c_int) {
        let (x, y, width, height) = area;
        if self.first == 0 && self.count == self.picture.0 {
            return area;
        }
        let left = (width as i64 * self.first as i64 / self.picture.0 as i64) as c_int;
        let inner = (width as i64 * self.count as i64 / self.picture.0 as i64) as c_int;
        (x + left, y, inner, height)
    }
}

/// An area of a window in pixels as one in points, which the mouse's events count in. `pixels`
/// and `points` are the window's size in each.
fn in_points(area: (c_int, c_int, c_int, c_int), pixels: (c_int, c_int), points: (c_int, c_int)) -> (c_int, c_int, c_int, c_int) {
    let scaled = |value: c_int, pixels: c_int, points: c_int| (value as f64 * points as f64 / pixels.max(1) as f64).round() as c_int;
    let across = |value| scaled(value, pixels.0, points.0);
    let down = |value| scaled(value, pixels.1, points.1);
    (across(area.0), down(area.1), across(area.2).max(1), down(area.3).max(1))
}

/// The window's size for a picture of this shape: `WINDOW_SCALE` times the game's height,
/// made smaller, keeping its shape, where the display is narrower than that.
fn window_size(shape: f64, display: Option<(c_int, c_int)>) -> (c_int, c_int) {
    let height = HEIGHT * WINDOW_SCALE;
    let width = (height as f64 * shape / 2.0).round() as c_int * 2;
    match display {
        Some((display_width, _)) if display_width > 0 && width > display_width * 9 / 10 => {
            let fitted = display_width * 9 / 10;
            (fitted, (fitted as i64 * height as i64 / width as i64) as c_int)
        }
        _ => (width, height),
    }
}


type Pointer = *mut c_void;

pub(crate) unsafe fn symbol<T: Copy>(library: Pointer, name: &str) -> T {
    let found = sys::symbol(library, name);
    assert!(!found.is_null(), "this SDL3 has no {name}");
    std::mem::transmute_copy(&found)
}

/// How long a note from `host::show_note` stays on screen.
const NOTE_TIME: std::time::Duration = std::time::Duration::from_secs(3);

pub struct Video {
    window: Pointer,
    /// Draws to the window, or with OpenGL to the surface that goes over the picture.
    renderer: Pointer,
    texture: Pointer,
    gl: Option<GlScreen>,
    last_present: Instant,
    /// The last frame shown: whether it was Glide's, and its swap or flip count.
    shown_frame: Option<(bool, u64)>,
    stats: bool,
    /// A short line over the game and when it began (`host::show_note`).
    note: Option<(String, Instant)>,
    frame_times: VecDeque<f32>,
    level_frames: LevelFrames,
    /// The frame counter and notes, drawn by the `recomp-hud` crate.
    hud: Option<recomp_hud::Hud>,
    fullscreen: bool,
    /// The picture's width in game pixels: 640 until Glide opens, then the
    /// canvas `host::aspect` settled (`use_canvas`), with the game's 640
    /// columns in its middle. The window's renderer, without OpenGL, shows it
    /// at this size.
    canvas: c_int,
    /// Without OpenGL: the height SDL is told for that width, so that the picture gets its
    /// shape: 480, but for the canvas's even width.
    logical_height: c_int,
    /// With OpenGL: the picture's own size and the game's columns in it
    /// (2560x1440 at 16:9, the columns from 320, 1920 of them).
    columns: Columns,
    /// Whether the frame shown has black sides (Glide's `front_is_middle_only`):
    /// then its game columns alone fill the window's 4:3 area (`Columns::middle_filling`).
    middle_only: bool,
    /// Whether the picture is shown 1:1 instead of as large as fits (the launcher's *Scaling*).
    one_to_one: bool,
    set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool,
    /// Whether presenting waits for the display's refresh.
    vsync: bool,
    set_swap_interval: unsafe extern "C" fn(c_int) -> bool,
    set_render_vsync: unsafe extern "C" fn(Pointer, c_int) -> bool,
    display_for_window: unsafe extern "C" fn(Pointer) -> u32,
    display_mode: unsafe extern "C" fn(u32) -> *const DisplayMode,
    /// Mouse buttons held, as SDL numbers them, one bit each.
    buttons: u32,
    /// True while the game holds the cursor in place during a drag, so the
    /// pointer follows the mouse's movement rather than its position.
    relative: bool,
    /// True while a DOS program's mouse handler is installed: the window
    /// holds the mouse and the pointer follows its movement throughout,
    /// because the program draws its own pointer from the movement alone.
    captured: bool,
    /// Movement below a game pixel, kept for the next event.
    remainder: (f32, f32),
    set_relative: unsafe extern "C" fn(Pointer, bool) -> bool,
    to_window: unsafe extern "C" fn(Pointer, f32, f32, *mut f32, *mut f32) -> bool,
    warp_mouse: unsafe extern "C" fn(Pointer, f32, f32),
    create_texture: unsafe extern "C" fn(Pointer, u32, c_int, c_int, c_int) -> Pointer,
    update_texture: unsafe extern "C" fn(Pointer, *const c_void, *const c_void, c_int) -> bool,
    destroy_texture: unsafe extern "C" fn(Pointer),
    set_texture_blend: unsafe extern "C" fn(Pointer, u32) -> bool,
    render_clear: unsafe extern "C" fn(Pointer) -> bool,
    render_texture: unsafe extern "C" fn(Pointer, Pointer, *const c_void, *const c_void) -> bool,
    render_present: unsafe extern "C" fn(Pointer) -> bool,
    poll_event: unsafe extern "C" fn(*mut Event) -> bool,
    convert_coordinates: unsafe extern "C" fn(Pointer, *mut Event) -> bool,
    set_fullscreen: unsafe extern "C" fn(Pointer, bool) -> bool,
    open_gamepad: unsafe extern "C" fn(u32) -> Pointer,
    set_blend: unsafe extern "C" fn(Pointer, u32) -> bool,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    draw_line: unsafe extern "C" fn(Pointer, f32, f32, f32, f32) -> bool,
    debug_text: unsafe extern "C" fn(Pointer, f32, f32, *const c_char) -> bool,
    set_scale: unsafe extern "C" fn(Pointer, f32, f32) -> bool,
    show_cursor: unsafe extern "C" fn() -> bool,
    hide_cursor: unsafe extern "C" fn() -> bool,
}

impl Video {
    /// Opens the window, or returns None if SDL3 isn't there or has no display.
    pub fn open(title: &str, icon: &'static [u8]) -> Option<Video> {
        if std::env::var_os("RECOMP_HEADLESS").is_some() {
            return None;
        }
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
            let create_window: unsafe extern "C" fn(*const c_char, c_int, c_int, u64) -> Pointer = symbol(library, "SDL_CreateWindow");
            let create_renderer: unsafe extern "C" fn(Pointer, *const c_char) -> Pointer = symbol(library, "SDL_CreateRenderer");
            let set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool = symbol(library, "SDL_SetRenderLogicalPresentation");
            let create_texture: unsafe extern "C" fn(Pointer, u32, c_int, c_int, c_int) -> Pointer = symbol(library, "SDL_CreateTexture");
            let hide_cursor: unsafe extern "C" fn() -> bool = symbol(library, "SDL_HideCursor");
            if !init(INIT_VIDEO) {
                return None;
            }
            init(INIT_GAMEPAD); // The game runs without one.
            // The picture's shape is settled now, with the display's for *Auto*
            // (`host::aspect`); headless runs never get here and stay 4:3.
            let primary: unsafe extern "C" fn() -> u32 = symbol(library, "SDL_GetPrimaryDisplay");
            let current_mode: unsafe extern "C" fn(u32) -> *const DisplayMode = symbol(library, "SDL_GetCurrentDisplayMode");
            let display = current_mode(primary()).as_ref().map(|mode| (mode.width, mode.height));
            let canvas = crate::host::aspect::settle(display);
            let chosen = crate::host::aspect::NAMES[crate::host::aspect::chosen()];
            println!("aspect {chosen}: canvas {canvas}x480 for Glide, display {display:?}");
            // The window has the canvas's shape from the start, twice the game's
            // size, smaller where the display is narrower than that.
            let (window_width, window_height) = window_size(crate::host::aspect::canvas_shape(), display);
            let name = CString::new(title).unwrap();
            // The window is drawn with OpenGL, so that Glide can draw on the
            // graphics card, unless the player chose the processor with
            // `RECOMP_GLIDE=cpu` or OpenGL 3.3 isn't to be had. `gpu` takes
            // software OpenGL too, for tests.
            let choice = std::env::var("RECOMP_GLIDE").unwrap_or_default();
            let mut window = std::ptr::null_mut();
            let mut screen = None;
            // The launcher, or --fullscreen, can ask for fullscreen. The window is made that
            // way: switched afterwards, it shows as a window, off to one side, until the
            // game first reads its events (Incubation; user, 2026-12-04).
            let fullscreen = std::env::var_os("RECOMP_FULLSCREEN").is_some_and(|value| value == "1");
            let flags = WINDOW_RESIZABLE | if fullscreen { WINDOW_FULLSCREEN } else { 0 };
            if choice != "cpu" {
                let set_attribute: unsafe extern "C" fn(c_int, c_int) -> bool = symbol(library, "SDL_GL_SetAttribute");
                let destroy_window: unsafe extern "C" fn(Pointer) = symbol(library, "SDL_DestroyWindow");
                set_attribute(GL_CONTEXT_MAJOR_VERSION, 3);
                set_attribute(GL_CONTEXT_MINOR_VERSION, 3);
                set_attribute(GL_CONTEXT_PROFILE_MASK, GL_CONTEXT_PROFILE_CORE);
                window = create_window(name.as_ptr(), window_width, window_height, flags | WINDOW_OPENGL);
                if !window.is_null() {
                    screen = GlScreen::open(library, window, choice == "gpu");
                    if screen.is_none() {
                        destroy_window(window);
                        window = std::ptr::null_mut();
                    }
                }
            }
            if window.is_null() {
                window = create_window(name.as_ptr(), window_width, window_height, flags);
            }
            if window.is_null() {
                return None;
            }
            if icon.len() == ICON_SIZE as usize * ICON_SIZE as usize * 4 {
                let create_surface: unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> Pointer = symbol(library, "SDL_CreateSurfaceFrom");
                let set_icon: unsafe extern "C" fn(Pointer, Pointer) -> bool = symbol(library, "SDL_SetWindowIcon");
                let surface = create_surface(ICON_SIZE, ICON_SIZE, PIXELFORMAT_RGBA32, icon.as_ptr(), ICON_SIZE * 4);
                if !surface.is_null() {
                    set_icon(window, surface);
                }
            }
            // Frames are shown at a refresh, so none is torn, and each stays
            // on screen for whole refreshes. `ddraw::wait_for_refresh` paces them.
            let (gl, renderer, texture, vsync) = match screen {
                Some((screen, renderer, vsync)) => (Some(screen), renderer, std::ptr::null_mut(), vsync),
                None => {
                    let renderer = create_renderer(window, std::ptr::null());
                    if renderer.is_null() {
                        return None;
                    }
                    let set_vsync: unsafe extern "C" fn(Pointer, c_int) -> bool = symbol(library, "SDL_SetRenderVSync");
                    let vsync = std::env::var_os("RECOMP_NO_VSYNC").is_none() && set_vsync(renderer, 1);
                    set_logical(renderer, WIDTH, HEIGHT, LOGICAL_LETTERBOX);
                    let texture = create_texture(renderer, PIXELFORMAT_RGB565, TEXTUREACCESS_STREAMING, WIDTH, HEIGHT);
                    (None, renderer, texture, vsync)
                }
            };
            hide_cursor();
            let set_fullscreen: unsafe extern "C" fn(Pointer, bool) -> bool = symbol(library, "SDL_SetWindowFullscreen");
            if fullscreen {
                // Wait until the system has made it so.
                let sync: unsafe extern "C" fn(Pointer) -> bool = symbol(library, "SDL_SyncWindow");
                sync(window);
            }
            let mut video = Video {
                window,
                renderer,
                texture,
                gl,
                last_present: Instant::now(),
                shown_frame: None,
                stats: false,
                note: None,
                frame_times: VecDeque::with_capacity(recomp_hud::FRAMES),
                level_frames: LevelFrames { count: 0, changed: Instant::now() },
                hud: recomp_hud::Hud::load(library, sys::symbol),
                fullscreen,
                canvas: WIDTH,
                logical_height: HEIGHT,
                columns: Columns::GAME,
                middle_only: false,
                one_to_one: std::env::var_os("RECOMP_SCALING").is_some_and(|value| value == "1:1"),
                set_logical,
                vsync,
                set_swap_interval: symbol(library, "SDL_GL_SetSwapInterval"),
                set_render_vsync: symbol(library, "SDL_SetRenderVSync"),
                display_for_window: symbol(library, "SDL_GetDisplayForWindow"),
                display_mode: symbol(library, "SDL_GetCurrentDisplayMode"),
                buttons: 0,
                relative: false,
                captured: false,
                remainder: (0.0, 0.0),
                set_relative: symbol(library, "SDL_SetWindowRelativeMouseMode"),
                to_window: symbol(library, "SDL_RenderCoordinatesToWindow"),
                warp_mouse: symbol(library, "SDL_WarpMouseInWindow"),
                create_texture,
                update_texture: symbol(library, "SDL_UpdateTexture"),
                destroy_texture: symbol(library, "SDL_DestroyTexture"),
                set_texture_blend: symbol(library, "SDL_SetTextureBlendMode"),
                render_clear: symbol(library, "SDL_RenderClear"),
                render_texture: symbol(library, "SDL_RenderTexture"),
                render_present: symbol(library, "SDL_RenderPresent"),
                poll_event: symbol(library, "SDL_PollEvent"),
                convert_coordinates: symbol(library, "SDL_ConvertEventToRenderCoordinates"),
                set_fullscreen,
                open_gamepad: symbol(library, "SDL_OpenGamepad"),
                set_blend: symbol(library, "SDL_SetRenderDrawBlendMode"),
                set_color: symbol(library, "SDL_SetRenderDrawColor"),
                fill_rect: symbol(library, "SDL_RenderFillRect"),
                draw_line: symbol(library, "SDL_RenderLine"),
                debug_text: symbol(library, "SDL_RenderDebugText"),
                set_scale: symbol(library, "SDL_SetRenderScale"),
                show_cursor: symbol(library, "SDL_ShowCursor"),
                hide_cursor: symbol(library, "SDL_HideCursor"),
            };
            if fullscreen {
                // With OpenGL on Wayland the buffer being drawn to can still have the size the
                // window was made with while the window already reports the screen's: the next
                // swap brings the new one. A first picture shown with that buffer is placed for
                // the screen in the old size and stretched (Incubation's opening logo; user,
                // 2026-12-04). So two black pictures go first.
                for _ in 0..2 {
                    video.present_gl(Picture::Last, false);
                }
            }
            Some(video)
        }
    }
}

/// Frame rate and a graph of recent frames, over the picture: each column is a
/// frame, as tall as it took. The lines mark 60 and 30 frames a second.
/// The start of SDL_DisplayMode, up to the refresh rate.
#[repr(C)]
pub struct DisplayMode {
    display: u32,
    format: u32,
    width: c_int,
    height: c_int,
    pixel_density: f32,
    refresh_rate: f32,
}

impl DisplayMode {
    /// The display's width and height in pixels.
    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }
}

impl Video {
    /// How long the display's refresh takes, where the window is now.
    pub fn refresh(&self) -> Duration {
        const SLOWEST: f32 = 24.0;
        let mode = unsafe { (self.display_mode)((self.display_for_window)(self.window)) };
        match unsafe { mode.as_ref() } {
            Some(mode) if mode.refresh_rate >= SLOWEST => Duration::from_secs_f32(1.0 / mode.refresh_rate),
            _ => DEFAULT_REFRESH,
        }
    }

    pub fn vsync(&self) -> bool {
        self.vsync
    }

    /// Turns waiting for the display's refresh on or off while the game runs.
    /// Returns whether it's on now: a driver can refuse either.
    fn set_vsync(&mut self, wanted: bool) -> bool {
        let done = unsafe {
            match self.gl {
                Some(_) => (self.set_swap_interval)(wanted as c_int),
                None => (self.set_render_vsync)(self.renderer, wanted as c_int),
            }
        };
        if done {
            self.vsync = wanted;
        }
        self.vsync
    }

    /// OpenGL, when the window is drawn with it.
    pub fn gl(&self) -> Option<&'static Gl> {
        self.gl.as_ref().map(|screen| screen.gl)
    }

    /// Where the picture goes in the window, in its points or pixels (`Columns::placed`).
    fn placed(&self, screen: &GlScreen, in_pixels: bool) -> (c_int, c_int, c_int, c_int) {
        let pixels = screen.window_size(self.window, true);
        let area = self.columns.placed(pixels, self.middle_only, self.one_to_one);
        if in_pixels { area } else { in_points(area, pixels, screen.window_size(self.window, false)) }
    }

    /// Turns a mouse event's window position into the game's.
    /// On a canvas wider than 640, the game's columns start `margin` in, so
    /// that the game still gets 0 to 639 where its picture is.
    fn convert(&self, event: &mut Event) {
        let kind = event.u32_at(0);
        let mouse = matches!(kind, EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN | EVENT_MOUSE_BUTTON_UP);
        let margin = ((self.canvas - WIDTH) / 2) as f32;
        let Some(screen) = self.gl.as_ref() else {
            unsafe { (self.convert_coordinates)(self.renderer, event) };
            if mouse {
                event.set_f32(28, event.f32_at(28) - margin);
                event.set_f32(32, event.f32_at(32) * HEIGHT as f32 / self.logical_height as f32);
            }
            return;
        };
        if !mouse {
            return;
        }
        let area = self.placed(screen, false);
        let (x, y) = self.columns.to_game(area, event.f32_at(28), event.f32_at(32));
        event.set_f32(28, x);
        event.set_f32(32, y);
        if kind == EVENT_MOUSE_MOTION {
            let (dx, dy) = self.columns.moved(area, event.f32_at(36), event.f32_at(40));
            event.set_f32(36, dx);
            event.set_f32(40, dy);
        }
    }

    /// Where a game position is in the window.
    fn game_to_window(&self, x: f32, y: f32) -> (f32, f32) {
        let Some(screen) = self.gl.as_ref() else {
            let x = x + ((self.canvas - WIDTH) / 2) as f32;
            let y = y * self.logical_height as f32 / HEIGHT as f32;
            let (mut window_x, mut window_y) = (0.0, 0.0);
            unsafe { (self.to_window)(self.renderer, x, y, &mut window_x, &mut window_y) };
            return (window_x, window_y);
        };
        self.columns.to_window(self.placed(screen, false), x, y)
    }

    /// Empties the surface that goes over the picture, for new drawing.
    fn clear_overlay(&self) {
        unsafe {
            (self.set_color)(self.renderer, 0, 0, 0, 0);
            (self.render_clear)(self.renderer);
        }
    }

    /// Puts a picture in the window with OpenGL, where `placed` says, and over
    /// it what was drawn to the surface since `clear_overlay`.
    fn present_gl(&mut self, picture: Picture, overlay: bool) {
        self.draw_gl(picture, overlay);
        if let Some(screen) = self.gl.as_ref() {
            unsafe { (screen.swap)(self.window) };
        }
    }

    /// What the window shows, as RGB with the top row first, for a script's
    /// `window` step. Only with OpenGL: it's drawn again and read back.
    pub fn window_picture(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let overlay = self.gl.as_ref()?.overlay_shown;
        self.draw_gl(Picture::Last, overlay);
        let screen = self.gl.as_ref()?;
        let (mut width, mut height) = (0, 0);
        let mut pixels;
        unsafe {
            (screen.size_in_pixels)(self.window, &mut width, &mut height);
            pixels = vec![0u8; (width * height * 3) as usize];
            (screen.gl.pixel_store)(gl::PACK_ALIGNMENT, 1);
            (screen.gl.read_pixels)(0, 0, width, height, gl::RGB, gl::UNSIGNED_BYTE, pixels.as_mut_ptr() as *mut c_void);
        }
        // The window's rows come bottom first.
        let rows: Vec<u8> = pixels.chunks((width * 3) as usize).rev().flatten().copied().collect();
        Some((width as u32, height as u32, rows))
    }

    fn draw_gl(&mut self, picture: Picture, overlay: bool) {
        let Some(placed) = self.gl.as_ref().map(|screen| self.placed(screen, true)) else { return };
        let Some(screen) = self.gl.as_mut() else { return };
        let gl = screen.gl;
        screen.overlay_shown = overlay;
        unsafe {
            match picture {
                Picture::Texture(texture) => screen.shown = texture,
                Picture::Pixels(pixels, width, height, format, kind) => {
                    (gl.bind_texture)(gl::TEXTURE_2D, screen.frame);
                    (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGB8 as i32, width, height, 0, format, kind, pixels);
                    screen.shown = screen.frame;
                }
                Picture::Last => {}
            }
            let (mut width, mut height) = (0, 0);
            (screen.size_in_pixels)(self.window, &mut width, &mut height);
            let window_height = height;
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, 0);
            (gl.viewport)(0, 0, width, height);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.disable)(gl::BLEND);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.clear_color)(0.0, 0.0, 0.0, 1.0);
            (gl.clear)(gl::COLOR_BUFFER_BIT);
            // A menu's picture reaches past its 4:3 box, with black beside the
            // game's columns there (Glide's `clear_margins`), or past the window.
            let area = placed;
            let (x, y, width, height) = area;
            (gl.viewport)(x, y, width, height);
            if screen.shown != 0 {
                screen.cover.draw(gl, screen.shown, true);
            }
            if overlay {
                // 640x480, over the game's own columns.
                let (x, y, width, height) = self.columns.middle(area);
                (gl.viewport)(x, y, width, height);
                (screen.flush)(self.renderer);
                let pixels = *((screen.surface as *const u8).add(SURFACE_PIXELS) as *const *const c_void);
                (gl.bind_texture)(gl::TEXTURE_2D, screen.overlay);
                (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, WIDTH, HEIGHT, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels);
                // SDL blended onto nothing, so the colours are already
                // multiplied by their alpha.
                (gl.enable)(gl::BLEND);
                (gl.blend_func)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                screen.cover.draw(gl, screen.overlay, true);
                (gl.disable)(gl::BLEND);
            }
            if let Some(pixels) = self.hud.as_ref().filter(|_| screen.hud_shown).and_then(|hud| hud.pixels()) {
                // Its own corner of the window, at the window's resolution.
                (gl.viewport)(0, window_height - pixels.height, pixels.width, pixels.height);
                (gl.bind_texture)(gl::TEXTURE_2D, screen.hud_texture);
                (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, pixels.width, pixels.height, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels.data);
                (gl.enable)(gl::BLEND);
                (gl.blend_func)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                screen.cover.draw(gl, screen.hud_texture, true);
                (gl.disable)(gl::BLEND);
            }
        }
    }

    /// When the last frame was put on screen.
    pub fn last_present(&self) -> Instant {
        self.last_present
    }

    pub fn record_frame(&mut self, milliseconds: f32) {
        recomp_hud::record_frame(&mut self.frame_times, milliseconds);
    }

    /// Shows a line for `NOTE_TIME`, as `host::show_note` asks.
    pub fn show_note(&mut self, text: &str) {
        self.note = Some((text.to_string(), Instant::now()));
    }

    /// Whether a note is still to be shown.
    fn note_showing(&self) -> bool {
        self.note.as_ref().is_some_and(|(_, since)| since.elapsed() < NOTE_TIME)
    }

    /// Draws the frame counter, when it's on, and the note, on `renderer`
    /// with `scale` pixels to a unit.
    fn draw_hud(&self, renderer: Pointer, scale: f32) {
        let Some(hud) = self.hud.as_ref() else { return };
        let note = self.note.as_ref().filter(|_| self.note_showing()).map(|(text, _)| text.as_str());
        hud.draw(renderer, scale, self.stats.then_some(&self.frame_times), note);
    }

    /// Makes the overlay's surface for this window's height and empties it,
    /// and gives its renderer and the pixels a unit. None without OpenGL (the
    /// window's own renderer draws the overlay then, a unit a pixel of the
    /// game's 640x480 picture) or if SDL won't make it.
    fn hud_for_gl(&mut self) -> Option<(Pointer, f32)> {
        let screen = self.gl.as_ref()?;
        let (mut width, mut height) = (0, 0);
        unsafe { (screen.size_in_pixels)(self.window, &mut width, &mut height) };
        let fit = self.hud.as_mut()?.fit(height)?;
        if fit.made {
            crate::runlog::line(&format!("overlay drawn at the window's resolution: {} pixels a unit, window {width}x{height}", fit.scale));
        }
        self.hud.as_ref()?.clear(fit.renderer);
        Some((fit.renderer, fit.scale))
    }
}

/// The game's `SetCursorPos`. Games that scroll or turn on a drag put the cursor
/// back each frame and read how far it went. Only the game's pointer moves, so
/// the next mouse event would report the real cursor, still far away, and the
/// view would jump. While a button is held, the pointer follows the mouse's
/// movement instead.
pub fn set_cursor(cpu: &mut Cpu, x: u32, y: u32) {
    cpu.host.pointer = (x.min(639), y.min(479));
    if let Some(video) = cpu.host.video.as_mut() {
        if video.buttons != 0 && !video.relative {
            video.relative = true;
            video.remainder = (0.0, 0.0);
            unsafe { (video.set_relative)(video.window, true) };
        }
    }
}

/// Holds the mouse in the window, for a DOS program that draws its own
/// pointer from the mouse's movement (see `dos::mouse_events`). Nothing
/// happens without a window.
pub fn capture_mouse(cpu: &mut Cpu) {
    if let Some(video) = cpu.host.video.as_mut() {
        if !video.captured {
            video.captured = true;
            video.relative = true;
            video.remainder = (0.0, 0.0);
            unsafe { (video.set_relative)(video.window, true) };
        }
    }
}

/// Whether the frame counter is on.
/// The number the frame counter shows, or would show if it were on. None without a window.
pub fn counted_fps(cpu: &Cpu) -> Option<u32> {
    cpu.host.video.as_ref().map(|video| recomp_hud::average_fps(&video.frame_times))
}

pub fn stats_shown(cpu: &Cpu) -> bool {
    cpu.host.video.as_ref().is_some_and(|video| video.stats)
}

/// Shows or hides the frame counter.
pub fn toggle_stats(cpu: &mut Cpu) {
    if let Some(video) = cpu.host.video.as_mut() {
        video.stats = !video.stats;
    }
}

impl Video {
    /// Replaces the 640x480 texture with one for Glide's larger picture.
    pub fn use_glide_size(&mut self, width: usize, height: usize) {
        unsafe {
            let texture = (self.create_texture)(self.renderer, PIXELFORMAT_XRGB8888, TEXTUREACCESS_STREAMING, width as c_int, height as c_int);
            if !texture.is_null() {
                self.texture = texture;
            }
        }
    }

    /// Back to the game's own 640x480 picture, 565 pixels: when Glide closes and
    /// the game's software renderer draws again.
    pub fn use_game_size(&mut self) {
        if self.gl.is_none() {
            unsafe {
                let texture = (self.create_texture)(self.renderer, PIXELFORMAT_RGB565, TEXTUREACCESS_STREAMING, WIDTH, HEIGHT);
                if !texture.is_null() {
                    self.texture = texture;
                }
            }
        }
        self.use_canvas(WIDTH as usize, (WIDTH as usize, HEIGHT as usize), 0, 4.0 / 3.0);
        // The next picture is new, whatever number the old one had.
        self.shown_frame = None;
    }

    /// From now on the picture is `canvas` game pixels wide, with the game's
    /// 640 columns in its middle: Glide's, when it opens (`host::aspect`).
    /// `picture` is its size in its own pixels and `margin` where the game's
    /// columns start in it; `shape` is its width over its height on the screen.
    pub fn use_canvas(&mut self, canvas: usize, picture: (usize, usize), margin: usize, shape: f64) {
        self.canvas = canvas as c_int;
        self.logical_height = (canvas as f64 / shape).round() as c_int;
        let picture = (picture.0 as c_int, picture.1 as c_int);
        self.columns = Columns { picture, first: margin as c_int, count: picture.0 - 2 * margin as c_int };
        if self.gl.is_none() {
            unsafe { (self.set_logical)(self.renderer, self.canvas, self.logical_height, LOGICAL_LETTERBOX) };
        }
    }
}

/// Shows an error to the player, in a box if SDL3 can, and always on the console.
pub fn show_error(title: &str, text: &str) {
    eprintln!("{text}");
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return;
        }
        let show: unsafe extern "C" fn(u32, *const c_char, *const c_char, Pointer) -> bool = symbol(library, "SDL_ShowSimpleMessageBox");
        let (title, text) = (CString::new(title).unwrap(), CString::new(text).unwrap());
        show(MESSAGEBOX_ERROR, title.as_ptr(), text.as_ptr(), std::ptr::null_mut());
    }
}

/// Asks the player a yes or no question over the game's window, for mods,
/// with the mouse, keys or a controller. See `dialog`. With no window, as in
/// scripted runs, the answer is the script's, yes unless an `answer:no` step
/// said otherwise.
pub fn ask(cpu: &mut Cpu, title: &str, text: &str, yes: &str, no: &str) -> bool {
    if cpu.host.video.is_none() || cpu.host.script.scripted {
        println!("question: {title} {}", if cpu.host.script.answer { yes } else { no });
        // A scripted run with a display shows the question once, so that a
        // `window` step can photograph it, and doesn't wait for an answer.
        if cpu.host.video.is_some() {
            dialog::show_once(cpu, title, text, yes, no);
        }
        return cpu.host.script.answer;
    }
    dialog::run(cpu, title, text, yes, no)
}

/// Shows a game's menu over its window and returns the command the player
/// picked, or `None` when they closed it. See `menu`. With no window there is
/// nothing to show. A scripted run with a display shows it once, for a picture,
/// and picks nothing: its `command` steps do that.
pub fn show_menu(cpu: &mut Cpu, title: &str, items: &[menu::Item]) -> Option<u32> {
    if cpu.host.video.is_none() {
        return None;
    }
    if cpu.host.script.scripted {
        menu::show_once(cpu, title, items);
        return None;
    }
    menu::run(cpu, title, items)
}

/// Windows virtual-key codes for the SDL keys the game cares about.
fn virtual_key(key: u32) -> Option<u32> {
    const SCANCODE_MASK: u32 = 0x4000_0000;
    Some(match key {
        97..=122 => key - 32,
        48..=57 | 13 | 27 | 8 | 9 | 32 => key,
        0x4000_004f => 0x27, // Right.
        0x4000_0050 => 0x25, // Left.
        0x4000_0051 => 0x28, // Down.
        0x4000_0052 => 0x26, // Up.
        0x4000_004a => 0x24, // Home.
        0x4000_004d => 0x23, // End.
        0x4000_004b => 0x21, // Page up.
        0x4000_004e => 0x22, // Page down.
        0x4000_0049 => 0x2d, // Insert.
        127 => 0x2e,         // Delete.
        0x4000_00e0 | 0x4000_00e4 => 0x11, // Ctrl.
        0x4000_00e1 | 0x4000_00e5 => 0x10, // Shift.
        0x4000_00e2 | 0x4000_00e6 => 0x12, // Alt.
        _ if key & SCANCODE_MASK != 0 && (0x3a..=0x45).contains(&(key & 0xff)) => 0x70 + (key & 0xff) - 0x3a,
        _ => return None,
    })
}

pub(crate) fn handle_event(cpu: &mut Cpu, event: &Event) {
    match event.u32_at(0) {
        EVENT_QUIT => super::closing::window(cpu),
        EVENT_MOUSE_MOTION => {
            // With *Modern* controls it turns the view.
            if cpu.host.timers.dos && super::modern::mouse_moved(cpu, event.f32_at(36), event.f32_at(40)) {
                return;
            }
            let video = cpu.host.video.as_mut().unwrap();
            let captured = video.captured;
            let mut past_edge = (0, 0);
            let (x, y) = if video.relative {
                // The game put the cursor back where the drag began: add the
                // travel to that, in game pixels.
                let (dx, dy) = (event.f32_at(36) + video.remainder.0, event.f32_at(40) + video.remainder.1);
                video.remainder = (dx.fract(), dy.fract());
                let (x, y) = cpu.host.pointer;
                let (wanted_x, wanted_y) = (x as i32 + dx.trunc() as i32, y as i32 + dy.trunc() as i32);
                let (first, last) = super::glide::pointer_columns(cpu);
                let (x, y) = (wanted_x.clamp(first, last), wanted_y.clamp(0, 479));
                past_edge = (wanted_x - x, wanted_y - y);
                (x as u32, y as u32)
            } else {
                (event.f32_at(28).clamp(0.0, 639.0) as u32, event.f32_at(32).clamp(0.0, 479.0) as u32)
            };
            // A DOS program's own pointer may sit elsewhere than this one,
            // since it moves by the mouse's movement alone: it gets all of the
            // movement, as from a real mouse, and stops at its own edges.
            if captured && past_edge != (0, 0) {
                super::dos::push_past_edge(cpu, past_edge.0, past_edge.1);
            }
            cpu.host.pointer = (x, y);
            cpu.host.post((WM_MOUSEMOVE, 0, (x & 0xffff) | (y << 16)));
        }
        kind @ (EVENT_MOUSE_BUTTON_DOWN | EVENT_MOUSE_BUTTON_UP) => {
            let down = kind == EVENT_MOUSE_BUTTON_DOWN;
            cpu.host.alt_alone &= !down;
            if cpu.host.timers.dos && super::modern::mouse_button(cpu, event.0[24], down) {
                return;
            }
            let (x, y) = cpu.host.pointer;
            let video = cpu.host.video.as_mut().unwrap();
            let bit = 1u32 << (event.0[24] & 31);
            video.buttons = if down { video.buttons | bit } else { video.buttons & !bit };
            if video.buttons == 0 && video.relative && !video.captured {
                // Hand the cursor back where the game's pointer is.
                video.relative = false;
                unsafe { (video.set_relative)(video.window, false) };
                let (window_x, window_y) = video.game_to_window(x as f32 + 0.5, y as f32 + 0.5);
                unsafe { (video.warp_mouse)(video.window, window_x, window_y) };
            }
            if cpu.host.timers.dos {
                let buttons = mouse_buttons(cpu);
                super::dos::mouse_button_state(cpu, buttons);
            }
            let position = (x & 0xffff) | (y << 16);
            match event.0[24] {
                1 => cpu.host.post((if down { WM_LBUTTONDOWN } else { WM_LBUTTONUP }, if down { MK_LBUTTON } else { 0 }, position)),
                3 => cpu.host.post((if down { WM_RBUTTONDOWN } else { WM_RBUTTONUP }, if down { MK_RBUTTON } else { 0 }, position)),
                _ => {}
            }
        }
        EVENT_MOUSE_WHEEL if cpu.host.timers.dos => super::modern::wheel(cpu, event.f32_at(28)),
        EVENT_GAMEPAD_ADDED => {
            if let Some(video) = cpu.host.video.as_ref() {
                unsafe { (video.open_gamepad)(event.u32_at(16)) };
            }
        }
        EVENT_GAMEPAD_REMOVED => gamepad::removed(cpu),
        EVENT_GAMEPAD_AXIS => {
            let value = i16::from_le_bytes([event.0[24], event.0[25]]);
            gamepad::set_axis(cpu, event.0[20], value as f32 / i16::MAX as f32);
        }
        kind @ (EVENT_GAMEPAD_BUTTON_DOWN | EVENT_GAMEPAD_BUTTON_UP) => {
            let down = kind == EVENT_GAMEPAD_BUTTON_DOWN;
            // A button the player made a hotkey does that and doesn't reach the game.
            if run_hotkey(cpu, crate::host::hotkeys::action(crate::host::hotkeys::pad(event.0[20])), down) {
                return;
            }
            gamepad::set_button(cpu, event.0[20], down);
        }
        kind @ (EVENT_KEY_DOWN | EVENT_KEY_UP) => {
            let key = event.u32_at(28);
            let down = kind == EVENT_KEY_DOWN;
            // A tap of Alt on its own opens the game's menu, as on Windows.
            // Alt with anything else, such as Alt+Tab, doesn't.
            const KEY_LEFT_ALT: u32 = 0x4000_00e2;
            const KEY_RIGHT_ALT: u32 = 0x4000_00e6;
            if key == KEY_LEFT_ALT || key == KEY_RIGHT_ALT {
                if down && event.0[37] == 0 {
                    cpu.host.alt_alone = true;
                } else if !down && std::mem::take(&mut cpu.host.alt_alone) {
                    cpu.host.menu_wanted = true;
                }
            } else if down {
                cpu.host.alt_alone = false;
            }
            // The port's own keys, as the launcher's "Hotkeys..." page set them.
            if run_hotkey(cpu, crate::host::hotkeys::action(key), down) {
                return;
            }
            cpu.host.input.key(event.u32_at(24), down);
            // A DOS program reads the keyboard itself, from its interrupt.
            if cpu.host.timers.dos && event.0[37] == 0 {
                if let Some(code) = super::dinput::code_of_scancode(event.u32_at(24)) {
                    super::controller::player_key(cpu, code, down);
                }
            }
            if let Some(code) = virtual_key(key) {
                cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, code, 0));
                // Windows sends a character for Enter, Backspace, Tab and Escape
                // too, and text fields such as a save's name wait for it.
                if down && ((32..127).contains(&key) || matches!(key, 8 | 9 | 13 | 27)) {
                    cpu.host.post((WM_CHAR, key, 0));
                }
            }
        }
        _ => {}
    }
}

/// Turns waiting for the display's refresh on or off, says which, and keeps the
/// choice for the next start. Scripted runs don't keep it, so one test run can't
/// change the next.
fn toggle_vsync(cpu: &mut Cpu) {
    use crate::host::hotkeys;
    let Some(video) = cpu.host.video.as_mut() else { return };
    let wanted = !video.vsync;
    let on = video.set_vsync(wanted);
    if on != wanted {
        crate::host::show_note(cpu, "VSync can't be changed here");
        return;
    }
    if !cpu.host.script.scripted {
        crate::host::launcher::save_setting(cpu.host.title, "vsync", if on { "1" } else { "0" });
    }
    let key = hotkeys::display_name(hotkeys::key(hotkeys::VSYNC));
    crate::host::show_note(cpu, &format!("VSync {} ({key})", if on { "on" } else { "off" }));
}

/// Steps the anti-aliasing of Glide on the graphics card to the next level (off, 2x, 4x, 8x, as
/// far as the card goes), says which, and keeps it as the launcher's *Anti-aliasing* row
/// (`msaa=`) for the next start. Scripted runs don't keep it.
fn step_anti_aliasing(cpu: &mut Cpu) {
    use crate::host::hotkeys;
    let key = hotkeys::display_name(hotkeys::key(hotkeys::ANTI_ALIASING));
    let Some((level, most)) = crate::host::glide::step_msaa(cpu) else {
        crate::host::show_note(cpu, &format!("Anti-aliasing is for 3D drawn by the graphics card ({key})"));
        return;
    };
    if most > 1 && !cpu.host.script.scripted {
        crate::host::launcher::save_setting(cpu.host.title, "msaa", &level.to_string());
    }
    crate::host::show_note(cpu, &recomp_msaa::note(level, most, &key));
}

/// A script's `hotkey:NAME` step: does what pressing that hotkey's key does.
pub fn script_hotkey(cpu: &mut Cpu, name: &str) {
    use crate::host::hotkeys;
    let Some(index) = hotkeys::HOTKEYS.iter().position(|hotkey| hotkey.name == name) else {
        println!("no hotkey {name}");
        return;
    };
    println!("hotkey {name}");
    run_hotkey(cpu, hotkeys::action(hotkeys::key(index)), true);
}

/// Does what a hotkey (a key or controller button the launcher's "Hotkeys..." page set)
/// stands for, on its press. True when it was one, so the game doesn't get it.
fn run_hotkey(cpu: &mut Cpu, hotkey: Option<usize>, down: bool) -> bool {
    use crate::host::hotkeys;
    let Some(hotkey) = hotkey else { return false };
    if !down {
        return true;
    }
    match hotkey {
        hotkeys::STATS => toggle_stats(cpu),
        hotkeys::ANTI_ALIASING => step_anti_aliasing(cpu),
        hotkeys::VSYNC => toggle_vsync(cpu),
        hotkeys::MENU => crate::host::controls_menu::open(cpu, None),
        hotkeys::FULLSCREEN => {
            if let Some(video) = cpu.host.video.as_mut() {
                video.fullscreen = !video.fullscreen;
                unsafe { (video.set_fullscreen)(video.window, video.fullscreen) };
            }
        }
        _ => {}
    }
    true
}

/// Reads input and shows the current frame, at most once per display refresh.
pub fn pump(cpu: &mut Cpu) {
    let Some(mut video) = cpu.host.video.take() else { return };
    let mut event = Event([0; 128]);
    while unsafe { (video.poll_event)(&mut event) } {
        video.convert(&mut event);
        cpu.host.video = Some(video);
        handle_event(cpu, &event);
        video = cpu.host.video.take().unwrap();
    }
    // Show every new frame: a Glide swap or a DirectDraw Flip. Waiting a full
    // refresh since the last present instead skipped every other Flip, since
    // presents run a little after the flips, so 60 game frames showed as 30.
    // Glide only changes at a swap, so showing it again would only cost time.
    // A screen drawn straight to the front buffer never flips, so DirectDraw is
    // still shown once a refresh when the game hasn't flipped for a while, as
    // Incubation's menus do with the software renderer. The counter then takes the
    // level's own frames, and those refreshes only without a level (`LevelFrames`).
    let glide = cpu.host.glide.as_ref().map(|glide| glide.updates);
    let frame = (glide.is_some(), glide.unwrap_or(cpu.host.draw.frames));
    let now = Instant::now();
    // A picture whose pointer is still to be drawn waits for it (`host::front_pointer`).
    let whole = cpu.host.glide.as_ref().is_none_or(|glide| glide.front_pointer.may_show(now));
    let new_frame = Some(frame) != video.shown_frame && whole;
    let since_present = video.last_present.elapsed();
    let not_flipping = glide.is_none() && cpu.host.draw.last_flip.elapsed() >= NOT_FLIPPING && since_present >= REFRESH;
    if glide.is_none() {
        let refreshed = (not_flipping && !new_frame).then_some(since_present);
        let count = crate::host::controller::level_frames(cpu);
        if let Some((frames, time)) = video.level_frames.times(count, now, refreshed) {
            for _ in 0..frames {
                video.record_frame(time.as_secs_f32() * 1000.0);
            }
        }
    }
    if new_frame || not_flipping {
        video.shown_frame = Some(frame);
        if let Some(glide) = cpu.host.glide.as_mut() {
            glide.front_pointer.note_shown();
        }
        if video.gl.is_some() {
            // With OpenGL the picture is a texture already when the card
            // drew it, and otherwise its pixels become one.
            let from_card = crate::host::glide::front_texture(cpu).map(Picture::Texture);
            let from_processor = crate::host::glide::front(cpu)
                .map(|(width, height, pixels)| Picture::Pixels(pixels.as_ptr() as *const c_void, width as c_int, height as c_int, gl::BGRA, gl::UNSIGNED_BYTE));
            let picture = from_card.or(from_processor).or_else(|| {
                let (pixels, _) = crate::host::ddraw::frame_for_window(cpu)?;
                Some(Picture::Pixels(pixels as *const c_void, WIDTH, HEIGHT, gl::RGB, gl::UNSIGNED_SHORT_5_6_5))
            });
            video.middle_only = crate::host::glide::front_is_middle_only(cpu);
            if let Some(picture) = picture {
                let started = Instant::now();
                let hud = (video.stats || video.note_showing()).then(|| video.hud_for_gl()).flatten();
                if let Some((renderer, scale)) = hud {
                    video.draw_hud(renderer, scale);
                }
                if let Some(screen) = video.gl.as_mut() {
                    screen.hud_shown = hud.is_some();
                }
                video.present_gl(picture, false);
                cpu.host.presented += started.elapsed().as_secs_f64();
                video.last_present = Instant::now();
            }
            cpu.host.video = Some(video);
            return;
        }
        let frame = match crate::host::glide::front(cpu) {
            Some((width, _, pixels)) => Some((pixels.as_ptr() as *const c_void, width as c_int * 4)),
            None => crate::host::ddraw::frame_for_window(cpu).map(|(pixels, pitch)| (pixels as *const c_void, pitch as c_int)),
        };
        if let Some((pixels, pitch)) = frame {
            let started = Instant::now();
            unsafe {
                (video.update_texture)(video.texture, std::ptr::null(), pixels, pitch);
                // The bars beside the picture take the draw colour, which the
                // frame counter leaves white.
                (video.set_color)(video.renderer, 0, 0, 0, 255);
                (video.render_clear)(video.renderer);
                (video.render_texture)(video.renderer, video.texture, std::ptr::null(), std::ptr::null());
                video.draw_hud(video.renderer, 1.0);
                (video.render_present)(video.renderer);
            }
            cpu.host.presented += started.elapsed().as_secs_f64();
            video.last_present = Instant::now();
        }
    }
    cpu.host.video = Some(video);
}

/// Mouse buttons held, for a DOS mouse driver: bit 0 left, 1 right, 2 middle.
pub fn mouse_buttons(cpu: &Cpu) -> u32 {
    // SDL numbers them 1 left, 2 middle, 3 right, one bit each from bit 1.
    let held = cpu.host.video.as_ref().map_or(0, |video| video.buttons);
    // A controller's clicks count too: its A and B as left and right.
    let pad = cpu.host.pad.held & 3;
    (held >> 1 & 1) | (held >> 3 & 1) << 1 | (held >> 2 & 1) << 2 | pad
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the counter shows after five seconds of a game that draws every `frame` ms, with
    /// the window looked at every ms and refreshed as `pump` does.
    fn counted(frame: u64) -> u32 {
        let start = Instant::now();
        let mut level = LevelFrames { count: 0, changed: start };
        let (mut times, mut refreshed) = (VecDeque::new(), start);
        for millisecond in 1..5000 {
            let now = start + Duration::from_millis(millisecond);
            let since = now - refreshed;
            let due = (since >= REFRESH).then_some(since);
            if due.is_some() {
                refreshed = now;
            }
            if let Some((frames, time)) = level.times(millisecond / frame, now, due) {
                for _ in 0..frames {
                    recomp_hud::record_frame(&mut times, time.as_secs_f32() * 1000.0);
                }
            }
        }
        recomp_hud::average_fps(&times)
    }

    #[test]
    fn without_acceleration_the_counter_shows_the_games_frames() {
        assert_eq!(counted(33), 30);
        assert_eq!(counted(50), 20);
        // A menu draws no level: the window's refreshes count, as before.
        assert!((55..=60).contains(&counted(1_000_000)));
    }

    #[test]
    fn a_new_level_and_the_way_back_from_a_menu_add_no_wrong_frame() {
        let start = Instant::now();
        let at = |millisecond| start + Duration::from_millis(millisecond);
        let mut level = LevelFrames { count: 100, changed: start };
        assert_eq!(level.times(102, at(60), None), Some((2, Duration::from_millis(30))));
        // The count starts again.
        assert_eq!(level.times(1, at(90), None), Some((1, Duration::from_millis(30))));
        // Between two frames a refresh isn't one.
        assert_eq!(level.times(1, at(107), Some(REFRESH)), None);
        // Three seconds in a menu aren't one long frame.
        assert_eq!(level.times(2, at(3090), None), None);
        assert_eq!(level.times(3, at(3120), None), Some((1, Duration::from_millis(30))));
    }

    #[test]
    fn the_window_takes_the_canvas_shape_and_fits_the_display() {
        assert_eq!(window_size(4.0 / 3.0, Some((1920, 1080))), (1280, 960));
        assert_eq!(window_size(1.6, Some((1920, 1080))), (1536, 960));
        assert_eq!(window_size(16.0 / 9.0, Some((1920, 1080))), (1706, 960));
        // 21:9 at that height is 2276 wide: 90% of a 1920 display, the same shape.
        assert_eq!(window_size(64.0 / 27.0, Some((1920, 1080))), (1728, 728));
        assert_eq!(window_size(64.0 / 27.0, None), (2276, 960));
    }

    #[test]
    fn the_game_columns_are_the_middle_of_a_wide_picture() {
        // At 4:3 the whole area, as before, and the game's positions as before.
        let four_three = Columns { picture: (1920, 1440), first: 0, count: 1920 };
        assert_eq!(four_three.middle((10, 20, 1280, 960)), (10, 20, 1280, 960));
        assert_eq!(four_three.to_game((10, 20, 1280, 960), 10.0 + 640.0, 20.0 + 480.0), (320.0, 240.0));
        assert_eq!(Columns::GAME.to_game((0, 0, 1280, 960), 1280.0, 960.0), (640.0, 480.0));
        // 2560x1440 at 16:9 shown in a 2560x1440 window: the columns from 320.
        let wide = Columns { picture: (2560, 1440), first: 320, count: 1920 };
        let area = (0, 0, 2560, 1440);
        assert_eq!(wide.middle(area), (320, 0, 1920, 1440));
        assert_eq!(wide.to_game(area, 320.0, 0.0), (0.0, 0.0));
        assert_eq!(wide.to_game(area, 1280.0, 720.0), (320.0, 240.0));
        assert_eq!(wide.to_window(area, 320.0, 240.0), (1280.0, 720.0));
        assert_eq!(wide.moved(area, 3.0, 3.0), (1.0, 1.0));
    }

    /// GitHub issue #3: 1600x1200 on a 2560x1440 display, unscaled in the middle.
    #[test]
    fn one_to_one_shows_the_picture_in_its_own_size() {
        let picture = Columns { picture: (1600, 1200), first: 0, count: 1600 };
        let display = (2560, 1440);
        assert_eq!(picture.placed(display, false, false), (320, 0, 1920, 1440));
        let area = picture.placed(display, false, true);
        assert_eq!(area, (480, 120, 1600, 1200));
        // The mouse: the picture's corners are the game's.
        assert_eq!(picture.to_game(area, 480.0, 120.0), (0.0, 0.0));
        assert_eq!(picture.to_game(area, 2080.0, 1320.0), (640.0, 480.0));
        assert_eq!(picture.to_window(area, 320.0, 240.0), (1280.0, 720.0));
        // The game's own 640x480, with acceleration off.
        assert_eq!(Columns::GAME.placed(display, false, true), (960, 480, 640, 480));
        // As large as the display there is no difference, and larger it's made smaller as before.
        let full = Columns { picture: (1920, 1440), first: 0, count: 1920 };
        assert_eq!(full.placed(display, false, true), full.placed(display, false, false));
        assert_eq!(full.placed((1280, 960), false, true), (0, 0, 1280, 960));
    }

    /// Menus don't change their size against the level's picture.
    #[test]
    fn one_to_one_keeps_a_wide_pictures_menus_in_its_own_size() {
        let wide = Columns { picture: (1920, 1080), first: 240, count: 1440 };
        let area = wide.placed((2560, 1440), true, true);
        assert_eq!(area, (320, 180, 1920, 1080));
        assert_eq!(wide.middle(area), (560, 180, 1440, 1080));
        // Too large for the window: the menu fills its height, as at *Fit to screen*.
        assert_eq!(wide.placed((1280, 960), true, true), wide.middle_filling((1280, 960)).0);
    }

    /// On a display scaled to 150% the mouse counts in points of a pixel and a half.
    #[test]
    fn the_mouse_gets_the_area_in_points() {
        let area = (480, 120, 1600, 1200);
        assert_eq!(in_points(area, (2560, 1440), (2560, 1440)), area);
        assert_eq!(in_points(area, (2560, 1440), (1707, 960)), (320, 80, 1067, 800));
        assert_eq!(in_points((0, 0, 1, 1), (0, 0), (0, 0)), (0, 0, 1, 1));
    }

    /// A menu fills the window's height, as in FAKK 2 (user, 2026-12-14: 3440x1440 on a
    /// 1920x1080 display showed the menu small, with black on all four sides).
    #[test]
    fn a_menus_columns_fill_the_windows_height() {
        // 3440x1440 at 3 pixels a game pixel: the game's 1920 columns from 760.
        let ultrawide = Columns { picture: (3440, 1440), first: 760, count: 1920 };
        let (area, shown) = ultrawide.middle_filling((1920, 1080));
        // The 4:3 box is 1440x1080 in the middle of the 1920x1080 window, the whole
        // picture reaches past it on both sides.
        assert_eq!(shown, (240, 0, 1440, 1080));
        assert_eq!(area, (240 - 570, 0, 2580, 1080));
        assert_eq!(ultrawide.middle(area), shown);
        // The mouse: the box's corners are the game's.
        assert_eq!(ultrawide.to_game(area, 240.0, 0.0), (0.0, 0.0));
        assert_eq!(ultrawide.to_game(area, 1680.0, 1080.0), (640.0, 480.0));
        assert_eq!(ultrawide.to_window(area, 320.0, 240.0), (960.0, 540.0));
        // On a 3440x1440 display: 1920x1440 in the middle, the full height.
        assert_eq!(ultrawide.middle_filling((3440, 1440)).1, (760, 0, 1920, 1440));
        // A 4:3 picture is placed as before.
        let four_three = Columns { picture: (1920, 1440), first: 0, count: 1920 };
        assert_eq!(four_three.middle_filling((1920, 1080)).0, (240, 0, 1440, 1080));
    }
}
