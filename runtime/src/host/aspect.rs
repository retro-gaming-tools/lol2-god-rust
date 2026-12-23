//! The picture's shape: 4:3 as the game showed itself on a monitor of its time, or wider.
//! Wider shows more of the world at the sides, nothing stretched: the game's 3D is drawn on
//! a canvas `canvas_width()` columns by 480 rows, and its 640 columns of 2D (interface,
//! menus, text) in the middle of it, `margin()` from the left. Findings: the port's
//! `docs/widescreen.md`.
//!
//! The game draws 640x400 pixels, and Glide stretches the 400 rows to 480, for a 4:3 monitor:
//! a pixel is 1.2 times as high as wide. A wider picture keeps that shape and has more columns,
//! so the interface, the menus and the map look as in the original (user, 2026-12-23: "like
//! the original"). An earlier build gave them square pixels, a fifth wider: round buttons, but
//! a wide face.
//!
//! Standard library only, and nothing of the game, so that it can move into
//! the shared host crate (`tools/recomp/host`) when a second port takes it.
//!
//! The choice comes from `RECOMP_ASPECT` (the loader sets it from the
//! launcher's *Aspect ratio* row or `--aspect=`), and is settled once, when
//! the window opens: `auto` takes the display's shape then.
//!
//! The launcher has a row for the shape and one for the size (user, 2026-12-23: "the user
//! should have the option to switch between widescreen and original 4:3 aspect ratio"):
//! `next_shape`, and `next_height` among the standard sizes of that shape. The original's
//! 640x480 is among those of 4:3 only (user, 2026-12-23).

use std::sync::OnceLock;

/// The choices, as the launcher shows them and `--aspect=` and `settings.ini`
/// name them.
pub const NAMES: [&str; 5] = ["4:3", "16:10", "16:9", "21:9", "Auto"];
/// The choice when none is given or saved: `Auto`, the display's own shape
/// (user, 2026-12-12: "the aspect ratio should be initially on auto"; it was
/// 4:3 until then). Without a display, as in headless runs, that is 4:3.
pub const DEFAULT: usize = 4;

/// The game's own width and height, in its pixels.
const GAME: (usize, usize) = (640, 480);
/// The rows the game draws, before Glide's stretch to 480.
const DRAWN_ROWS: f64 = 400.0;
/// The widest picture: 980 columns, just inside the 90 degrees (983 columns) that the game
/// cuts its walls and floors to. In a wider one the world ends before the picture's sides
/// (seen at 21:9, 2026-12-23). A wider display gets bars at the sides.
const WIDEST: f64 = 2.04;
/// The sizes of the "21:9" displays, which aren't quite 21:9 nor one shape:
/// 2560x1080 and 5120x2160 are 64:27, 3440x1440 is 43:18.
const SIZES_21_9: [(usize, usize); 3] = [(2560, 1080), (3440, 1440), (5120, 2160)];

/// The index into `NAMES` of a name, ignoring case; None for anything else.
pub fn index_of(name: &str) -> Option<usize> {
    NAMES.iter().position(|known| known.eq_ignore_ascii_case(name.trim()))
}

/// The picture's shape, width over height, for a choice and, for `Auto`, the
/// display's size: from 4:3 (also for anything narrower) to `WIDEST`, which "21:9" is past.
pub fn shape_for(index: usize, display: Option<(i32, i32)>) -> f64 {
    let shape = match NAMES.get(index).copied() {
        Some("16:10") => 16.0 / 10.0,
        Some("16:9") => 16.0 / 9.0,
        Some("21:9") => 64.0 / 27.0,
        Some("Auto") => match display {
            Some((width, height)) if width > 0 && height > 0 => width as f64 / height as f64,
            _ => 4.0 / 3.0,
        },
        _ => 4.0 / 3.0,
    };
    shape.clamp(4.0 / 3.0, WIDEST)
}

/// The shape of a choice drawn at this height: `shape_for`, but for "21:9"
/// the shape of its size at that height (3440x1440's is wider than the others).
pub fn shape_at(index: usize, height: usize, display: Option<(i32, i32)>) -> f64 {
    match SIZES_21_9.iter().find(|size| size.1 == height) {
        Some(&(width, height)) if NAMES.get(index) == Some(&"21:9") => (width as f64 / height as f64).min(WIDEST),
        _ => shape_for(index, display),
    }
}

/// A width for a height in this shape, rounded to an even number.
fn even_width(height: usize, shape: f64) -> usize {
    (height as f64 * shape / 2.0).round() as usize * 2
}

/// The width of the canvas, in game columns, for a shape: 480 times it, rounded to an even
/// number, but never below the game's 640. 16:10 has 768, 16:9 854 and the widest 980.
pub fn canvas_width_of(shape: f64) -> usize {
    even_width(GAME.1, shape).max(GAME.0)
}

/// The width of the canvas for a choice at its first height, for tests.
#[cfg(test)]
fn width_for(index: usize, display: Option<(i32, i32)>) -> usize {
    canvas_width_of(shape_for(index, display))
}

/// The heights the *3D resolution* row offers at each shape, so that each is
/// a standard size (user, 2026-12-12: "the standard 720p, 1080p, 1440 etc.";
/// 2026-12-13: 4:3 needs 1024x768, the Steam Deck is 1280x800). The width
/// follows from the shape (`pixel_width`).
/// 4:3: 640x480, 800x600, 1024x768, 1280x960, 1600x1200, 1920x1440 (the 3x of
/// earlier versions), 2048x1536, 2880x2160, 3840x2880.
const HEIGHTS_4_3: [usize; 9] = [480, 600, 768, 960, 1200, 1440, 1536, 2160, 2880];
/// 16:10: 1280x800 (the Steam Deck), 1440x900, 1680x1050, 1920x1200, 2560x1600.
const HEIGHTS_16_10: [usize; 5] = [800, 900, 1050, 1200, 1600];
/// 16:9: 1280x720, 1366x768, 1600x900, 1920x1080, 2560x1440, 3840x2160.
const HEIGHTS_16_9: [usize; 6] = [720, 768, 900, 1080, 1440, 2160];
/// "21:9": the displays' own sizes, `SIZES_21_9`.
const HEIGHTS_21_9: [usize; 3] = [SIZES_21_9[0].1, SIZES_21_9[1].1, SIZES_21_9[2].1];
/// The lowest and highest height drawn: the game's own and 6 times it.
pub const LOWEST: usize = 480;
pub const HIGHEST: usize = 2880;
/// A height setting that means the display's own (user, 2026-12-13: a fresh
/// start on the Steam Deck should get its 800, not 1440). What a fresh
/// start has, and what is saved until the player picks one.
pub const DISPLAY_HEIGHT: usize = 0;
/// The height for `DISPLAY_HEIGHT` when no display is known (headless runs):
/// 1920x1440 at 4:3, as the 3x of earlier versions.
pub const DEFAULT_HEIGHT: usize = 1440;

/// The display's size, once the launcher or the game window asked SDL for it.
static DISPLAY: OnceLock<(i32, i32)> = OnceLock::new();

/// Notes the display's size (the first one given counts).
pub fn set_display(display: Option<(i32, i32)>) {
    if let Some((width, height)) = display.filter(|(width, height)| *width > 0 && *height > 0) {
        let _ = DISPLAY.set((width, height));
    }
}

/// The display's size, if the launcher or the game window has been opened.
pub fn display() -> Option<(i32, i32)> {
    DISPLAY.get().copied()
}

/// `Auto`'s place in `NAMES`.
pub const AUTO: usize = 4;

/// The shapes in the order of the launcher's *Aspect ratio* row, with what it calls them.
const SHAPES: [(usize, &str); 5] = [(AUTO, "Auto"), (0, "4:3 (original)"), (2, "16:9"), (1, "16:10"), (3, "21:9")];

/// What the launcher calls a shape.
pub fn shape_name(index: usize) -> &'static str {
    SHAPES.iter().find(|shape| shape.0 == index).map_or("4:3 (original)", |shape| shape.1)
}

/// The *Aspect ratio* row's next shape, `step` along `SHAPES` (0, a click or Enter, is one
/// on), round from the end to the start.
pub fn next_shape(index: usize, step: i32) -> usize {
    let at = SHAPES.iter().position(|shape| shape.0 == index).unwrap_or(0) as i32;
    let step = if step == 0 { 1 } else { step };
    SHAPES[(at + step).rem_euclid(SHAPES.len() as i32) as usize].0
}

/// The height of the largest picture of this shape that fits the display, or the standard
/// one nearest `DEFAULT_HEIGHT` when no display is known.
fn display_height(index: usize, display: Option<(i32, i32)>) -> usize {
    match display.filter(|(width, height)| *width > 0 && *height > 0) {
        Some((width, height)) => {
            let fits = (height as f64).min(width as f64 / shape_for(index, display));
            (fits.round() as usize).clamp(LOWEST, HIGHEST)
        }
        None => nearest(&heights_for(index, None), DEFAULT_HEIGHT),
    }
}

fn nearest(heights: &[usize], wanted: usize) -> usize {
    *heights.iter().min_by_key(|height| height.abs_diff(wanted)).unwrap()
}

/// The standard heights of a shape, lowest first. For `Auto` the display's own, after the
/// lower ones of the shape most like the display's.
pub fn heights_for(index: usize, display: Option<(i32, i32)>) -> Vec<usize> {
    match NAMES.get(index).copied() {
        Some("16:10") => HEIGHTS_16_10.to_vec(),
        Some("16:9") => HEIGHTS_16_9.to_vec(),
        Some("21:9") => HEIGHTS_21_9.to_vec(),
        Some("Auto") if display.is_none() => vec![DEFAULT_HEIGHT],
        Some("Auto") => {
            let own = display_height(AUTO, display);
            let apart = |index: usize| (shape_for(index, None) - shape_for(AUTO, display)).abs();
            let like = (0..AUTO).min_by(|a, b| apart(*a).total_cmp(&apart(*b))).unwrap();
            let mut heights = heights_for(like, None);
            heights.retain(|height| *height < own);
            heights.push(own);
            heights
        }
        _ => HEIGHTS_4_3.to_vec(),
    }
}

/// The height drawn for a setting: `DISPLAY_HEIGHT` is as large as the display takes, any
/// other the nearest of the shape's standard heights.
pub fn fit_height(index: usize, display: Option<(i32, i32)>, wanted: usize) -> usize {
    if wanted == DISPLAY_HEIGHT { display_height(index, display) } else { nearest(&heights_for(index, display), wanted) }
}

/// What the *3D resolution* row offers for a shape: as large as the display takes
/// (`DISPLAY_HEIGHT`), the default, then the shape's standard heights.
fn height_choices(index: usize, display: Option<(i32, i32)>) -> Vec<usize> {
    let own = display_height(index, display);
    let mut heights = vec![DISPLAY_HEIGHT];
    // `Auto` ends with the display's own, which is the first here.
    heights.extend(heights_for(index, display).into_iter().filter(|height| index != AUTO || *height != own));
    heights
}

/// The *3D resolution* row's next height for a shape, `step` along `height_choices` from the
/// setting now (0, a click or Enter, is one on), round from the end to the start.
pub fn next_height(index: usize, display: Option<(i32, i32)>, wanted: usize, step: i32) -> usize {
    let all = height_choices(index, display);
    let drawn = fit_height(index, display, wanted);
    let at = if wanted == DISPLAY_HEIGHT { 0 } else { all.iter().position(|&height| height == drawn).unwrap_or(0) };
    let step = if step == 0 { 1 } else { step };
    all[(at as i32 + step).rem_euclid(all.len() as i32) as usize]
}

/// A height setting taken over to another shape: the nearest it offers.
pub fn height_in(index: usize, display: Option<(i32, i32)>, wanted: usize) -> usize {
    if wanted == DISPLAY_HEIGHT { DISPLAY_HEIGHT } else { fit_height(index, display, wanted) }
}

/// The size drawn, width and height, for a choice and a height setting.
pub fn size_for(index: usize, display: Option<(i32, i32)>, wanted: usize) -> (usize, usize) {
    let height = fit_height(index, display, wanted);
    (pixel_width(height, shape_at(index, height, display)), height)
}

/// The picture's width in its own pixels at this height and shape: 2560 for
/// 1440 at 16:9, where the canvas's 854 game pixels three times over would be 2562.
pub fn pixel_width(height: usize, shape: f64) -> usize {
    even_width(height, shape)
}

/// The choice this run was started with.
pub fn chosen() -> usize {
    std::env::var("RECOMP_ASPECT").ok().and_then(|name| index_of(&name)).unwrap_or(0)
}

/// The canvas's width in game pixels and its shape.
static CANVAS: OnceLock<(usize, f64)> = OnceLock::new();

/// The height asked for this run: `RECOMP_HEIGHT` (the loader sets it), or
/// the earlier `RECOMP_SCALE` 480 times over, or the display's own.
pub fn chosen_height() -> usize {
    let env = |name: &str| std::env::var(name).ok().and_then(|value| value.parse::<usize>().ok());
    env("RECOMP_HEIGHT").or(env("RECOMP_SCALE").map(|scale| scale * GAME.1)).unwrap_or(DISPLAY_HEIGHT)
}

/// Settles the canvas once, with the display's size for `Auto` (none when
/// there's no window, as in headless runs: 4:3 then) and, for "21:9", the
/// shape of the height drawn. Later calls change nothing. Returns the width.
pub fn settle(display: Option<(i32, i32)>) -> usize {
    set_display(display);
    CANVAS.get_or_init(|| {
        let display = display.or(self::display());
        let shape = shape_at(chosen(), fit_height(chosen(), display, chosen_height()), display);
        (canvas_width_of(shape), shape)
    }).0
}

/// The canvas's width in game columns: 640 for 4:3.
pub fn canvas_width() -> usize {
    settle(None)
}

/// The canvas's shape, width over height: exactly 16/9 for 16:9, which its
/// width in game columns (854) only comes near.
pub fn canvas_shape() -> f64 {
    settle(None);
    CANVAS.get().map_or(4.0 / 3.0, |canvas| canvas.1)
}

/// A pixel's width for its height, 16.16, among the 400 rows the game draws.
pub fn pixel_shape() -> u32 {
    pixel_shape_of(canvas_shape())
}

fn pixel_shape_of(shape: f64) -> u32 {
    (shape * DRAWN_ROWS / canvas_width_of(shape) as f64 * 65536.0) as u32
}

/// Where the game's 640 columns start on the canvas.
pub fn margin() -> usize {
    (canvas_width() - GAME.0) / 2
}

/// The margin of a canvas this wide, for code that has the width at hand
/// (and for tests, which can't settle the canvas twice).
pub fn margin_of(width: usize) -> usize {
    width.saturating_sub(GAME.0) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_choice_has_its_width() {
        let widths: Vec<usize> = (0..4).map(|index| width_for(index, None)).collect();
        assert_eq!(widths, [640, 768, 854, 980]);
        assert_eq!(width_for(99, None), 640, "an unknown choice is 4:3");
        // Each "21:9" size stops at the widest.
        for height in [1080, 1440, 2160] {
            assert_eq!(canvas_width_of(shape_at(3, height, None)), 980);
        }
    }

    #[test]
    fn auto_takes_the_display_from_4_3_to_the_widest() {
        let auto = index_of("auto").unwrap();
        assert_eq!(width_for(auto, Some((1920, 1080))), 854);
        assert_eq!(width_for(auto, Some((2560, 1600))), 768);
        assert_eq!(width_for(auto, Some((1024, 768))), 640);
        assert_eq!(width_for(auto, Some((3440, 1440))), 980);
        // A portrait or square display keeps 4:3, a 32:9 one stops at the widest.
        assert_eq!(width_for(auto, Some((1080, 1920))), 640);
        assert_eq!(width_for(auto, Some((5120, 1440))), 980);
        // No display (headless): 4:3.
        assert_eq!(width_for(auto, None), 640);
        assert_eq!(width_for(auto, Some((0, 0))), 640);
    }

    #[test]
    fn names_are_read_in_any_case() {
        assert_eq!(index_of("16:9"), Some(2));
        assert_eq!(index_of(" AUTO "), Some(4));
        assert_eq!(index_of("32:9"), None);
    }

    #[test]
    fn each_shape_offers_its_standard_sizes() {
        let sizes = |index: usize, display: Option<(i32, i32)>| -> Vec<(usize, usize)> {
            heights_for(index, display).iter().map(|&height| size_for(index, display, height)).collect()
        };
        // 4:3 with 1024x768 (user, 2026-12-13).
        assert_eq!(sizes(0, None), [(640, 480), (800, 600), (1024, 768), (1280, 960), (1600, 1200), (1920, 1440), (2048, 1536), (2880, 2160), (3840, 2880)]);
        assert_eq!(sizes(1, None), [(1280, 800), (1440, 900), (1680, 1050), (1920, 1200), (2560, 1600)]);
        assert_eq!(sizes(2, None), [(1280, 720), (1366, 768), (1600, 900), (1920, 1080), (2560, 1440), (3840, 2160)]);
        // "21:9", from settings only: its heights, as wide as the game can fill.
        assert_eq!(sizes(3, None), [(2204, 1080), (2938, 1440), (4406, 2160)]);
        // Auto is the display's own size, and the lower standard ones of its shape.
        let deck = Some((1280, 800));
        assert_eq!(sizes(4, deck), [(1280, 800)]);
        assert_eq!(size_for(4, deck, 1440), (1280, 800));
        assert_eq!(sizes(4, Some((1920, 1080))), [(1280, 720), (1366, 768), (1600, 900), (1920, 1080)]);
        // An 8K display's height is past the highest drawn.
        assert_eq!(heights_for(4, Some((7680, 4320))).last(), Some(&HIGHEST));
    }

    #[test]
    fn a_fresh_start_draws_at_the_displays_size() {
        let auto = index_of("auto").unwrap();
        assert_eq!(auto, AUTO);
        let deck = Some((1280, 800));
        // The Steam Deck (user, 2026-12-13: it got 1440p).
        assert_eq!(size_for(auto, deck, DISPLAY_HEIGHT), (1280, 800));
        assert_eq!(size_for(auto, Some((2560, 1440)), DISPLAY_HEIGHT), (2560, 1440));
        // The "21:9" displays and wider ones as wide as the game can fill, a portrait one at 4:3.
        assert_eq!(size_for(auto, Some((3440, 1440)), DISPLAY_HEIGHT), (2938, 1440));
        assert_eq!(size_for(auto, Some((2560, 1080)), DISPLAY_HEIGHT), (2204, 1080));
        assert_eq!(size_for(auto, Some((5120, 1440)), DISPLAY_HEIGHT), (2938, 1440));
        assert_eq!(size_for(auto, Some((1080, 1920)), DISPLAY_HEIGHT), (1080, 810));
        // A chosen shape: as large as the display takes it.
        assert_eq!(size_for(0, Some((1920, 1080)), DISPLAY_HEIGHT), (1440, 1080));
        assert_eq!(size_for(0, deck, DISPLAY_HEIGHT), (1066, 800));
        assert_eq!(size_for(1, deck, DISPLAY_HEIGHT), (1280, 800));
        assert_eq!(size_for(2, deck, DISPLAY_HEIGHT), (1280, 720));
        assert_eq!(size_for(3, Some((1920, 1080)), DISPLAY_HEIGHT), (1920, 941));
        // No display (headless): 1920x1440 at 4:3, as before.
        assert_eq!(size_for(auto, None, DISPLAY_HEIGHT), (1920, 1440));
        assert_eq!(size_for(0, None, DISPLAY_HEIGHT), (1920, 1440));
        // A chosen height stays where it is offered, and goes to the nearest elsewhere.
        assert_eq!(size_for(0, None, 768), (1024, 768));
        assert_eq!(size_for(1, None, 768), (1280, 800));
        // Earlier versions' scale=5 (2400 high).
        assert_eq!(fit_height(0, None, 2400), 2160);
    }

    /// The *Aspect ratio* row (user, 2026-12-23: "4:3 (original), 16:9, 16:10, 21:9").
    #[test]
    fn the_shapes_follow_each_other_round() {
        let mut index = DEFAULT;
        let mut shown = Vec::new();
        for _ in 0..5 {
            shown.push(shape_name(index));
            index = next_shape(index, 1);
        }
        assert_eq!(shown, ["Auto", "4:3 (original)", "16:9", "16:10", "21:9"]);
        assert_eq!(index, DEFAULT);
        assert_eq!(next_shape(AUTO, 0), 0, "a click is one on");
        assert_eq!(next_shape(AUTO, -1), 3);
        // Every shape has its place in the row.
        assert!((0..NAMES.len()).all(|index| SHAPES.iter().any(|shape| shape.0 == index)));
    }

    #[test]
    fn the_sizes_are_the_shapes_own() {
        let full_hd = Some((1920, 1080));
        let steps = |index: usize, display: Option<(i32, i32)>| -> Vec<usize> {
            let mut wanted = DISPLAY_HEIGHT;
            let mut seen = Vec::new();
            loop {
                wanted = next_height(index, display, wanted, 1);
                seen.push(wanted);
                if wanted == DISPLAY_HEIGHT {
                    return seen;
                }
            }
        };
        assert_eq!(steps(0, full_hd), [480, 600, 768, 960, 1200, 1440, 1536, 2160, 2880, DISPLAY_HEIGHT]);
        assert_eq!(steps(2, full_hd), [720, 768, 900, 1080, 1440, 2160, DISPLAY_HEIGHT]);
        // Auto: smaller than the display, for a slow machine, and not its own twice.
        assert_eq!(steps(AUTO, full_hd), [720, 768, 900, DISPLAY_HEIGHT]);
        // Nothing smaller among the standard ones, or no display known: only its own.
        assert_eq!(steps(AUTO, Some((1280, 800))), [DISPLAY_HEIGHT]);
        assert_eq!(steps(AUTO, None), [DISPLAY_HEIGHT]);
        assert_eq!(next_height(0, full_hd, DISPLAY_HEIGHT, -1), 2880);
        assert_eq!(next_height(0, full_hd, DISPLAY_HEIGHT, 0), 480, "a click is one on");
        // A setting the list doesn't hold as such starts from its nearest.
        assert_eq!(next_height(0, full_hd, 700, 1), 960);
        // Another shape takes the nearest of its own, and the display's stays the display's.
        assert_eq!(height_in(1, full_hd, 1080), 1050);
        assert_eq!(height_in(1, full_hd, DISPLAY_HEIGHT), DISPLAY_HEIGHT);
    }

    /// User, 2026-12-23: "640 x 480 (original) should only be available" at its own shape.
    #[test]
    fn the_originals_size_is_only_in_4_3() {
        for display in [None, Some((1920, 1080)), Some((1280, 800)), Some((3440, 1440))] {
            assert_eq!(next_height(0, display, DISPLAY_HEIGHT, 1), LOWEST);
            assert_eq!(size_for(0, display, LOWEST), (640, 480));
            for index in 1..NAMES.len() {
                assert!(!height_choices(index, display).contains(&LOWEST), "{index}");
                // Taken over from 4:3, it becomes one of the new shape's.
                assert_ne!(size_for(index, display, height_in(index, display, LOWEST)), (640, 480));
            }
        }
    }

    #[test]
    fn the_world_is_projected_for_the_pixels_shape() {
        // 4:3 is the game's own number, so its picture stays the same to the bit.
        assert_eq!(pixel_shape_of(4.0 / 3.0), 0xd555);
        // Any other picture has the same pixels, but for the canvas's even width.
        for shape in [1.5, 16.0 / 10.0, 16.0 / 9.0, WIDEST] {
            assert!(pixel_shape_of(shape).abs_diff(0xd555) < 0x40, "{shape}: {:#x}", pixel_shape_of(shape));
        }
        // Half the widest picture stays inside 45 degrees: 491.5 columns, the horizontal focal
        // length (0x1eb.85c4 in the first level).
        assert!(canvas_width_of(WIDEST) as f64 / 2.0 < 491.5);
    }

    #[test]
    fn the_game_sits_in_the_middle() {
        assert_eq!(margin_of(640), 0);
        assert_eq!(margin_of(854), 107);
        assert_eq!(margin_of(980), 170);
    }
}
