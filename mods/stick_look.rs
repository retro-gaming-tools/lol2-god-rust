//! Looking around with the controller's right stick, `LOLG.DAT` 1.30.
//!
//! The option *Mouse Movement Mode* decides how the game's mouse look reads the pointer.
//! Linear: its distance from the middle is a turning speed, which suits a stick, and a
//! yellow dot shows where it is. Non-linear: the pointer is put back in the middle at
//! every reading, so the view follows the mouse's movement, and a held stick turned the
//! view in small steps (user, 2026-12-22).
//!
//! Up and down Linear has no speed: the pointer's distance is the angle itself, so a held
//! stick tilted the view a little and then stopped, far from where the game's keys get
//! (user, 2026-12-22), and turning sideways levelled it again. Non-linear and the keys add
//! to the angle, up to a limit. So does the stick: the angle is put back after the game's
//! own look, plus what the stick was pushed (`controller::tilt`).
//!
//! While the stick looks around, the function that turns the view sees Linear, and the
//! ones that choose and draw the pointer's picture see Non-linear, which has no dot. The
//! option itself is back as it was when they return, so the mouse keeps the player's mode.
//!
//! Names are the linked address plus 0xff0000, where the program is loaded.

use crate::code::*;
use crate::mods::player_view as view;
use recomp_runtime::host::controller;
use recomp_runtime::Cpu;

/// *Mouse Movement Mode* in memory (linked 0x1a239e): a byte.
const MOUSE_MODE: u32 = 0x0119_239e;
const LINEAR: u8 = 0;
const NON_LINEAR: u8 = 1;
/// *Mouse Y Axis* reversed (linked 0x1a239d): a byte.
const MOUSE_REVERSED: u32 = 0x0119_239d;

fn with_mode(cpu: &mut Cpu, mode: u8, original: fn(&mut Cpu)) {
    if !controller::stick_looks(cpu) {
        return original(cpu);
    }
    let chosen = cpu.r8(MOUSE_MODE);
    cpu.w8(MOUSE_MODE, mode);
    original(cpu);
    cpu.w8(MOUSE_MODE, chosen);
}

/// Moves and turns an actor, the player too: linked 0x9968c, reads the mode at 0x9b0ef.
pub fn f_0108968c(cpu: &mut Cpu) {
    let tilt = cpu.r32(view::TILT) as i32;
    with_mode(cpu, LINEAR, o_0108968c);
    if controller::stick_looks(cpu) {
        let (limit, reversed) = (cpu.r32(view::TILT_LIMIT) as i32 >> 16, cpu.r8(MOUSE_REVERSED) != 0);
        let tilt = controller::tilt(cpu, tilt, limit, reversed);
        cpu.w32(view::TILT, tilt as u32);
    }
}

/// The pointer's picture as it is now: linked 0x7374c.
pub fn f_0106374c(cpu: &mut Cpu) {
    with_mode(cpu, NON_LINEAR, o_0106374c);
}

/// Chooses the pointer's picture: linked 0x737c4.
pub fn f_010637c4(cpu: &mut Cpu) {
    with_mode(cpu, NON_LINEAR, o_010637c4);
}

/// Draws the pointer over the level: linked 0x73ce0.
pub fn f_01063ce0(cpu: &mut Cpu) {
    with_mode(cpu, NON_LINEAR, o_01063ce0);
}
