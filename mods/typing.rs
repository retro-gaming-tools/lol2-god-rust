//! Letters typed into the game by the player's keyboard layout, `LOLG.DAT` 1.30.
//!
//! The game turns a key into a letter with the table of its own language, so in the English
//! version a German keyboard's Y and Z changed places in a save's name (user, 2026-12-22).
//! The runtime's `typing` knows the letter the key gives in the system's layout. Names are
//! the linked address plus 0xff0000, where the program is loaded.

use crate::code::*;
use recomp_runtime::host::typing;
use recomp_runtime::Cpu;

/// The letter of a key code: linked 0x121ced. The field for a save's name asks it.
pub fn f_01111ced(cpu: &mut Cpu) {
    o_01111ced(cpu);
    // The original has returned: its argument is at the top of the stack, which the
    // caller pops.
    if let Some(letter) = typing::letter(cpu.r32(cpu.esp)) {
        cpu.eax = cpu.eax & !0xff | letter as u32;
    }
}
