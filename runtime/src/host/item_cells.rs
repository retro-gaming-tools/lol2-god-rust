//! The game's cells for the items the hero carries, `LOLG.DAT` 1.30 (`docs/formats.md`, "Saves").
//! Their places are written down here only.
//!
//! A cell that is given back keeps its old contents, and the game writes all cells into a save.
//! The items' table lies elsewhere after a new game is started, so an address left in an unused
//! cell can point outside it. Loading checks the unused cells too, and refused the whole save as
//! invalid (user, 2026-12-28). So unused cells are emptied before a save is written, and a save
//! that has such an address in an unused cell loads.
//!
//! Addresses are the linked ones plus 0xff0000, where the program is loaded.

use crate::cpu::Cpu;
use std::sync::Mutex;

/// Points to the array of cells, linked 0x216918; 0 while there is none.
const ARRAY: u32 = 0x0120_6918;
/// In the array: the cells, a bit for each that is in use, how many there are, the size of one.
const CELLS: u32 = 0;
const MARKS: u32 = 4;
const COUNT: u32 = 8;
const SIZE: u32 = 0xc;

/// In a cell: the item's address and the next cell's, with a count between them.
const ITEM: u32 = 0;
const NEXT: u32 = 8;
const CELL_SIZE: u32 = 0xc;
const MAX_CELLS: u32 = 0x100;

/// The parts of a save that hold the cells and their marks (linked 0xaf658).
pub const CELLS_PART: u8 = 2;
pub const MARKS_PART: u8 = 3;

/// A save's table of the memory areas that its addresses may point into: starts, then lengths.
const AREAS: u32 = 26;

/// Cells of the save being loaded whose addresses were outside every area.
static STRAYS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Whether the game would convert this address (linked 0xb22a4); 0 stays 0.
fn is_known(address: u32, areas: &[(u32, u32)]) -> bool {
    address == 0 || areas.iter().any(|&(start, length)| address >= start && address - start < length)
}

fn is_used(marks: &[u8], cell: u32) -> bool {
    marks.get(cell as usize / 8).is_some_and(|byte| byte >> (cell % 8) & 1 != 0)
}

/// Empties the cells that aren't in use, before a save is written.
pub fn empty_unused(cpu: &mut Cpu) {
    let array = cpu.r32(ARRAY);
    if array == 0 || cpu.r32(array + SIZE) != CELL_SIZE {
        return;
    }
    let (cells, marks) = (cpu.r32(array + CELLS), cpu.r32(array + MARKS));
    let count = cpu.r32(array + COUNT).min(MAX_CELLS);
    let marks: Vec<u8> = (0..count.div_ceil(8)).map(|at| cpu.r8(marks + at)).collect();
    for cell in (0..count).filter(|&cell| !is_used(&marks, cell)) {
        for at in (0..CELL_SIZE).step_by(4) {
            cpu.w32(cells + cell * CELL_SIZE + at, 0);
        }
    }
}

/// Takes the addresses outside every area out of the cells of a save, `length` bytes at `cells`,
/// and remembers which cells had one. `table` is the save's table of areas.
pub fn take_strays(cpu: &mut Cpu, cells: u32, length: u32, table: u32) {
    let areas: Vec<_> = (0..AREAS).map(|at| (cpu.r32(table + 4 * at), cpu.r32(table + 4 * (AREAS + at)))).collect();
    let mut strays = STRAYS.lock().unwrap();
    strays.clear();
    for cell in 0..(length / CELL_SIZE).min(MAX_CELLS) {
        let at = cells + cell * CELL_SIZE;
        if !is_known(cpu.r32(at + ITEM), &areas) || !is_known(cpu.r32(at + NEXT), &areas) {
            cpu.w32(at + ITEM, 0);
            cpu.w32(at + NEXT, 0);
            strays.push(cell);
        }
    }
}

/// Whether a cell that had such an address is in use, by the save's marks, `length` bytes at
/// `marks`: then the save is damaged, as the game says.
pub fn strays_are_used(cpu: &Cpu, marks: u32, length: u32) -> bool {
    let marks: Vec<u8> = (0..length.min(MAX_CELLS / 8)).map(|at| cpu.r8(marks + at)).collect();
    std::mem::take(&mut *STRAYS.lock().unwrap()).into_iter().any(|cell| is_used(&marks, cell))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_before_the_moved_items_is_unknown() {
        // The numbers of the user's refused save.
        let areas = [(0x200c_7b44, 0x3c6e), (0x2002_934c, 0xc00)];
        assert!(!is_known(0x200c_7b2c, &areas));
        assert!(is_known(0x200c_a246, &areas));
        assert!(is_known(0x200c_7b44, &areas));
        assert!(is_known(0x2002_9f4b, &areas) && !is_known(0x2002_9f4c, &areas));
        assert!(is_known(0, &areas));
    }

    #[test]
    fn a_cell_is_in_use_by_its_bit() {
        let marks = [0b0000_1001, 0b1000_0000];
        let used: Vec<u32> = (0..20).filter(|&cell| is_used(&marks, cell)).collect();
        assert_eq!(used, [0, 3, 15]);
    }
}
