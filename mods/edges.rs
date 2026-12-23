//! The interface at the edges of a wide view, `LOLG.DAT` 1.30 with Glide (user, 2026-12-23:
//! "the ui elements not being on the edges doesn't feel right"; `docs/widescreen.md`).
//!
//! The portrait, the spell list, the bag and the equipment go to the right edge, a message
//! and the face beside it to the left one. The game still lays them out in its own 640
//! columns: the runtime moves what is drawn (`glide::draw_at_side`), and the code that
//! compares the pointer with a part of the interface gets the pointer moved back by as much.
//! Rooms, menus and the map have only those 640 columns, and nothing moves there.
//!
//! Names are the linked address plus 0xff0000, where the program is loaded.

use crate::code::*;
use recomp_runtime::host::{aspect, glide, glide::Side};
use recomp_runtime::Cpu;
use std::ops::Range;

/// The game's mouse in memory (`docs/formats.md`, "The mouse"). Its fields' places are
/// written down here only.
mod mouse {
    /// Where the pointer to it is, linked 0x19890d.
    pub const RECORD: u32 = 0x0118_890d;
    /// The first and last column the pointer goes to.
    pub const FIRST_COLUMN: u32 = 0x42b;
    pub const LAST_COLUMN: u32 = 0x42f;
}

const SCREEN_WIDTH: i32 = 640;

/// The code of the interface, from its frame function on (linked 0x3e29c to 0x59000). The
/// function for its clicks is before it: that compares the pointer with the world itself.
const INTERFACE: Range<u32> = 0x0102_e29c..0x0104_9000;
/// In it, the click on the face beside a message (linked 0x3f168).
const MESSAGE_CLICK: Range<u32> = 0x0102_f168..0x0102_f21c;
/// What keeps the picture under the pointer and puts it back (linked 0x10b6ec).
const UNDER_POINTER: Range<u32> = 0x010f_b6ec..0x010f_b8b0;

/// How far the part of the screen is moved whose code reads the pointer and goes on at
/// `returns_to`. `under_pointer` is how far the area under the pointer is.
fn moved_for(returns_to: u32, margin: i32, under_pointer: i32) -> i32 {
    if MESSAGE_CLICK.contains(&returns_to) {
        -margin
    } else if INTERFACE.contains(&returns_to) {
        margin
    } else if UNDER_POINTER.contains(&returns_to) {
        under_pointer
    } else {
        0
    }
}

fn margin(cpu: &Cpu) -> i32 {
    if glide::shows_wide_view(cpu) { aspect::margin() as i32 } else { 0 }
}

/// Runs a function of the game that draws a part of the interface at a side.
pub fn at_side(cpu: &mut Cpu, side: Side, original: fn(&mut Cpu)) {
    let before = glide::draw_at_side(cpu, side);
    original(cpu);
    glide::draw_at_side(cpu, before);
}

/// Lets the pointer go to the sides of a wide view. How far it goes now is up to the runtime
/// (`glide::pointer_columns`).
pub fn open_sides(cpu: &mut Cpu) {
    let (record, margin) = (cpu.r32(mouse::RECORD), aspect::margin() as i32);
    if record != 0 {
        cpu.w32(record + mouse::FIRST_COLUMN, -margin as u32);
        cpu.w32(record + mouse::LAST_COLUMN, (SCREEN_WIDTH - 1 + margin) as u32);
    }
}

/// The interface's click function gets the pointer's column as an argument, for its panels.
pub fn column_for_panels(cpu: &Cpu, x: u32) -> u32 {
    x.wrapping_sub(Side::Right.columns(margin(cpu)) as u32)
}

/// The pointer's column: linked 0x118a8d. The mouse's handler is 16-bit code and writes only
/// the lower half, so a column left of the first one comes out right here.
pub fn f_01108a8d(cpu: &mut Cpu) {
    let returns_to = cpu.r32(cpu.esp);
    o_01108a8d(cpu);
    let margin = margin(cpu);
    let moved = moved_for(returns_to, margin, glide::region_side(cpu).columns(margin));
    cpu.eax = (i32::from(cpu.eax as u16 as i16) - moved) as u32;
}

/// Draws the interface: linked 0x3e29c.
pub fn f_0102e29c(cpu: &mut Cpu) {
    at_side(cpu, Side::Right, o_0102e29c);
}

/// Draws a message: linked 0x3b294.
pub fn f_0102b294(cpu: &mut Cpu) {
    at_side(cpu, Side::Left, o_0102b294);
}

/// Draws the face beside a message: linked 0x4960c.
pub fn f_0103960c(cpu: &mut Cpu) {
    at_side(cpu, Side::Left, o_0103960c);
}

/// Keeps the picture under the pointer, or puts it back: linked 0x10b6ec. It cuts the area at
/// the screen's 640 columns, so it counts from the side the pointer is nearer to.
pub fn f_010fb6ec(cpu: &mut Cpu) {
    let keeps = cpu.r32(cpu.esp + 4) != 0;
    if keeps {
        let side = if glide::shows_wide_view(cpu) { Side::nearest(cpu.host.pointer.0 as i32) } else { Side::Middle };
        glide::set_region_side(cpu, side);
    }
    o_010fb6ec(cpu);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_of_the_interface_has_its_side() {
        // Return addresses of the pointer's readers: the dragged thing, the bag, a panel's
        // items, and the face beside a message.
        for reader in [0x0102_e452, 0x0104_35d8, 0x0104_7d45] {
            assert_eq!(moved_for(reader, 107, 0), 107);
        }
        assert_eq!(moved_for(0x0102_f175, 107, 0), -107);
        // The area in the view (linked 0x3e15d), mouse look, a menu, the pointer's picture.
        for reader in [0x0102_e162, 0x0108_b168, 0x0107_28e9, 0x010f_4f0d] {
            assert_eq!(moved_for(reader, 107, 107), 0);
        }
        // What is under the pointer: where that was kept.
        assert_eq!(moved_for(0x010f_b708, 107, -107), -107);
        // At 4:3, and in a room or a menu, nothing moves.
        for reader in [0x0102_e452, 0x0102_f175, 0x010f_b708] {
            assert_eq!(moved_for(reader, 0, 0), 0);
        }
    }
}
