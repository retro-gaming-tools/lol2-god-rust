//! A wider view of the world, `LOLG.DAT` 1.30 with Glide (`docs/widescreen.md`).
//!
//! The view's rectangle starts left of the screen's first column and ends right of its last
//! one, the same distance: its middle stays column 320, and the world, the interface and the
//! pointer keep sharing the game's 640 columns. The runtime draws those in the middle of its
//! wider canvas (`host::aspect::margin`). The interface then goes to the edges (`edges.rs`).
//!
//! The focal length stays the one of 640 columns, for pixels of the canvas's shape: more is
//! seen at the sides, nothing is stretched. Only the lizard's wide field of view is limited, to
//! what the engine can draw. What isn't the world but is laid out by the view's width (the
//! hand, the areas the pointer is compared with) sees the game's own 640 columns meanwhile.
//!
//! Names are the linked address plus 0xff0000, where the program is loaded.

use crate::code::*;
use crate::mods::{edges, player_view as view};
use recomp_runtime::host::{aspect, controller, glide, glide::Side};
use recomp_runtime::Cpu;

const SCREEN_WIDTH: i32 = 640;
/// The rows the game counts, whatever the canvas has.
const SCREEN_ROWS: i32 = 400;

/// The renderer in use, a table of functions (linked 0x18e890), and Glide's (0x185da4).
const RENDERER: u32 = 0x0117_e890;
const GLIDE_RENDERER: u32 = 0x0117_5da4;
/// Its entry that takes the view's edges.
const RENDERER_SET_EDGES: u32 = 0x8;

/// Sets the projection's rectangle from a bitmap (linked 0xf9a80), and its angles and focal
/// lengths (0xf9b5c).
const SET_PROJECTION: u32 = 0x010e_9a80;
const SET_ANGLES: u32 = 0x010e_9b5c;
/// Three times the columns the focal lengths are made for, a word (linked 0x27e43c).
const FOCAL_COLUMNS: u32 = 0x0126_e43c;
/// A pixel's width for its height, 16.16, which the horizontal focal length is divided by
/// (linked 0x27e4dc). The game has 0xd555 with Glide, right for 640x400 on a 4:3 monitor;
/// the canvas's even width makes it a little different.
const PIXEL_SHAPE: u32 = 0x0126_e4dc;
/// The bitmap of the game's screen in memory, a pointer (linked 0x1a23f0).
const SCREEN_PICTURE: u32 = 0x0119_23f0;
/// The bitmap the projection was last set from (linked 0x27e440).
const PROJECTION_BITMAP: u32 = 0x0126_e440;

/// The view's first column and width on a canvas with this margin, for a rectangle the game
/// asks for: the whole screen's width, or the wide view itself, put back after a small picture
/// was drawn. Any other rectangle stays as it is.
fn wide_columns(asked: (i32, i32), margin: i32) -> Option<(i32, i32)> {
    let wide = (-margin, SCREEN_WIDTH + 2 * margin);
    (margin > 0 && (asked == (0, SCREEN_WIDTH) || asked == wide)).then_some(wide)
}

/// Whether a picture of this size, drawn from the first column and row, hides all of the screen.
fn hides_the_screen(width: i32, height: i32) -> bool {
    width >= SCREEN_WIDTH && height >= SCREEN_ROWS
}

/// The widest field of view for a view of `width` columns. The engine cuts the world at 45
/// degrees to each side, so the focal length must reach half the view, and a column more for
/// rounding. The human has 600 and the beast 500, but the lizard 700: at 16:9 the world ended
/// 5 columns before each edge, at 21:9 68, with an earlier picture beside it.
fn widest_field(width: i32, pixel_shape: u32) -> u32 {
    let reach = (width / 2 + 1) as u64;
    (((3 * SCREEN_WIDTH as u64 * 128) << 16) / (reach * pixel_shape as u64)) as u32
}

/// The heading the sky is drawn with. It goes 640 columns for each quarter of a turn's
/// 0x4000 (25.6 of a turn's 0x10000 a column) from the view's first column, which is `margin`
/// columns further left.
fn sky_heading(heading: u32, margin: i32) -> u32 {
    (heading & 0xffff).wrapping_sub((margin as u32 * 256 + 5) / 10) & 0xffff
}

/// Calls a function of the game with these arguments, which it leaves to the caller to clear.
/// Where the replaced function returned to stays known: its caller compares it, and with
/// another address there every function up to the program's start returns, which ends the game.
pub fn call(cpu: &mut Cpu, address: u32, arguments: &[u32]) -> u32 {
    let (stack, returned_to) = (cpu.esp, cpu.returned_to);
    for argument in arguments.iter().rev() {
        cpu.push(*argument);
    }
    cpu.push(0);
    cpu.call(address);
    (cpu.esp, cpu.returned_to) = (stack, returned_to);
    cpu.eax
}

/// Whether the view is wider than the screen now.
fn is_wide(cpu: &Cpu) -> bool {
    cpu.r32(RENDERER) == GLIDE_RENDERER && view::columns(cpu).0 < 0
}

/// Runs a function with the view as wide as the game knows it.
fn with_game_columns(cpu: &mut Cpu, original: fn(&mut Cpu)) {
    if !is_wide(cpu) {
        return original(cpu);
    }
    let (x, width) = view::columns(cpu);
    view::set_columns(cpu, 0, SCREEN_WIDTH);
    original(cpu);
    // Unless it set another view itself.
    if view::columns(cpu) == (0, SCREEN_WIDTH) {
        view::set_columns(cpu, x, width);
    }
}

/// Sets a view's rectangle: linked 0xa731c.
pub fn f_0109731c(cpu: &mut Cpu) {
    let (object, rectangle) = (cpu.r32(cpu.esp + 4), cpu.r32(cpu.esp + 8));
    let asked = (cpu.r32(rectangle + view::bitmap::X) as i32, cpu.r32(rectangle + view::bitmap::WIDTH) as i32);
    o_0109731c(cpu);
    if object != view::VIEW || cpu.r32(RENDERER) != GLIDE_RENDERER {
        return;
    }
    let Some((x, width)) = wide_columns(asked, aspect::margin() as i32) else { return };
    // The original cuts the rectangle at the screen's edges, so the rest of its work is done
    // again with the wide one.
    set_view(cpu, x, width);
}

/// Gives the player's view other columns, and does what the original does after that.
fn set_view(cpu: &mut Cpu, x: i32, width: i32) {
    view::set_rectangle_columns(cpu, x, width);
    view::set_columns(cpu, x, width);
    call(cpu, SET_PROJECTION, &[view::BITMAP, 0]);
    let field_of_view = cpu.r32(view::FIELD_OF_VIEW);
    let answer = call(cpu, SET_ANGLES, &[0, 0, 0, 0, 0, field_of_view]);
    cpu.w16(view::ANGLES_ANSWER, answer as u16);
    let set_edges = cpu.r32(cpu.r32(RENDERER) + RENDERER_SET_EDGES);
    if set_edges != 0 {
        call(cpu, set_edges, &[view::RECTANGLE]);
    }
}

/// Draws a view: linked 0xa7648. For a saved game's small picture the game sets the view
/// while Glide is the renderer and then draws it with the software renderer, into a picture
/// in memory of 640 columns. The wide view would be drawn past its edges, over other data.
pub fn f_01097648(cpu: &mut Cpu) {
    let (x, width) = view::columns(cpu);
    if cpu.r32(cpu.esp + 4) != view::VIEW || cpu.r32(RENDERER) == GLIDE_RENDERER || x >= 0 {
        return o_01097648(cpu);
    }
    set_view(cpu, 0, SCREEN_WIDTH);
    o_01097648(cpu);
    set_view(cpu, x, width);
}

/// Sets the projection from a bitmap: linked 0xf9a80. Also called to put the player's view back
/// after another one or a mirror was drawn, so its focal length is corrected here.
pub fn f_010e9a80(cpu: &mut Cpu) {
    let bitmap = cpu.r32(cpu.esp + 4);
    o_010e9a80(cpu);
    if cpu.r32(RENDERER) != GLIDE_RENDERER {
        return;
    }
    cpu.w32(PIXEL_SHAPE, aspect::pixel_shape());
    if bitmap == view::BITMAP && is_wide(cpu) {
        cpu.w16(FOCAL_COLUMNS, 3 * SCREEN_WIDTH as u16);
    }
}

/// Sets the projection's angles and focal lengths: linked 0xf9b5c. The sixth argument is the
/// field of view.
pub fn f_010e9b5c(cpu: &mut Cpu) {
    if is_wide(cpu) && cpu.r32(PROJECTION_BITMAP) == view::BITMAP {
        let (argument, width) = (cpu.esp + 24, view::columns(cpu).1);
        let field = cpu.r32(argument).min(widest_field(width, cpu.r32(PIXEL_SHAPE)));
        cpu.w32(argument, field);
    }
    o_010e9b5c(cpu);
}

/// Draws the world in the view: linked 0xa9e1c.
pub fn f_01099e1c(cpu: &mut Cpu) {
    if is_wide(cpu) {
        glide::drew_wide_view(cpu);
        edges::open_sides(cpu);
    }
    o_01099e1c(cpu);
}

/// Fades the view's rectangle: linked 0x104fb8. Frames of a fade have the world of the
/// frames before them.
pub fn f_010f4fb8(cpu: &mut Cpu) {
    if is_wide(cpu) {
        glide::drew_wide_view(cpu);
    }
    o_010f4fb8(cpu);
}

/// Draws the game's screen in memory over the whole screen, in tiles without see-through
/// pixels: linked 0x1046d8. The picture between two levels comes this way in the frame in
/// which the next level was drawn: the level and its interface stayed at the sides.
pub fn f_010f46d8(cpu: &mut Cpu) {
    let picture = cpu.r32(SCREEN_PICTURE);
    if hides_the_screen(cpu.r32(picture + view::bitmap::WIDTH) as i32, cpu.r32(picture + view::bitmap::HEIGHT) as i32) {
        glide::covered_wide_view(cpu);
    }
    o_010f46d8(cpu);
}

/// Draws the sky in a part of the view: linked 0xfe60c. Its picture is stretched to the
/// view's width and starts at its first column.
pub fn f_010ee60c(cpu: &mut Cpu) {
    if !is_wide(cpu) {
        return o_010ee60c(cpu);
    }
    let (heading, (x, width)) = (cpu.r32(view::HEADING), view::columns(cpu));
    cpu.w32(view::HEADING, sky_heading(heading, -x));
    cpu.w32(view::BITMAP + view::bitmap::WIDTH, SCREEN_WIDTH as u32);
    o_010ee60c(cpu);
    cpu.w32(view::BITMAP + view::bitmap::WIDTH, width as u32);
    cpu.w32(view::HEADING, heading);
}

/// Draws a picture laid out for the whole view, such as the hand: linked 0xff79c. It stays in
/// the middle, also when the interface's frame function draws it.
pub fn f_010ef79c(cpu: &mut Cpu) {
    edges::at_side(cpu, Side::Middle, |cpu| with_game_columns(cpu, o_010ef79c));
}

/// A click, for the interface: linked 0x3e0bc. It offers the click to the panels, which are at
/// the right edge, with the pointer's column from its third argument. Then it compares the
/// pointer with an area in the middle of the view, for a thing used on the player, and reads
/// the view at 0x3e173. (0x3f0ac does the same, but nothing calls it.) It returns whether the
/// interface took the click; the world gets the others, but for a controller's that puts an item
/// away.
pub fn f_0102e0bc(cpu: &mut Cpu) {
    let button = cpu.r32(cpu.esp + 8);
    let argument = cpu.esp + 12;
    let x = cpu.r32(argument);
    cpu.w32(argument, edges::column_for_panels(cpu, x));
    with_game_columns(cpu, o_0102e0bc);
    let taken = cpu.eax != 0;
    if controller::clicked(cpu, button, taken) {
        cpu.eax = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The horizontal focal length in columns, 16.16, as the game computes it for a field of
    /// view (linked 0xf9ba2).
    fn focal_length(field: u32, pixel_shape: u32) -> u32 {
        let vertical = (((3 * SCREEN_WIDTH as u64) << 16) / field as u64) << 7;
        ((vertical << 16) / pixel_shape as u64) as u32
    }

    #[test]
    fn only_a_view_of_the_whole_width_becomes_wider() {
        // 16:9 is 854 columns: 107 more on each side.
        assert_eq!(wide_columns((0, 640), 107), Some((-107, 854)));
        // Put back after a saved game's small picture.
        assert_eq!(wide_columns((-107, 854), 107), Some((-107, 854)));
        // Smaller views of the option Viewport Size, a small picture, and 4:3.
        for asked in [(32, 576), (78, 484), (0, 160)] {
            assert_eq!(wide_columns(asked, 107), None);
        }
        assert_eq!(wide_columns((0, 640), 0), None);
    }

    /// The next level showed beside the picture between two levels (user, 2026-12-23).
    #[test]
    fn a_picture_over_the_whole_screen_hides_the_view() {
        assert!(hides_the_screen(640, 400));
        for (width, height) in [(320, 200), (640, 350), (256, 400)] {
            assert!(!hides_the_screen(width, height), "{width}x{height}");
        }
    }

    /// A new game at 16:9 had strips of an earlier picture at the edges (user, 2026-12-23).
    #[test]
    fn the_world_reaches_the_edges_in_every_form() {
        let (human, beast, lizard) = (600, 500, 700);
        // 16:10, 16:9 and 21:9, with their pixels' shapes.
        for (width, shape) in [(768, 0xd555), (854, 0xd52a), (980, 0xd528)] {
            let limited = |field: u32| field.min(widest_field(width, shape));
            for field in [human, beast, lizard] {
                assert!(focal_length(limited(field), shape) >= (width as u32 / 2) << 16, "{field} {width}");
            }
            // The human and the beast see what they do at 4:3, and more at the sides.
            assert_eq!((limited(human), limited(beast)), (human, beast));
        }
        // The lizard's own is kept where it fits.
        assert_eq!(lizard.min(widest_field(768, 0xd555)), lizard);
        assert!(focal_length(lizard, 0xd52a) < 427 << 16);
        assert_eq!((widest_field(854, 0xd52a), widest_field(980, 0xd528)), (689, 601));
    }

    #[test]
    fn the_skys_middle_stays_where_it_was() {
        // The picture's column (16.16) at a screen column, as the game computes it.
        let at = |heading: u32, first: i32, x: i32| (heading as i64 & 0xffff) * 1280 + (x - first) as i64 * 0x8000;
        let whole_turn = 0x10000 * 1280;
        for heading in [0, 100, 0x4000, 0xffff, 0x7_1234] {
            for margin in [107, 170] {
                let (game, wide) = (at(heading, 0, 320), at(sky_heading(heading, margin), -margin, 320));
                // Within half a column of the picture, whichever turn it is counted in.
                let apart = (wide - game).rem_euclid(whole_turn);
                assert!(apart.min(whole_turn - apart) < 0x8000, "{heading:#x} {margin}: {apart:#x}");
            }
        }
    }
}
