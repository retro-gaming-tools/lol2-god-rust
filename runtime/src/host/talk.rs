//! A left click, or A or Y on a controller, skips a sentence while the hourglass shows (user, 2026-12-28). The original
//! ignores clicks then, and only its *Skip Conversation* key (K as installed) goes on, which
//! hardly anyone finds. The game gets that key for the click, in *Classic* and *Modern*.
//!
//! Addresses are `LOLG.DAT` 1.30's linked ones plus 0xff0000, where the program is loaded.

use super::{player, pointers};
use crate::cpu::Cpu;

/// The room (conversation, shop, set piece) that is open.
struct Room;

impl Room {
    /// Where its record is (linked 0x25b494).
    const RECORD: u32 = 0x0124_b494;
    /// Whether one is open (linked 0x25b498).
    const OPEN: u32 = 0x0124_b498;
    /// In the record: who is speaking, or -1.
    const SPEAKER: u32 = 0x1c;

    fn is_open(cpu: &Cpu) -> bool {
        cpu.r32(Self::OPEN) != 0
    }

    fn someone_speaks(cpu: &Cpu) -> bool {
        let record = cpu.r32(Self::RECORD);
        record != 0 && cpu.r32(record + Self::SPEAKER) != u32::MAX
    }
}

/// Whether a click skips. The hourglass alone isn't enough: it also shows while the game loads.
/// `in_scene`: a level runs, but a scene in it has taken the hero over.
fn click_skips(hourglass: bool, room: bool, someone_speaks: bool, in_scene: bool) -> bool {
    hourglass && if room { someone_speaks } else { in_scene }
}

/// Whether a left click, or a controller's A or Y, skips what is being said now.
pub fn waits(cpu: &Cpu) -> bool {
    let room = Room::is_open(cpu);
    let in_scene = cpu.host.pad.controller.in_level() && !player::in_control(cpu);
    click_skips(pointers::hourglass(cpu), room, room && Room::someone_speaks(cpu), in_scene)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_skips_only_what_is_said_under_the_hourglass() {
        // Someone speaks in a room, and in a scene of a level.
        assert!(click_skips(true, true, true, false));
        assert!(click_skips(true, false, false, true));
        // The pointer is over the inventory or a choice: the click is the game's.
        assert!(!click_skips(false, true, true, false));
        assert!(!click_skips(false, false, false, true));
        // The game loads: a room without a speaker, or a level in play.
        assert!(!click_skips(true, true, false, true));
        assert!(!click_skips(true, false, false, false));
    }
}
