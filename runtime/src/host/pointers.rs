//! The game's record of its pointer, `LOLG.DAT` 1.30 (`docs/formats.md`, "The pointer"). Its
//! places are written down here only.
//!
//! While the mouse looks or walks, the game asks for picture 6, and draws the pointer as it was
//! before, frozen where it was. It keeps what was frozen before that beside the record. A save
//! holds the record, but not what is beside it.
//!
//! Addresses are the linked ones plus 0xff0000, where the program is loaded.

use crate::cpu::Cpu;

/// The record, linked 0x1a2518: ten pictures of 8 bytes, then the frozen pointer. Of the
/// pictures, the first one wanted at all is shown.
pub const RECORD: u32 = 0x0119_2518;
/// In a picture: how often it was asked for and not yet given back, a byte.
const WANTED: u32 = 3;
const HOURGLASS: u32 = 3;
/// The mouse looks or walks.
const MOUSE_TAKEN: u32 = 6;
/// The frozen pointer's column and row, a double word each.
const FROZEN_AT: u32 = 0x50;
/// The picture that is frozen and the one shown in its place, a byte each.
const FROZEN: u32 = 0x58;
/// The same two for what was frozen before (linked 0x217394 and 0x18d0e4).
const BEFORE_AT: u32 = 0x0120_7394;
const BEFORE: u32 = 0x0117_d0e4;
/// No picture.
const NONE: u8 = 0xb;

fn wanted(picture: u32) -> u32 {
    RECORD + 8 * picture + WANTED
}

pub fn hourglass(cpu: &Cpu) -> bool {
    cpu.r8(wanted(HOURGLASS)) != 0
}

/// A frozen pointer: where, which picture, and what shows instead.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frozen {
    at: [u32; 2],
    pictures: [u8; 2],
}

const NOT_FROZEN: Frozen = Frozen { at: [0, 0], pictures: [NONE, NONE] };

impl Frozen {
    fn read(cpu: &Cpu, at: u32, pictures: u32) -> Frozen {
        Frozen { at: [cpu.r32(at), cpu.r32(at + 4)], pictures: [cpu.r8(pictures), cpu.r8(pictures + 1)] }
    }

    fn write(self, cpu: &mut Cpu, at: u32, pictures: u32) {
        cpu.w32(at, self.at[0]);
        cpu.w32(at + 4, self.at[1]);
        cpu.w8(pictures, self.pictures[0]);
        cpu.w8(pictures + 1, self.pictures[1]);
    }
}

/// Whether the mouse has been taken from the pointer, and what is frozen meanwhile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Taken {
    count: u8,
    now: Frozen,
    before: Frozen,
}

impl Taken {
    pub fn read(cpu: &Cpu) -> Taken {
        Taken {
            count: cpu.r8(wanted(MOUSE_TAKEN)),
            now: Frozen::read(cpu, RECORD + FROZEN_AT, RECORD + FROZEN),
            before: Frozen::read(cpu, BEFORE_AT, BEFORE),
        }
    }

    pub fn write(self, cpu: &mut Cpu) {
        cpu.w8(wanted(MOUSE_TAKEN), self.count);
        self.now.write(cpu, RECORD + FROZEN_AT, RECORD + FROZEN);
        self.before.write(cpu, BEFORE_AT, BEFORE);
    }

    /// The game takes the mouse once at most. Twice means that a save held it as taken with the
    /// player's flags off, as the test builds of 2026-12-28 wrote them: once is right then, with
    /// nothing frozen before.
    pub fn repaired(self) -> Taken {
        if self.count > 1 { Taken { count: 1, before: NOT_FROZEN, ..self } } else { self }
    }

    /// As the game leaves it when it gives the mouse back (linked 0x73b08 and 0x73c30).
    pub fn given_back(self) -> Taken {
        if self.count == 0 { self } else { Taken { count: 0, now: self.before, before: NOT_FROZEN } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAND: Frozen = Frozen { at: [320, 200], pictures: [6, 5] };

    #[test]
    fn a_taken_mouse_is_given_back_whole() {
        let taken = Taken { count: 1, now: HAND, before: NOT_FROZEN };
        let free = Taken { count: 0, now: NOT_FROZEN, before: NOT_FROZEN };
        assert_eq!(taken.repaired().given_back(), free);
        assert_eq!(free.repaired().given_back(), free);
    }

    #[test]
    fn a_save_that_kept_the_mouse_is_put_right() {
        // Loaded as taken, and taken once more by Modern: the frozen hand is what was before.
        let twice = Taken { count: 2, now: HAND, before: HAND };
        assert_eq!(twice.repaired(), Taken { count: 1, now: HAND, before: NOT_FROZEN });
        assert_eq!(twice.repaired().given_back().now, NOT_FROZEN);
    }
}
