//! The frame counter and the notes over a recompiled game, in one copy for
//! every runtime (user, 2026-12-10: "make it a shared hud crate").
//!
//! The overlay is a translucent dark card in the window's top left corner: the
//! frames a second large, an `FPS` label with the average frame time under it,
//! and a graph of the last frames' times, all in white. A note
//! (`host::show_note`) gets a card of its own below it. It is drawn with SDL's
//! debug font into a surface of its own, `WIDTH` by `HEIGHT` units of a whole
//! number of pixels each (`scale_for`), so the text is sharp at any window size
//! and is not stretched with the game's picture.
//!
//! This crate draws and owns the surface. Putting the surface's pixels over the
//! window (an OpenGL texture and a quad) is the runtime's: `Hud::pixels` gives
//! them. SDL is reached through the runtime's symbol loader, so the crate needs
//! nothing but the standard library.

use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_void, CString};

pub type Pointer = *mut c_void;
/// The runtime's way to find a function in the SDL library (`sys::symbol`).
pub type Symbol = fn(Pointer, &str) -> Pointer;

/// The overlay's surface, in units: the room a counter and a note under it
/// need, and a long note's text.
pub const WIDTH: c_int = 480;
pub const HEIGHT: c_int = 64;
/// Frames the counter averages and its graph shows: a second at 60 Hz.
pub const FRAMES: usize = 60;

/// What the card keeps from the corner and from its contents, in units.
const MARGIN: f32 = 6.0;
const PADDING: f32 = 5.0;
/// SDL's debug font is 8 units wide and high.
const GLYPH: f32 = 8.0;
/// The number is drawn this many times larger than the label.
const NUMBER_SIZE: f32 = 2.0;
/// Characters of the label column beside the number: `FPS`, and under it the
/// average frame time, as `16.7 ms`.
const LABEL_CHARS: f32 = 7.0;
/// The graph: its height, and the frame time at its top.
const GRAPH_HEIGHT: f32 = GLYPH * NUMBER_SIZE;
const GRAPH_MILLISECONDS: f32 = 2000.0 / 60.0;

const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
/// Where an SDL surface keeps the pointer to its pixels.
const SURFACE_PIXELS: usize = 24;
const BLEND_NONE: u32 = 0;
const BLEND_ALPHA: u32 = 1;

/// Pixels to a unit in a window this high: the debug font is 8 units, so a
/// whole number keeps its edges sharp. 16 pixels at 1080p.
pub fn scale_for(window_height: c_int) -> c_int {
    ((window_height as f32 / 540.0).round() as c_int).max(1)
}

/// The card's surface and the renderer that draws to it.
struct Made {
    surface: Pointer,
    renderer: Pointer,
    scale: c_int,
}

/// The SDL functions the overlay uses, and its surface.
pub struct Hud {
    library: Pointer,
    symbol: Symbol,
    made: Option<Made>,
    set_blend: unsafe extern "C" fn(Pointer, u32) -> bool,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    debug_text: unsafe extern "C" fn(Pointer, f32, f32, *const c_char) -> bool,
    set_scale: unsafe extern "C" fn(Pointer, f32, f32) -> bool,
    render_clear: unsafe extern "C" fn(Pointer) -> bool,
    flush: unsafe extern "C" fn(Pointer) -> bool,
}

/// What `Hud::fit` found: the renderer to draw to, the pixels a unit, and
/// whether the surface was just made (for the player's log).
pub struct Fit {
    pub renderer: Pointer,
    pub scale: f32,
    pub made: bool,
}

/// The surface's pixels, RGBA with the colours already multiplied by their
/// alpha (SDL blended onto nothing), and their size.
pub struct Pixels {
    pub data: *const c_void,
    pub width: c_int,
    pub height: c_int,
}

unsafe fn find<T: Copy>(library: Pointer, symbol: Symbol, name: &str) -> Option<T> {
    let found = symbol(library, name);
    if found.is_null() {
        return None;
    }
    Some(std::mem::transmute_copy(&found))
}

impl Hud {
    /// Finds the SDL functions in `library`. None if one is missing.
    ///
    /// # Safety
    /// `library` must be the loaded SDL3 library and `symbol` must find
    /// functions in it.
    pub unsafe fn load(library: Pointer, symbol: Symbol) -> Option<Hud> {
        Some(Hud {
            library,
            symbol,
            made: None,
            set_blend: find(library, symbol, "SDL_SetRenderDrawBlendMode")?,
            set_color: find(library, symbol, "SDL_SetRenderDrawColor")?,
            fill_rect: find(library, symbol, "SDL_RenderFillRect")?,
            debug_text: find(library, symbol, "SDL_RenderDebugText")?,
            set_scale: find(library, symbol, "SDL_SetRenderScale")?,
            render_clear: find(library, symbol, "SDL_RenderClear")?,
            flush: find(library, symbol, "SDL_FlushRenderer")?,
        })
    }

    /// Makes the overlay's surface for a window this high, again when that
    /// needs another scale, and gives the renderer that draws to it. None if SDL
    /// won't make it.
    pub fn fit(&mut self, window_height: c_int) -> Option<Fit> {
        let scale = scale_for(window_height);
        if let Some(made) = self.made.as_ref().filter(|made| made.scale == scale) {
            return Some(Fit { renderer: made.renderer, scale: scale as f32, made: false });
        }
        unsafe {
            let create_surface: unsafe extern "C" fn(c_int, c_int, u32) -> Pointer = find(self.library, self.symbol, "SDL_CreateSurface")?;
            let software_renderer: unsafe extern "C" fn(Pointer) -> Pointer = find(self.library, self.symbol, "SDL_CreateSoftwareRenderer")?;
            let destroy_renderer: unsafe extern "C" fn(Pointer) = find(self.library, self.symbol, "SDL_DestroyRenderer")?;
            let destroy_surface: unsafe extern "C" fn(Pointer) = find(self.library, self.symbol, "SDL_DestroySurface")?;
            if let Some(old) = self.made.take() {
                destroy_renderer(old.renderer);
                destroy_surface(old.surface);
            }
            let surface = create_surface(WIDTH * scale, HEIGHT * scale, PIXELFORMAT_RGBA32);
            let renderer = if surface.is_null() { surface } else { software_renderer(surface) };
            if renderer.is_null() {
                if !surface.is_null() {
                    destroy_surface(surface);
                }
                return None;
            }
            self.made = Some(Made { surface, renderer, scale });
            Some(Fit { renderer, scale: scale as f32, made: true })
        }
    }

    /// The surface's pixels for the runtime to put over the window, after what
    /// was drawn is flushed. None before the first `fit`.
    pub fn pixels(&self) -> Option<Pixels> {
        let made = self.made.as_ref()?;
        unsafe {
            (self.flush)(made.renderer);
            let data = *((made.surface as *const u8).add(SURFACE_PIXELS) as *const *const c_void);
            Some(Pixels { data, width: WIDTH * made.scale, height: HEIGHT * made.scale })
        }
    }

    /// Empties a surface, for new drawing.
    pub fn clear(&self, renderer: Pointer) {
        unsafe {
            (self.set_color)(renderer, 0, 0, 0, 0);
            (self.render_clear)(renderer);
        }
    }

    /// Draws the frame counter, when `frame_times` is given, and the note
    /// below it, on `renderer`, which has `scale` pixels to a unit. The runtime
    /// gives the window's own renderer a scale of 1 when OpenGL isn't there.
    pub fn draw(&self, renderer: Pointer, scale: f32, frame_times: Option<&VecDeque<f32>>, note: Option<&str>) {
        unsafe {
            (self.set_scale)(renderer, scale, scale);
            (self.set_blend)(renderer, BLEND_ALPHA);
        }
        let mut top = MARGIN;
        if let Some(frame_times) = frame_times {
            self.draw_stats(renderer, scale, top, frame_times);
            top += stats_card_size().1 + 4.0;
        }
        if let Some(note) = note {
            self.draw_note(renderer, scale, top, note);
        }
        unsafe {
            (self.set_blend)(renderer, BLEND_NONE);
            (self.set_scale)(renderer, 1.0, 1.0);
        }
    }

    /// A translucent dark card with the corners cut, in units. Its pieces
    /// don't overlap, or the blending would show.
    unsafe fn card(&self, renderer: Pointer, x: f32, y: f32, width: f32, height: f32) {
        (self.set_color)(renderer, 12, 14, 20, 150);
        for piece in [
            [x + 2.0, y, width - 4.0, 1.0],
            [x + 1.0, y + 1.0, width - 2.0, 1.0],
            [x, y + 2.0, width, height - 4.0],
            [x + 1.0, y + height - 2.0, width - 2.0, 1.0],
            [x + 2.0, y + height - 1.0, width - 4.0, 1.0],
        ] {
            (self.fill_rect)(renderer, piece.as_ptr());
        }
    }

    /// Debug text `size` times the font's own size, at a place in units.
    unsafe fn text(&self, renderer: Pointer, scale: f32, x: f32, y: f32, size: f32, text: &str) {
        let line = CString::new(text).unwrap_or_default();
        (self.set_scale)(renderer, scale * size, scale * size);
        (self.debug_text)(renderer, x / size, y / size, line.as_ptr());
        (self.set_scale)(renderer, scale, scale);
    }

    /// Draws a note in a card of its own with its top at `top`.
    fn draw_note(&self, renderer: Pointer, scale: f32, top: f32, note: &str) {
        let room = ((WIDTH as f32 - MARGIN - 2.0 * PADDING) / GLYPH) as usize;
        let text: String = note.chars().take(room).collect();
        unsafe {
            self.card(renderer, MARGIN, top, text.chars().count() as f32 * GLYPH + 2.0 * PADDING, GLYPH + 2.0 * PADDING);
            (self.set_color)(renderer, 255, 255, 255, 255);
            self.text(renderer, scale, MARGIN + PADDING, top + PADDING, 1.0, &text);
        }
    }

    /// Draws the frame counter's card with its top at `top`.
    fn draw_stats(&self, renderer: Pointer, scale: f32, top: f32, frame_times: &VecDeque<f32>) {
        let (width, height) = stats_card_size();
        let (number_left, number_top) = (MARGIN + PADDING, top + PADDING);
        let number_width = 3.0 * GLYPH * NUMBER_SIZE;
        let label_left = number_left + number_width + 2.0;
        let graph_left = label_left + LABEL_CHARS * GLYPH + 7.0;
        let graph_bottom = number_top + GRAPH_HEIGHT;
        let fps = format!("{:>3}", average_fps(frame_times));
        unsafe {
            self.card(renderer, MARGIN, top, width, height);
            (self.set_color)(renderer, 255, 255, 255, 255);
            self.text(renderer, scale, number_left, number_top, NUMBER_SIZE, &fps);
            self.text(renderer, scale, label_left, number_top, 1.0, "FPS");
            self.text(renderer, scale, label_left, graph_bottom - GLYPH, 1.0, &frame_time_text(frame_times));
            let first = FRAMES.saturating_sub(frame_times.len());
            for (column, milliseconds) in frame_times.iter().enumerate() {
                let bar = graph_bar(*milliseconds);
                let rect = [graph_left + (first + column) as f32, graph_bottom - bar, 1.0, bar];
                (self.fill_rect)(renderer, rect.as_ptr());
            }
            let target = graph_bar(1000.0 / 60.0).round();
            let line = [graph_left, graph_bottom - target, FRAMES as f32, 1.0];
            (self.fill_rect)(renderer, line.as_ptr());
        }
    }
}

/// The frame counter's card: width and height in units.
pub fn stats_card_size() -> (f32, f32) {
    let width = 2.0 * PADDING + 3.0 * GLYPH * NUMBER_SIZE + 2.0 + LABEL_CHARS * GLYPH + 7.0 + FRAMES as f32;
    (width, GRAPH_HEIGHT + 2.0 * PADDING)
}

/// The average frame time over the last frames, as the counter shows it under
/// `FPS`: `16.7 ms`, or whole milliseconds from 100 on, which the label's room
/// is for.
pub fn frame_time_text(frame_times: &VecDeque<f32>) -> String {
    if frame_times.is_empty() {
        return "- ms".to_string();
    }
    let average = frame_times.iter().sum::<f32>() / frame_times.len() as f32;
    if average < 99.95 {
        format!("{average:.1} ms")
    } else {
        format!("{:.0} ms", average.min(9999.0))
    }
}

/// Frames a second over the last frames, the number the counter shows.
pub fn average_fps(frame_times: &VecDeque<f32>) -> u32 {
    if frame_times.is_empty() {
        return 0;
    }
    let average = frame_times.iter().sum::<f32>() / frame_times.len() as f32;
    (1000.0 / average.max(0.1)).round().min(999.0) as u32
}

/// A bar of the counter's graph for one frame, in units: at least one, and no
/// more than the graph is high.
pub fn graph_bar(milliseconds: f32) -> f32 {
    (milliseconds / GRAPH_MILLISECONDS * GRAPH_HEIGHT).clamp(1.0, GRAPH_HEIGHT)
}

/// Adds a frame's time to the last `FRAMES`.
pub fn record_frame(frame_times: &mut VecDeque<f32>, milliseconds: f32) {
    if frame_times.len() == FRAMES {
        frame_times.pop_front();
    }
    frame_times.push_back(milliseconds);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlay_scales_in_whole_pixels_with_the_window() {
        assert_eq!(scale_for(480), 1);
        assert_eq!(scale_for(720), 1);
        assert_eq!(scale_for(1080), 2);
        assert_eq!(scale_for(1440), 3);
        assert_eq!(scale_for(2160), 4);
        assert_eq!(scale_for(0), 1);
    }

    #[test]
    fn the_frame_counter_shows_the_average_rate() {
        assert_eq!(average_fps(&VecDeque::new()), 0);
        let steady: VecDeque<f32> = std::iter::repeat(1000.0 / 60.0).take(FRAMES).collect();
        assert_eq!(average_fps(&steady), 60);
        // One slow frame among fast ones pulls the average down, not to the slow rate.
        let mut mixed = steady.clone();
        mixed[10] = 100.0;
        assert!((55..60).contains(&average_fps(&mixed)));
        // A number of three digits is all the card has room for.
        assert_eq!(average_fps(&VecDeque::from([0.5])), 999);
    }

    #[test]
    fn the_frame_time_is_written_to_fit_under_the_label() {
        assert_eq!(frame_time_text(&VecDeque::new()), "- ms");
        assert_eq!(frame_time_text(&VecDeque::from([1000.0 / 60.0; 4])), "16.7 ms");
        assert_eq!(frame_time_text(&VecDeque::from([33.3333; 4])), "33.3 ms");
        assert_eq!(frame_time_text(&VecDeque::from([250.0; 4])), "250 ms");
        // The longest text is as wide as the label's room.
        assert!(frame_time_text(&VecDeque::from([99.9; 4])).len() as f32 <= LABEL_CHARS);
        assert!(frame_time_text(&VecDeque::from([99999.0; 4])).len() as f32 <= LABEL_CHARS);
    }

    #[test]
    fn graph_bars_stay_in_the_graph() {
        assert_eq!(graph_bar(0.0), 1.0);
        assert_eq!(graph_bar(1000.0), GRAPH_HEIGHT);
        // 60 Hz's frame time is half the graph.
        assert_eq!(graph_bar(1000.0 / 60.0).round(), GRAPH_HEIGHT / 2.0);
    }

    #[test]
    fn the_frame_counter_and_a_note_fit_the_overlay_surface() {
        let (width, height) = stats_card_size();
        assert!(MARGIN + width <= WIDTH as f32);
        // The counter, the gap, and a note's card below it.
        assert!(MARGIN + height + 4.0 + GLYPH + 2.0 * PADDING <= HEIGHT as f32);
    }

    #[test]
    fn only_the_last_frames_are_kept() {
        let mut times = VecDeque::new();
        for frame in 0..FRAMES + 5 {
            record_frame(&mut times, frame as f32);
        }
        assert_eq!(times.len(), FRAMES);
        assert_eq!(times.front(), Some(&5.0));
        assert_eq!(times.back(), Some(&((FRAMES + 4) as f32)));
    }
}
