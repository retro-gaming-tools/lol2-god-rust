//! The player's view in memory, `LOLG.DAT` 1.30, for every mod that reads or changes it
//! (`docs/formats.md`, "The view"). Its fields' places are written down here only.
//!
//! Addresses are the linked ones plus 0xff0000, where the program is loaded.

use recomp_runtime::Cpu;

/// The view itself, linked 0x1a27a4.
pub const VIEW: u32 = 0x0119_27a4;
/// The rectangle as it was asked for: x, y, width, height.
pub const RECTANGLE: u32 = VIEW + 0x3d;
const RECTANGLE_WIDTH: u32 = VIEW + 0x45;
/// The part of the screen's bitmap it draws to (`bitmap`).
pub const BITMAP: u32 = VIEW + 0x4d;
/// Where it looks, 0x10000 to a full turn; the upper half counts turns.
pub const HEADING: u32 = VIEW + 0x81;
/// The most it tilts either way, in the upper half.
pub const TILT_LIMIT: u32 = VIEW + 0x90;
/// What setting the angles answered, a word.
pub const ANGLES_ANSWER: u32 = VIEW + 0x92;
pub const FIELD_OF_VIEW: u32 = VIEW + 0x509;
/// How far it is tilted: 0 is level, more looks further down.
pub const TILT: u32 = VIEW + 0x50d;

/// The places in a bitmap, or in a part of another one.
pub mod bitmap {
    pub const PIXELS: u32 = 0x0;
    pub const WIDTH: u32 = 0x4;
    pub const HEIGHT: u32 = 0x8;
    /// From a row's end to the next one's start.
    pub const GAP: u32 = 0xc;
    pub const X: u32 = 0x10;
}

/// The first column and the width of what the view draws to.
pub fn columns(cpu: &Cpu) -> (i32, i32) {
    (cpu.r32(BITMAP + bitmap::X) as i32, cpu.r32(BITMAP + bitmap::WIDTH) as i32)
}

/// Changes them, and with them where a row starts and ends in memory. The rectangle asked
/// for stays.
pub fn set_columns(cpu: &mut Cpu, x: i32, width: i32) {
    let (old_x, old_width) = columns(cpu);
    let pixels = cpu.r32(BITMAP + bitmap::PIXELS);
    let gap = cpu.r32(BITMAP + bitmap::GAP);
    cpu.w32(BITMAP + bitmap::PIXELS, pixels.wrapping_add((x - old_x) as u32));
    cpu.w32(BITMAP + bitmap::GAP, gap.wrapping_sub((width - old_width) as u32));
    cpu.w32(BITMAP + bitmap::X, x as u32);
    cpu.w32(BITMAP + bitmap::WIDTH, width as u32);
}

/// The same for the rectangle asked for.
pub fn set_rectangle_columns(cpu: &mut Cpu, x: i32, width: i32) {
    cpu.w32(RECTANGLE, x as u32);
    cpu.w32(RECTANGLE_WIDTH, width as u32);
}
