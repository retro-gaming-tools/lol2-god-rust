//! How full the 3D engine's fixed-size lists get, for widescreen (plan step 5
//! in `docs/widescreen.md`): a wider view draws more at the sides, and each
//! list drops what doesn't fit (the original's own checks, so holes, never
//! overwritten memory). Mods call [`note`] where each list is fullest: as the
//! engine draws (and empties) object list 2, then object list 1, then
//! flushes the polygon queue. The run log gets a line the first time a list
//! holds anything, whenever it reaches a new tenth of its room, and when it
//! is full.
//!
//! The addresses are in the port's `docs/formats.md` ("The engine's lists").

use std::sync::Mutex;

use crate::cpu::Cpu;

/// One list: a pointer to its top, where it starts, and where the engine
/// stops adding to it, with the size of one entry.
pub struct List {
    pub name: &'static str,
    pub unit: &'static str,
    /// Where the engine keeps the address of the next free entry.
    pub top: u32,
    pub start: u32,
    /// The engine adds nothing at or past this address.
    pub end: u32,
    pub entry: u32,
}

impl List {
    /// Entries in use now.
    pub fn used(&self, cpu: &Cpu) -> usize {
        (cpu.r32(self.top).saturating_sub(self.start) / self.entry) as usize
    }

    pub fn room(&self) -> usize {
        ((self.end - self.start) / self.entry) as usize
    }
}

/// One program's three lists: the polygon queue (36-byte vertex records,
/// flushed to Glide) and the two object lists the frustum test fills (one
/// pointer each, then the records).
pub struct DrawLists {
    pub lists: [List; 3],
}

const fn lists(queue_top: u32, queue: u32, queue_end: u32, objects: [(u32, u32, u32); 2]) -> DrawLists {
    let [(a_top, a, a_end), (b_top, b, b_end)] = objects;
    DrawLists {
        lists: [
            List { name: "polygon queue", unit: "vertices", top: queue_top, start: queue, end: queue_end, entry: 36 },
            List { name: "object list 1", unit: "objects", top: a_top, start: a, end: a_end, entry: 4 },
            List { name: "object list 2", unit: "objects", top: b_top, start: b, end: b_end, entry: 4 },
        ],
    }
}

/// `XA_3DFX.EXE` 1.23.
pub const LISTS_1_23: DrawLists =
    lists(0x12825ec, 0x12825f0, 0x12c0df0, [(0x1174558, 0x1262c00, 0x1264b40), (0x1174560, 0x1272600, 0x1274540)]);
/// `XA_3DFX.EXE` E 1.1.0 from the English CD.
pub const LISTS_1_1: DrawLists =
    lists(0x22824a0, 0x22824a4, 0x22c0ca4, [(0x2174470, 0x2262ab4, 0x22649f4), (0x2174478, 0x22724b4, 0x22743f4)]);
/// The German CD's `XA_3DFX.EXE`: 1.1's code, these lists 0x120 lower and
/// their tops 0xe0 lower (read in its own listing, not shifted from 1.1's).
pub const LISTS_GERMAN: DrawLists =
    lists(0x6282380, 0x6282384, 0x62c0b84, [(0x6174390, 0x6262994, 0x62648d4), (0x6174398, 0x6272394, 0x62742d4)]);

/// Whether a list now this full is worth a log line, the highest logged so
/// far being `logged`: the first time it holds anything, on reaching a new
/// tenth of its room, and on filling it (the object lists stop one short of
/// their end, the queue at it).
pub fn worth_a_line(logged: usize, used: usize, room: usize) -> bool {
    if used <= logged || room == 0 {
        return false;
    }
    let full = used + 1 >= room;
    logged == 0 || full || used * 10 / room > logged * 10 / room
}

/// The highest count logged for each list.
static LOGGED: Mutex<[usize; 3]> = Mutex::new([0; 3]);

/// Notes how full the lists are this frame; called before the flush.
pub fn note(cpu: &Cpu, program: &DrawLists) {
    let mut logged = LOGGED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    for (list, logged) in program.lists.iter().zip(logged.iter_mut()) {
        let (used, room) = (list.used(cpu), list.room());
        if worth_a_line(*logged, used, room) {
            let full = if used + 1 >= room { ", full: what doesn't fit isn't drawn" } else { "" };
            println!("draw lists: {} at {used} of {room} {} ({}%){full}", list.name, list.unit, used * 100 / room);
            *logged = used;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_new_tenth_and_a_full_list_get_a_line() {
        // 7111 vertices of room: the first frame, then only new tenths.
        assert!(worth_a_line(0, 300, 7111));
        assert!(!worth_a_line(300, 600, 7111));
        assert!(worth_a_line(300, 720, 7111));
        assert!(!worth_a_line(720, 700, 7111));
        // An object list stops one short of its end: that is full.
        assert!(worth_a_line(1990, 1999, 2000));
        assert!(!worth_a_line(1999, 1999, 2000));
        assert!(!worth_a_line(0, 0, 2000));
    }

    #[test]
    fn the_lists_room_is_the_originals() {
        // 256,000 bytes of vertex records, and 2000 pointers per object list,
        // in all three programs.
        for program in [&LISTS_1_23, &LISTS_1_1, &LISTS_GERMAN] {
            let [queue, a, b] = &program.lists;
            assert_eq!(queue.room(), 256_000 / 36);
            assert_eq!((a.room(), b.room()), (2000, 2000));
            // The first list's records run up to the second list's pointers.
            assert_eq!(a.end + 2000 * 0x1c, b.start);
        }
    }
}
