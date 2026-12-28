//! The player's record in memory, `LOLG.DAT` 1.30 (`docs/formats.md`, "The mouse"), for the
//! runtime and the mods. Its fields' places are written down here only.
//!
//! Addresses are the linked ones plus 0xff0000, where the program is loaded.

use crate::cpu::Cpu;

/// The record itself, linked 0x1a2574.
pub const PLAYER: u32 = 0x0119_2574;
/// The thing in the world the player holds or drags, or 0.
const HELD_OBJECT: u32 = PLAYER + 0x85;
/// How far the player turns this frame, 0x10000 to a full turn: a word, added to the heading.
const TURN: u32 = PLAYER + 0x20a;
/// A byte of flags.
const STATE: u32 = PLAYER + 0x227;
/// Keys count and the turn is applied: not so in a scene.
const IN_CONTROL: u8 = 0x40;
/// What the mouse does, a byte of flags.
const MOUSE: u32 = PLAYER + 0x229;
/// The mouse turns the view and walks.
pub const MOUSE_WALKS: u8 = 0x4;
/// The mouse turns and tilts the view.
pub const MOUSE_LOOKS: u8 = 0x8;

/// The item in the hero's hand, which the pointer shows, or 0 (linked 0x1a3c57).
const ITEM_IN_HAND: u32 = 0x0119_3c57;

pub fn has_item_in_hand(cpu: &Cpu) -> bool {
    cpu.r32(ITEM_IN_HAND) != 0
}

pub fn holds_object(cpu: &Cpu) -> bool {
    cpu.r32(HELD_OBJECT) != 0
}

pub fn in_control(cpu: &Cpu) -> bool {
    cpu.r8(STATE) & IN_CONTROL != 0
}

pub fn set_turn(cpu: &mut Cpu, turn: i16) {
    cpu.w16(TURN, turn as u16);
}

pub fn mouse_flags(cpu: &Cpu) -> u8 {
    cpu.r8(MOUSE)
}

pub fn set_mouse_flags(cpu: &mut Cpu, flags: u8) {
    cpu.w8(MOUSE, flags);
}
