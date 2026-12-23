//! Anti-aliasing (MSAA) for a game drawn with OpenGL 3.3, one copy for every runtime (user,
//! 2026-12-13: "build the shared crate first, from Drakan's code").
//!
//! A runtime draws the game into framebuffers of its own (Drakan's Direct3D targets, Glide's two
//! buffers), so the window's own multisampling would do nothing. Each such buffer gets a
//! multisampled copy instead ([`Multisampled`]): the game's 3D is drawn into the copy, which is
//! resolved into the buffer's texture before anything reads the picture (the window, a
//! screenshot, the game reading its frame buffer, a copy to another buffer). What writes the
//! texture directly (2D, a copy from elsewhere) marks it newer, and the next draw starts the
//! samples from it.
//!
//! The renderer itself stays the runtime's: it says when it draws, reads or writes, and draws the
//! texture into the samples when [`Drawing::start_from_texture`] asks (a blit can't write samples
//! in OpenGL 3.3). This crate holds the rules, the counts, and the OpenGL calls for the samples.
//!
//! Choosing the level: `--msaa=N` (`RECOMP_MSAA`) wins, then the launcher's *Anti-aliasing* row
//! ([`LABELS`]); the graphics card may offer fewer ([`Card::most`]). A hotkey steps through the
//! levels the card offers ([`next`]).

use std::ffi::{c_char, c_void, CStr};
use std::sync::OnceLock;

/// Samples per pixel the launcher's row and the hotkey offer, in order: 1 is off.
pub const LEVELS: [i32; 4] = [1, 2, 4, 8];

/// The launcher row's values, one per entry of [`LEVELS`].
pub const LABELS: [&str; 4] = ["Off", "2x", "4x", "8x"];

/// The nearest offered level at or below `wanted`: 1 (off), 2, 4 or 8.
pub fn step(wanted: i32) -> i32 {
    [8, 4, 2].into_iter().find(|&level| wanted >= level).unwrap_or(1)
}

/// The level after `current` for the hotkey: off, 2x, 4x, 8x, then off again, leaving out what the
/// graphics card (`most`) doesn't offer. A level the card lacks starts again from off.
pub fn next(current: i32, most: i32) -> i32 {
    let offered: Vec<i32> = LEVELS.into_iter().filter(|&level| level == 1 || level <= most).collect();
    let at = offered.iter().position(|&level| level == current).unwrap_or(0);
    offered[(at + 1) % offered.len()]
}

/// The level asked for: `RECOMP_MSAA` (which `--msaa=N` sets) when given, else `fallback`, the
/// launcher's row.
pub fn chosen(fallback: i32) -> i32 {
    step(std::env::var("RECOMP_MSAA").ok().and_then(|value| value.trim().parse::<i32>().ok()).unwrap_or(fallback))
}

/// The level `--msaa=N` on a command line asks for, rounded to an offered one.
pub fn from_arguments(arguments: &[String]) -> Option<i32> {
    arguments.iter().find_map(|argument| argument.strip_prefix("--msaa=")?.trim().parse::<i32>().ok()).map(step)
}

/// The level of a launcher row's value (an index into [`LABELS`]); no value is off.
pub fn of_choice(choice: Option<usize>) -> i32 {
    choice.and_then(|index| LEVELS.get(index).copied()).unwrap_or(1)
}

/// The launcher row's value (an index into [`LABELS`]) for a level.
pub fn choice_of(level: i32) -> usize {
    LEVELS.iter().position(|&offered| offered == step(level)).unwrap_or(0)
}

/// The level after `level` on a launcher row: `by` 0 or 1 is the next one up, -1 the one down,
/// and round, through every entry of [`LEVELS`] (the card isn't known before the game starts).
pub fn after(level: i32, by: i32) -> i32 {
    let count = LEVELS.len() as i32;
    let at = choice_of(level) as i32 + if by == 0 { 1 } else { by };
    LEVELS[at.rem_euclid(count) as usize]
}

/// What the hotkey's note over the game says, with the key's name: "Anti-aliasing 4x (F6)".
/// `most` is what the card offers; a card with none says so.
pub fn note(level: i32, most: i32, key: &str) -> String {
    if most <= 1 {
        format!("Anti-aliasing: this graphics card offers none ({key})")
    } else if level > 1 {
        format!("Anti-aliasing {level}x ({key})")
    } else {
        format!("Anti-aliasing off ({key})")
    }
}

const RGBA8: u32 = 0x8058;
const DEPTH_COMPONENT32F: u32 = 0x8cac;
const DEPTH24_STENCIL8: u32 = 0x88f0;
const DEPTH_STENCIL_ATTACHMENT: u32 = 0x821a;
const STENCIL_BUFFER_BIT: u32 = 0x400;
const FRAMEBUFFER: u32 = 0x8d40;
const READ_FRAMEBUFFER: u32 = 0x8ca8;
const DRAW_FRAMEBUFFER: u32 = 0x8ca9;
const RENDERBUFFER: u32 = 0x8d41;
const COLOR_ATTACHMENT0: u32 = 0x8ce0;
const DEPTH_ATTACHMENT: u32 = 0x8d00;
const FRAMEBUFFER_COMPLETE: u32 = 0x8cd5;
const COLOR_BUFFER_BIT: u32 = 0x4000;
const DEPTH_BUFFER_BIT: u32 = 0x100;
const SCISSOR_TEST: u32 = 0x0c11;
const NEAREST: u32 = 0x2600;
const MAX_SAMPLES: u32 = 0x8d57;
const RENDERER: u32 = 0x1f01;

macro_rules! functions {
    ($($field:ident $name:literal ($($argument:ty),*) $(-> $result:ty)?;)*) => {
        /// The OpenGL functions the samples need, from the window's context. Every 3.3 context
        /// has them.
        pub struct Card {
            $($field: unsafe extern "system" fn($($argument),*) $(-> $result)?,)*
        }

        impl Card {
            unsafe fn bind(address: unsafe extern "C" fn(*const c_char) -> *mut c_void) -> Option<Card> {
                Some(Card {
                    $($field: {
                        let found = address(concat!($name, "\0").as_ptr() as *const c_char);
                        if found.is_null() {
                            eprintln!("anti-aliasing: this OpenGL has no {}", $name);
                            return None;
                        }
                        std::mem::transmute::<*mut c_void, unsafe extern "system" fn($($argument),*) $(-> $result)?>(found)
                    },)*
                })
            }
        }
    };
}

functions! {
    gen_renderbuffers "glGenRenderbuffers" (i32, *mut u32);
    delete_renderbuffers "glDeleteRenderbuffers" (i32, *const u32);
    bind_renderbuffer "glBindRenderbuffer" (u32, u32);
    renderbuffer_storage_multisample "glRenderbufferStorageMultisample" (u32, i32, u32, i32, i32);
    gen_framebuffers "glGenFramebuffers" (i32, *mut u32);
    delete_framebuffers "glDeleteFramebuffers" (i32, *const u32);
    bind_framebuffer "glBindFramebuffer" (u32, u32);
    framebuffer_renderbuffer "glFramebufferRenderbuffer" (u32, u32, u32, u32);
    check_framebuffer "glCheckFramebufferStatus" (u32) -> u32;
    blit_framebuffer "glBlitFramebuffer" (i32, i32, i32, i32, i32, i32, i32, i32, u32, u32);
    viewport "glViewport" (i32, i32, i32, i32);
    disable "glDisable" (u32);
    color_mask "glColorMask" (u8, u8, u8, u8);
    depth_mask "glDepthMask" (u8);
    clear_color "glClearColor" (f32, f32, f32, f32);
    clear_depth "glClearDepth" (f64);
    clear_stencil "glClearStencil" (i32);
    stencil_mask "glStencilMask" (u32);
    clear "glClear" (u32);
    get_integer "glGetIntegerv" (u32, *mut i32);
    get_error "glGetError" () -> u32;
    get_string "glGetString" (u32) -> *const u8;
}

/// The card's functions, bound once by [`load`].
static CARD: OnceLock<Option<Card>> = OnceLock::new();

/// Binds the functions from the window's OpenGL context, once, with the address lookup the
/// runtime uses for its own (`SDL_GL_GetProcAddress`). Call it where the runtime loads OpenGL.
pub fn load(address: unsafe extern "C" fn(*const c_char) -> *mut c_void) -> Option<&'static Card> {
    CARD.get_or_init(|| unsafe { Card::bind(address) }).as_ref()
}

/// The card's functions, once [`load`] found them all.
pub fn card() -> Option<&'static Card> {
    CARD.get().and_then(Option::as_ref)
}

/// The most samples the card offers, asked once.
static MOST: OnceLock<i32> = OnceLock::new();

impl Card {
    /// The most samples per pixel the card offers (at least 1).
    pub fn most(&self) -> i32 {
        *MOST.get_or_init(|| {
            let mut most = 0;
            unsafe {
                (self.get_integer)(MAX_SAMPLES, &mut most);
                while (self.get_error)() != 0 {}
            }
            most.max(1)
        })
    }

    /// The level to draw with: `wanted`, capped at what the card offers. Logged with the card's
    /// name when anti-aliasing is asked for.
    pub fn level(&self, wanted: i32) -> i32 {
        let wanted = step(wanted);
        if wanted <= 1 {
            return 1;
        }
        let most = self.most();
        let level = step(wanted.min(most));
        eprintln!("anti-aliasing {level}x (asked for {wanted}x, driver {:?} offers {most}x)", self.renderer());
        level
    }

    fn renderer(&self) -> String {
        let text = unsafe { (self.get_string)(RENDERER) };
        if text.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(text as *const c_char) }.to_string_lossy().into_owned()
    }
}

/// A buffer's size and how its samples are made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub width: i32,
    pub height: i32,
    /// Samples per pixel, above 1.
    pub count: i32,
    /// The depth new samples start with, as the renderer's depth test reads it: Direct3D's far
    /// is 1, Glide's (`1/w`, nearer larger) is 0.
    pub far: f64,
}

/// A multisampled framebuffer: colour and depth renderbuffers.
#[derive(Debug, PartialEq)]
pub struct Samples {
    pub framebuffer: u32,
    pub color: u32,
    pub depth: u32,
    /// The depth belongs to another buffer's samples (`Multisampled::drawing`'s `shared_depth`),
    /// which deletes it.
    pub borrowed_depth: bool,
}

/// What [`Multisampled`] asks of OpenGL, so that its rules can be tested without a card.
pub trait Buffers {
    /// Makes samples of this shape, empty, with `depth` as their depth when given (another
    /// buffer's, for buffers that share one); `Err` with a status when the card can't.
    fn make(&self, shape: Shape, depth: Option<u32>) -> Result<Samples, u32>;
    /// Copies the samples' colour into the framebuffer `into`, which has the same size.
    fn resolve(&self, samples: &Samples, into: u32, width: i32, height: i32);
    /// Deletes the samples (but a borrowed depth).
    fn delete(&self, samples: Samples);
}

/// The same card, making samples with a stencil beside the depth (24-bit depth, 8-bit stencil),
/// for a game whose own frame buffer has one: Quake 3's engine (FAKK 2) draws shadows and
/// portals with it. Everything else is [`Card`]'s.
pub struct WithStencil<'a>(pub &'a Card);

impl Buffers for WithStencil<'_> {
    fn make(&self, shape: Shape, depth: Option<u32>) -> Result<Samples, u32> {
        self.0.make_samples(shape, depth, true)
    }

    fn resolve(&self, samples: &Samples, into: u32, width: i32, height: i32) {
        self.0.resolve_samples(samples, into, width, height)
    }

    fn delete(&self, samples: Samples) {
        self.0.delete_samples(samples)
    }
}

impl Card {
    /// Takes the errors OpenGL holds, so that the next one read is the next call's. A context that
    /// is lost answers with an error for ever, hence the limit.
    fn forget_errors(&self) {
        for _ in 0..16 {
            if unsafe { (self.get_error)() } == 0 {
                break;
            }
        }
    }

    /// [`Buffers::make`], with the depth renderbuffer also holding a stencil when `stencil`.
    fn make_samples(&self, shape: Shape, depth: Option<u32>, stencil: bool) -> Result<Samples, u32> {
        let Shape { width, height, count, far } = shape;
        let (depth_format, depth_attachment) = if stencil { (DEPTH24_STENCIL8, DEPTH_STENCIL_ATTACHMENT) } else { (DEPTH_COMPONENT32F, DEPTH_ATTACHMENT) };
        let (mut color, mut own_depth, mut framebuffer) = (0, 0, 0);
        // An error the game left behind isn't the samples': a game of 2000 leaves them
        // (FAKK 2 did, and every level failed with it, 2026-12-13).
        self.forget_errors();
        let status = unsafe {
            (self.gen_renderbuffers)(1, &mut color);
            (self.bind_renderbuffer)(RENDERBUFFER, color);
            (self.renderbuffer_storage_multisample)(RENDERBUFFER, count, RGBA8, width, height);
            if depth.is_none() {
                (self.gen_renderbuffers)(1, &mut own_depth);
                (self.bind_renderbuffer)(RENDERBUFFER, own_depth);
                (self.renderbuffer_storage_multisample)(RENDERBUFFER, count, depth_format, width, height);
            }
            (self.gen_framebuffers)(1, &mut framebuffer);
            (self.bind_framebuffer)(FRAMEBUFFER, framebuffer);
            (self.framebuffer_renderbuffer)(FRAMEBUFFER, COLOR_ATTACHMENT0, RENDERBUFFER, color);
            (self.framebuffer_renderbuffer)(FRAMEBUFFER, depth_attachment, RENDERBUFFER, depth.unwrap_or(own_depth));
            (self.check_framebuffer)(FRAMEBUFFER)
        };
        let samples = Samples { framebuffer, color, depth: depth.unwrap_or(own_depth), borrowed_depth: depth.is_some() };
        let error = unsafe { (self.get_error)() };
        if status != FRAMEBUFFER_COMPLETE || error != 0 {
            unsafe { (self.bind_framebuffer)(FRAMEBUFFER, 0) };
            self.delete_samples(samples);
            self.forget_errors();
            // The status when the framebuffer isn't complete, else the OpenGL error.
            return Err(if status != FRAMEBUFFER_COMPLETE { status } else { error });
        }
        unsafe {
            (self.viewport)(0, 0, width, height);
            (self.disable)(SCISSOR_TEST);
            (self.color_mask)(1, 1, 1, 1);
            (self.depth_mask)(1);
            (self.clear_color)(0.0, 0.0, 0.0, 1.0);
            (self.clear_depth)(far);
            let mut bits = COLOR_BUFFER_BIT;
            // A borrowed depth keeps what its owner holds.
            if depth.is_none() {
                bits |= DEPTH_BUFFER_BIT;
                if stencil {
                    (self.stencil_mask)(!0);
                    (self.clear_stencil)(0);
                    bits |= STENCIL_BUFFER_BIT;
                }
            }
            (self.clear)(bits);
        }
        Ok(samples)
    }

    fn resolve_samples(&self, samples: &Samples, into: u32, width: i32, height: i32) {
        unsafe {
            (self.bind_framebuffer)(READ_FRAMEBUFFER, samples.framebuffer);
            (self.bind_framebuffer)(DRAW_FRAMEBUFFER, into);
            // A blit keeps to the scissor box and the colour mask.
            (self.disable)(SCISSOR_TEST);
            (self.color_mask)(1, 1, 1, 1);
            (self.blit_framebuffer)(0, 0, width, height, 0, 0, width, height, COLOR_BUFFER_BIT, NEAREST);
        }
    }

    fn delete_samples(&self, samples: Samples) {
        unsafe {
            (self.delete_framebuffers)(1, &samples.framebuffer);
            (self.delete_renderbuffers)(1, &samples.color);
            if !samples.borrowed_depth {
                (self.delete_renderbuffers)(1, &samples.depth);
            }
        }
    }
}

impl Buffers for Card {
    fn make(&self, shape: Shape, depth: Option<u32>) -> Result<Samples, u32> {
        self.make_samples(shape, depth, false)
    }

    fn resolve(&self, samples: &Samples, into: u32, width: i32, height: i32) {
        self.resolve_samples(samples, into, width, height)
    }

    fn delete(&self, samples: Samples) {
        self.delete_samples(samples)
    }
}

/// Which copy of a buffer's picture is current.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Newer {
    /// The same picture (or there are no samples).
    Neither,
    /// Drawn since the last resolve: the texture is behind.
    Samples,
    /// Written to the texture directly: the samples are behind.
    Texture,
}

/// Where a draw goes, from [`Multisampled::drawing`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Drawing {
    /// The framebuffer to draw into: the samples', or the buffer's own when there are none.
    pub framebuffer: u32,
    /// The texture holds a newer picture: draw it, whole and unblended, into `framebuffer` first.
    pub start_from_texture: bool,
}

/// A buffer's multisampled copy, made at its first draw while anti-aliasing is on.
#[derive(Debug, Default)]
pub struct Multisampled {
    samples: Option<Samples>,
    newer: Option<Newer>,
    /// Making the samples failed: the buffer is drawn plainly until the level changes.
    failed: bool,
}

impl Multisampled {
    pub const fn new() -> Multisampled {
        Multisampled { samples: None, newer: None, failed: false }
    }

    /// Which copy is current.
    pub fn newer(&self) -> Newer {
        self.newer.unwrap_or(Newer::Neither)
    }

    /// The samples' depth, for another buffer that shares it (Glide's two buffers share one).
    pub fn depth(&self) -> Option<u32> {
        self.samples.as_ref().map(|samples| samples.depth)
    }

    /// Whether the buffer is drawn multisampled now: its samples were made.
    pub fn multisampled(&self) -> bool {
        self.samples.is_some()
    }

    /// Whether the samples' depth is another buffer's: clear this one first.
    pub fn borrows_depth(&self) -> bool {
        self.samples.as_ref().is_some_and(|samples| samples.borrowed_depth)
    }

    /// Where the game's drawing on this buffer goes. With `shape.count` above 1 the samples are
    /// made first if there are none (with `shared_depth` as their depth when given), and from
    /// then on hold the newer picture. `plain` is the buffer's own framebuffer, used when
    /// anti-aliasing is off or the card can't make the samples.
    pub fn drawing(&mut self, card: &impl Buffers, shape: Shape, plain: u32, shared_depth: Option<u32>) -> Drawing {
        if shape.count > 1 && self.samples.is_none() && !self.failed {
            match card.make(shape, shared_depth) {
                Ok(samples) => {
                    eprintln!("anti-aliasing: a {}x{} buffer with {} samples", shape.width, shape.height, shape.count);
                    self.samples = Some(samples);
                    // Empty: the texture holds the picture so far.
                    self.newer = Some(Newer::Texture);
                }
                Err(status) => {
                    eprintln!("anti-aliasing: a {}x{} buffer can't have {} samples (status {status:#x}); it is drawn plainly", shape.width, shape.height, shape.count);
                    self.failed = true;
                }
            }
        }
        let Some(samples) = &self.samples else {
            return Drawing { framebuffer: plain, start_from_texture: false };
        };
        let start_from_texture = self.newer() == Newer::Texture;
        self.newer = Some(Newer::Samples);
        Drawing { framebuffer: samples.framebuffer, start_from_texture }
    }

    /// Brings the buffer's texture up to date before something reads it or writes it directly:
    /// copies the samples into `plain` (the buffer's own framebuffer, `width` by `height`) if
    /// drawing changed them since.
    pub fn resolve(&mut self, card: &impl Buffers, plain: u32, width: i32, height: i32) {
        if self.newer() != Newer::Samples {
            return;
        }
        if let Some(samples) = &self.samples {
            card.resolve(samples, plain, width, height);
        }
        self.newer = Some(Newer::Neither);
    }

    /// Notes that something wrote the buffer's texture directly (after [`Self::resolve`]), so the
    /// samples start from it at the next draw.
    pub fn written(&mut self) {
        if self.samples.is_some() {
            self.newer = Some(Newer::Texture);
        }
    }

    /// Resolves and deletes the samples, for a new level (the hotkey): the buffer gets new ones,
    /// with the new count, at its next draw. Buffers that share a depth all have to be cleared
    /// together, the owner last.
    pub fn clear(&mut self, card: &impl Buffers, plain: u32, width: i32, height: i32) {
        self.resolve(card, plain, width, height);
        if let Some(samples) = self.samples.take() {
            card.delete(samples);
        }
        self.failed = false;
        self.newer = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn levels_round_down_to_what_cards_offer() {
        assert_eq!([0, 1, 2, 3, 4, 5, 7, 8, 16, 100].map(step), [1, 1, 2, 2, 4, 4, 4, 8, 8, 8]);
        assert_eq!(step(-4), 1);
        // A card that offers 4 at most turns a request for 8 into 4, one with none into off.
        assert_eq!([16, 4, 1].map(|most| step(8.min(most))), [8, 4, 1]);
    }

    /// The hotkey goes off, 2x, 4x, 8x and round, skipping what the card doesn't offer.
    #[test]
    fn the_hotkey_steps_through_what_the_card_offers() {
        assert_eq!([1, 2, 4, 8].map(|current| next(current, 8)), [2, 4, 8, 1]);
        assert_eq!([1, 2, 4].map(|current| next(current, 4)), [2, 4, 1]);
        assert_eq!([1, 2].map(|current| next(current, 2)), [2, 1]);
        // None offered: it stays off.
        assert_eq!(next(1, 1), 1);
        // A level the card doesn't have (from a command line) starts again from off.
        assert_eq!(next(8, 4), 2);
    }

    #[test]
    fn the_launcher_row_and_the_command_line_name_the_same_levels() {
        assert_eq!([None, Some(0), Some(1), Some(2), Some(3), Some(9)].map(of_choice), [1, 1, 2, 4, 8, 1]);
        assert_eq!([1, 2, 3, 4, 8, 16].map(choice_of), [0, 1, 1, 2, 3, 3]);
        assert_eq!(LABELS[choice_of(4)], "4x");
        // The row steps both ways and round, through every level.
        assert_eq!([1, 2, 4, 8].map(|level| after(level, 0)), [2, 4, 8, 1]);
        assert_eq!([1, 2, 4, 8].map(|level| after(level, -1)), [8, 1, 2, 4]);
        assert_eq!(after(3, 1), 4);
        let arguments = |text: &str| text.split_whitespace().map(String::from).collect::<Vec<_>>();
        assert_eq!(from_arguments(&arguments("game --msaa=4")), Some(4));
        assert_eq!(from_arguments(&arguments("--msaa=6 --scale=2")), Some(4));
        assert_eq!(from_arguments(&arguments("--msaa=x")), None);
        assert_eq!(from_arguments(&arguments("--scale=2")), None);
    }

    #[test]
    fn the_hotkeys_note_names_the_level_and_the_key() {
        assert_eq!(note(4, 8, "F6"), "Anti-aliasing 4x (F6)");
        assert_eq!(note(1, 8, "F6"), "Anti-aliasing off (F6)");
        assert_eq!(note(1, 1, "F6"), "Anti-aliasing: this graphics card offers none (F6)");
    }

    /// A card that records what it was asked, and fails to make samples when told to.
    #[derive(Default)]
    struct Fake {
        calls: RefCell<Vec<String>>,
        refuse: bool,
    }

    impl Buffers for Fake {
        fn make(&self, shape: Shape, depth: Option<u32>) -> Result<Samples, u32> {
            self.calls.borrow_mut().push(format!("make {}x{} {} depth {depth:?}", shape.width, shape.height, shape.count));
            if self.refuse {
                return Err(0x8cd6);
            }
            let made = self.calls.borrow().len() as u32 * 10;
            Ok(Samples { framebuffer: made, color: made + 1, depth: depth.unwrap_or(made + 2), borrowed_depth: depth.is_some() })
        }
        fn resolve(&self, samples: &Samples, into: u32, _: i32, _: i32) {
            self.calls.borrow_mut().push(format!("resolve {} into {into}", samples.framebuffer));
        }
        fn delete(&self, samples: Samples) {
            self.calls.borrow_mut().push(format!("delete {} borrowed {}", samples.framebuffer, samples.borrowed_depth));
        }
    }

    impl Fake {
        fn take(&self) -> Vec<String> {
            std::mem::take(&mut self.calls.borrow_mut())
        }
    }

    const PLAIN: u32 = 7;

    fn shape(count: i32) -> Shape {
        Shape { width: 640, height: 480, count, far: 1.0 }
    }

    #[test]
    fn off_draws_into_the_buffer_itself_and_never_resolves() {
        let (card, mut buffer) = (Fake::default(), Multisampled::new());
        assert_eq!(buffer.drawing(&card, shape(1), PLAIN, None), Drawing { framebuffer: PLAIN, start_from_texture: false });
        buffer.resolve(&card, PLAIN, 640, 480);
        buffer.written();
        assert_eq!(buffer.newer(), Newer::Neither);
        assert!(card.take().is_empty());
    }

    /// The samples are made at the first draw and start from what the texture held; reading
    /// resolves once, and only after a draw.
    #[test]
    fn drawing_goes_to_the_samples_and_reading_resolves_once() {
        let (card, mut buffer) = (Fake::default(), Multisampled::new());
        let first = buffer.drawing(&card, shape(4), PLAIN, None);
        assert_eq!(first, Drawing { framebuffer: 10, start_from_texture: true });
        assert_eq!(buffer.drawing(&card, shape(4), PLAIN, None), Drawing { framebuffer: 10, start_from_texture: false });
        assert_eq!(buffer.newer(), Newer::Samples);
        buffer.resolve(&card, PLAIN, 640, 480);
        buffer.resolve(&card, PLAIN, 640, 480);
        assert_eq!(card.take(), ["make 640x480 4 depth None", "resolve 10 into 7"]);
        assert_eq!(buffer.newer(), Newer::Neither);
    }

    /// 2D written to the texture after the 3D: the next draw starts the samples from it, so the
    /// 2D isn't lost under the samples' older picture.
    #[test]
    fn a_direct_write_makes_the_next_draw_start_from_the_texture() {
        let (card, mut buffer) = (Fake::default(), Multisampled::new());
        buffer.drawing(&card, shape(2), PLAIN, None);
        buffer.resolve(&card, PLAIN, 640, 480);
        buffer.written();
        assert_eq!(buffer.newer(), Newer::Texture);
        // Nothing drawn since the write: there is nothing to resolve.
        buffer.resolve(&card, PLAIN, 640, 480);
        assert!(buffer.drawing(&card, shape(2), PLAIN, None).start_from_texture);
        assert_eq!(card.take(), ["make 640x480 2 depth None", "resolve 10 into 7"]);
    }

    #[test]
    fn a_card_that_cant_make_samples_draws_plainly_and_asks_once() {
        let card = Fake { refuse: true, ..Fake::default() };
        let mut buffer = Multisampled::new();
        for _ in 0..3 {
            assert_eq!(buffer.drawing(&card, shape(8), PLAIN, None), Drawing { framebuffer: PLAIN, start_from_texture: false });
        }
        assert_eq!(card.take(), ["make 640x480 8 depth None"]);
        // A new level asks again.
        buffer.clear(&card, PLAIN, 640, 480);
        buffer.drawing(&card, shape(4), PLAIN, None);
        assert_eq!(card.take(), ["make 640x480 4 depth None"]);
    }

    /// The hotkey: what was drawn goes into the texture before the samples go, and the next draw
    /// makes new ones with the new count, starting from the texture.
    #[test]
    fn a_new_level_keeps_the_picture_and_makes_new_samples() {
        let (card, mut buffer) = (Fake::default(), Multisampled::new());
        buffer.drawing(&card, shape(2), PLAIN, None);
        buffer.clear(&card, PLAIN, 640, 480);
        assert_eq!(buffer.newer(), Newer::Neither);
        assert_eq!(buffer.drawing(&card, shape(1), PLAIN, None).framebuffer, PLAIN);
        assert!(buffer.drawing(&card, shape(8), PLAIN, None).start_from_texture);
        assert_eq!(card.take(), ["make 640x480 2 depth None", "resolve 10 into 7", "delete 10 borrowed false", "make 640x480 8 depth None"]);
    }

    /// Glide's two buffers share one depth buffer: the second's samples use the first's depth,
    /// and only the first deletes it.
    #[test]
    fn a_shared_depth_is_deleted_by_its_owner_only() {
        let card = Fake::default();
        let (mut front, mut back) = (Multisampled::new(), Multisampled::new());
        front.drawing(&card, shape(4), PLAIN, None);
        let depth = front.depth();
        assert_eq!(depth, Some(12));
        back.drawing(&card, shape(4), PLAIN + 1, depth);
        assert_eq!(back.depth(), Some(12));
        assert_eq!((front.borrows_depth(), back.borrows_depth()), (false, true));
        back.clear(&card, PLAIN + 1, 640, 480);
        front.clear(&card, PLAIN, 640, 480);
        assert_eq!(
            card.take(),
            ["make 640x480 4 depth None", "make 640x480 4 depth Some(12)", "resolve 20 into 8", "delete 20 borrowed true", "resolve 10 into 7", "delete 10 borrowed false"]
        );
    }
}
