//! Runs the small programs a game loads from its data files while it runs.
//!
//! Lands of Lore II keeps the script of each of its rooms (conversations, shops, set pieces)
//! as a "linear executable dll" in the room's `.MIX` file: 1 to 8 KB of 32-bit code that sets
//! up a scene through a table of the game's functions. The recompiler never sees that code,
//! so it runs here as it stands, one instruction at a time, on the processor state translated
//! code uses. Calls to the game's functions go to the translated ones.
//!
//! This is no emulator: it knows the integer instructions a compiler emits, and stops with
//! the bytes of anything else, so nothing is guessed. All 51 of the game's programs (English
//! and German are the same) use about 50 instruction forms, all of them here
//! (`docs/formats.md`, "Room programs").

use crate::cpu::{Cpu, ES};
use std::ops::Range;

/// The game loads the image this far into a block of memory, and starts the block with a
/// jump to the program's entry: that jump is how such a program is recognised.
const IMAGE: u32 = 8;
const JUMP: u8 = 0xe9;
const JUMP_LENGTH: u32 = 5;
/// The most a program may take. The largest is 7995 bytes; the real length isn't kept
/// anywhere once the game has loaded it.
const MOST: u32 = 0x4000;

const ESP: usize = 4;
const EBP: usize = 5;
const CS: usize = 1;
const SS: usize = 2;
const DS: usize = 3;

/// Runs the loaded program at `address`, called with the return address on the stack.
/// False when there is none: the caller then reports code that discovery missed.
pub fn call(cpu: &mut Cpu, address: u32) -> bool {
    if !known(cpu, address) {
        let Some(program) = program_at(cpu, address) else { return false };
        crate::runlog::line(&format!("running a program the game loaded at {address:#x}"));
        cpu.host.loaded.push(program);
    }
    run(cpu, address);
    true
}

fn known(cpu: &Cpu, address: u32) -> bool {
    cpu.host.loaded.iter().any(|program| program.contains(&address))
}

/// The program whose first byte is at `address`, if one is there.
fn program_at(cpu: &Cpu, address: u32) -> Option<Range<u32>> {
    let heap = super::HEAP_START..cpu.host.heap_next.saturating_sub(JUMP_LENGTH);
    if !heap.contains(&address) || cpu.r8(address) != JUMP {
        return None;
    }
    let entry = JUMP_LENGTH.wrapping_add(cpu.r32(address + 1));
    (IMAGE..MOST).contains(&entry).then(|| address..address + MOST)
}

/// Where an instruction leads.
enum Flow {
    Next,
    Jump(u32),
    Call(u32),
    Return(u32),
}

/// Runs until the program returns to translated code. Calls inside the program stay in this
/// loop, with their return addresses on the game's stack as in the original.
fn run(cpu: &mut Cpu, start: u32) {
    let mut at = start;
    loop {
        let mut code = Code { at, size: 4, segment: None, repeat: 0 };
        let flow = code.step(cpu).unwrap_or_else(|| {
            let bytes: Vec<String> = (0..8).map(|i| format!("{:02x}", cpu.r8(at + i))).collect();
            let start = cpu.host.loaded.iter().find(|program| program.contains(&at)).map_or(0, |program| program.start);
            panic!("a program the game loaded at {start:#x} uses an instruction the runtime doesn't know, at {:#x} in its image: {}", at.wrapping_sub(start + IMAGE), bytes.join(" "));
        });
        let next = code.at;
        match flow {
            Flow::Next => at = next,
            Flow::Jump(target) => {
                if target <= at {
                    cpu.poll();
                }
                if !known(cpu, target) {
                    // A tail call: the game's function returns for this one.
                    cpu.call(target);
                    let back = cpu.returned_to;
                    if !known(cpu, back) {
                        return;
                    }
                    at = back;
                } else {
                    at = target;
                }
            }
            Flow::Call(target) => {
                cpu.push(next);
                if known(cpu, target) {
                    at = target;
                } else {
                    cpu.call(target);
                    // As in translated code: the game reset its stack to a frame further up.
                    if cpu.returned_to != next {
                        return;
                    }
                    at = next;
                }
            }
            Flow::Return(target) => {
                if !known(cpu, target) {
                    cpu.returned_to = target;
                    return;
                }
                at = target;
            }
        }
    }
}

/// An operand: a register by its number in the encoding, or a place in memory.
#[derive(Clone, Copy)]
enum Place {
    Register(usize),
    Memory(u32),
}

fn register(cpu: &mut Cpu, number: usize) -> &mut u32 {
    match number {
        0 => &mut cpu.eax,
        1 => &mut cpu.ecx,
        2 => &mut cpu.edx,
        3 => &mut cpu.ebx,
        4 => &mut cpu.esp,
        5 => &mut cpu.ebp,
        6 => &mut cpu.esi,
        _ => &mut cpu.edi,
    }
}

fn read(cpu: &mut Cpu, place: Place, size: u32) -> u32 {
    match (place, size) {
        // AL, CL, DL, BL, then AH, CH, DH, BH.
        (Place::Register(number), 1) if number >= 4 => *register(cpu, number - 4) >> 8 & 0xff,
        (Place::Register(number), 1) => *register(cpu, number) & 0xff,
        (Place::Register(number), 2) => *register(cpu, number) & 0xffff,
        (Place::Register(number), _) => *register(cpu, number),
        (Place::Memory(at), 1) => cpu.r8(at).into(),
        (Place::Memory(at), 2) => cpu.r16(at).into(),
        (Place::Memory(at), _) => cpu.r32(at),
    }
}

fn write(cpu: &mut Cpu, place: Place, size: u32, value: u32) {
    match (place, size) {
        (Place::Register(number), 1) if number >= 4 => Cpu::set_high8(register(cpu, number - 4), value as u8),
        (Place::Register(number), 1) => Cpu::set_low8(register(cpu, number), value as u8),
        (Place::Register(number), 2) => Cpu::set_low16(register(cpu, number), value as u16),
        (Place::Register(number), _) => *register(cpu, number) = value,
        (Place::Memory(at), 1) => cpu.w8(at, value as u8),
        (Place::Memory(at), 2) => cpu.w16(at, value as u16),
        (Place::Memory(at), _) => cpu.w32(at, value),
    }
}

/// One of the processor's operations at the operand's size.
macro_rules! sized {
    ($cpu:ident, $size:expr, $byte:ident $word:ident $long:ident, $a:expr $(, $b:expr)?) => {
        match $size {
            1 => u32::from($cpu.$byte($a as u8 $(, $b as u8)?)),
            2 => u32::from($cpu.$word($a as u16 $(, $b as u16)?)),
            _ => $cpu.$long($a $(, $b)?),
        }
    };
}

/// The eight operations of opcodes 00 to 3f and 80 to 83. The last, `cmp`, has no result.
fn arithmetic(cpu: &mut Cpu, operation: u8, place: Place, value: u32, size: u32) {
    let a = read(cpu, place, size);
    let result = match operation {
        0 => sized!(cpu, size, add8 add16 add32, a, value),
        1 => sized!(cpu, size, or8 or16 or32, a, value),
        2 => sized!(cpu, size, adc8 adc16 adc32, a, value),
        3 => sized!(cpu, size, sbb8 sbb16 sbb32, a, value),
        4 => sized!(cpu, size, and8 and16 and32, a, value),
        5 => sized!(cpu, size, sub8 sub16 sub32, a, value),
        6 => sized!(cpu, size, xor8 xor16 xor32, a, value),
        _ => {
            sized!(cpu, size, sub8 sub16 sub32, a, value);
            return;
        }
    };
    write(cpu, place, size, result);
}

/// Opcodes c0, c1 and d0 to d3.
fn shift(cpu: &mut Cpu, operation: usize, place: Place, count: u32, size: u32) {
    macro_rules! by {
        ($byte:ident $word:ident $long:ident, $a:ident) => {
            match size {
                1 => u32::from(cpu.$byte($a as u8, count)),
                2 => u32::from(cpu.$word($a as u16, count)),
                _ => cpu.$long($a, count),
            }
        };
    }
    let a = read(cpu, place, size);
    let result = match operation {
        0 => by!(rol8 rol16 rol32, a),
        1 => by!(ror8 ror16 ror32, a),
        2 => by!(rcl8 rcl16 rcl32, a),
        3 => by!(rcr8 rcr16 rcr32, a),
        5 => by!(shr8 shr16 shr32, a),
        7 => by!(sar8 sar16 sar32, a),
        _ => by!(shl8 shl16 shl32, a),
    };
    write(cpu, place, size, result);
}

/// The condition in the low four bits of a jump or `set` instruction.
fn condition(cpu: &Cpu, code: u8) -> bool {
    let holds = match code >> 1 & 7 {
        0 => cpu.of,
        1 => cpu.cf,
        2 => cpu.zf,
        3 => cpu.cf || cpu.zf,
        4 => cpu.sf,
        5 => cpu.pf(),
        6 => cpu.sf != cpu.of,
        _ => cpu.zf || cpu.sf != cpu.of,
    };
    holds != (code & 1 != 0)
}

/// `value` of `size` bytes as a signed number.
fn signed(value: u32, size: u32) -> u32 {
    match size {
        1 => value as u8 as i8 as u32,
        2 => value as u16 as i16 as u32,
        _ => value,
    }
}

/// The instruction being read: where its next byte is, and what its prefixes said.
struct Code {
    at: u32,
    /// The size of an operand that isn't a byte: 4, or 2 after the prefix 66.
    size: u32,
    segment: Option<usize>,
    /// 1 after the prefix f3 (`rep`, `repe`), 2 after f2 (`repne`).
    repeat: u32,
}

impl Code {
    fn immediate(&mut self, cpu: &Cpu, size: u32) -> u32 {
        let at = self.at;
        self.at += size;
        match size {
            1 => cpu.r8(at).into(),
            2 => cpu.r16(at).into(),
            _ => cpu.r32(at),
        }
    }

    /// The target of a relative jump whose offset, of `size` bytes, comes next.
    fn target(&mut self, cpu: &Cpu, size: u32) -> u32 {
        let offset = signed(self.immediate(cpu, size), size);
        self.at.wrapping_add(offset)
    }

    /// The operands' byte and what follows it: the number in its middle, and the operand.
    fn operands(&mut self, cpu: &mut Cpu) -> (usize, Place) {
        let byte = self.immediate(cpu, 1) as usize;
        let (mode, middle, low) = (byte >> 6, byte >> 3 & 7, byte & 7);
        if mode == 3 {
            return (middle, Place::Register(low));
        }
        let mut segment = DS;
        let mut at = 0;
        let mut base = Some(low);
        if low == ESP {
            let scaled = self.immediate(cpu, 1) as usize;
            let index = scaled >> 3 & 7;
            if index != ESP {
                at = *register(cpu, index) << (scaled >> 6);
            }
            base = Some(scaled & 7);
        }
        // No base register but 4 bytes of address.
        if base == Some(EBP) && mode == 0 {
            base = None;
            at = at.wrapping_add(self.immediate(cpu, 4));
        }
        if let Some(number) = base {
            at = at.wrapping_add(*register(cpu, number));
            if number == ESP || number == EBP {
                segment = SS;
            }
        }
        match mode {
            1 => at = at.wrapping_add(signed(self.immediate(cpu, 1), 1)),
            2 => at = at.wrapping_add(self.immediate(cpu, 4)),
            _ => {}
        }
        (middle, Place::Memory(at.wrapping_add(cpu.bases[self.segment.unwrap_or(segment)])))
    }

    /// Runs one instruction. `None` for one it doesn't know, before anything has changed
    /// but the place it reads at.
    fn step(&mut self, cpu: &mut Cpu) -> Option<Flow> {
        let opcode = loop {
            let byte = self.immediate(cpu, 1) as u8;
            match byte {
                0x26 => self.segment = Some(ES),
                0x2e => self.segment = Some(CS),
                0x36 => self.segment = Some(SS),
                0x3e => self.segment = Some(DS),
                0x66 => self.size = 2,
                0xf2 => self.repeat = 2,
                0xf3 => self.repeat = 1,
                _ => break byte,
            }
        };
        // Most opcodes come in pairs, for bytes and for the larger size.
        let size = if opcode & 1 == 0 { 1 } else { self.size };
        let long = self.size == 4;
        let string = matches!(opcode, 0xa4..=0xa7 | 0xaa..=0xaf);
        if self.repeat != 0 && !string || string && self.segment.is_some() {
            return None;
        }
        let low = usize::from(opcode & 7);
        match opcode {
            0x00..=0x3f if opcode & 7 < 6 => {
                let operation = opcode >> 3;
                match opcode & 7 {
                    0 | 1 => {
                        let (number, place) = self.operands(cpu);
                        let value = read(cpu, Place::Register(number), size);
                        arithmetic(cpu, operation, place, value, size);
                    }
                    2 | 3 => {
                        let (number, place) = self.operands(cpu);
                        let value = read(cpu, place, size);
                        arithmetic(cpu, operation, Place::Register(number), value, size);
                    }
                    _ => {
                        let value = self.immediate(cpu, size);
                        arithmetic(cpu, operation, Place::Register(0), value, size);
                    }
                }
            }
            0x40..=0x4f => {
                let place = Place::Register(low);
                let a = read(cpu, place, self.size);
                let result = if opcode < 0x48 {
                    sized!(cpu, self.size, inc8 inc16 inc32, a)
                } else {
                    sized!(cpu, self.size, dec8 dec16 dec32, a)
                };
                write(cpu, place, self.size, result);
            }
            0x50..=0x57 if long => {
                let value = *register(cpu, low);
                cpu.push(value);
            }
            0x58..=0x5f if long => {
                let value = cpu.pop();
                *register(cpu, low) = value;
            }
            0x60 if long => cpu.pushad(),
            0x61 if long => cpu.popad(),
            0x68 if long => {
                let value = self.immediate(cpu, 4);
                cpu.push(value);
            }
            0x6a if long => {
                let value = signed(self.immediate(cpu, 1), 1);
                cpu.push(value);
            }
            0x69 | 0x6b => {
                let (number, place) = self.operands(cpu);
                let a = read(cpu, place, self.size);
                let b = if opcode == 0x69 { self.immediate(cpu, self.size) } else { signed(self.immediate(cpu, 1), 1) };
                let result = if long { cpu.imul2_32(a, b) } else { cpu.imul2_16(a as u16, b as u16).into() };
                write(cpu, Place::Register(number), self.size, result);
            }
            0x70..=0x7f => {
                let target = self.target(cpu, 1);
                return Some(if condition(cpu, opcode) { Flow::Jump(target) } else { Flow::Next });
            }
            0x80 | 0x81 | 0x83 => {
                let (operation, place) = self.operands(cpu);
                let value = if opcode == 0x83 { signed(self.immediate(cpu, 1), 1) } else { self.immediate(cpu, size) };
                arithmetic(cpu, operation as u8, place, value, size);
            }
            0x84 | 0x85 => {
                let (number, place) = self.operands(cpu);
                let (a, b) = (read(cpu, place, size), read(cpu, Place::Register(number), size));
                sized!(cpu, size, and8 and16 and32, a, b);
            }
            0x86 | 0x87 => {
                let (number, place) = self.operands(cpu);
                let (a, b) = (read(cpu, place, size), read(cpu, Place::Register(number), size));
                write(cpu, place, size, b);
                write(cpu, Place::Register(number), size, a);
            }
            0x88 | 0x89 => {
                let (number, place) = self.operands(cpu);
                let value = read(cpu, Place::Register(number), size);
                write(cpu, place, size, value);
            }
            0x8a | 0x8b => {
                let (number, place) = self.operands(cpu);
                let value = read(cpu, place, size);
                write(cpu, Place::Register(number), size, value);
            }
            0x8d => {
                // The address itself, which no segment's base is part of.
                let bases = std::mem::take(&mut cpu.bases);
                let (number, place) = self.operands(cpu);
                cpu.bases = bases;
                let Place::Memory(address) = place else { return None };
                write(cpu, Place::Register(number), self.size, address);
            }
            0x90..=0x97 => {
                let (a, b) = (read(cpu, Place::Register(0), self.size), read(cpu, Place::Register(low), self.size));
                write(cpu, Place::Register(0), self.size, b);
                write(cpu, Place::Register(low), self.size, a);
            }
            0x98 if long => cpu.eax = signed(cpu.eax, 2),
            0x99 if long => cpu.edx = (cpu.eax as i32 >> 31) as u32,
            0xa0..=0xa3 => {
                let at = self.immediate(cpu, 4).wrapping_add(cpu.bases[self.segment.unwrap_or(DS)]);
                let (from, to) = if opcode < 0xa2 { (Place::Memory(at), Place::Register(0)) } else { (Place::Register(0), Place::Memory(at)) };
                let value = read(cpu, from, size);
                write(cpu, to, size, value);
            }
            0xa4 | 0xa5 => cpu.movs(size, self.repeat != 0),
            0xa6 | 0xa7 => cpu.cmps(size, self.repeat),
            0xa8 | 0xa9 => {
                let (a, b) = (read(cpu, Place::Register(0), size), self.immediate(cpu, size));
                sized!(cpu, size, and8 and16 and32, a, b);
            }
            0xaa | 0xab => cpu.stos(size, self.repeat != 0),
            0xac | 0xad => cpu.lods(size, self.repeat != 0),
            0xae | 0xaf => cpu.scas(size, self.repeat),
            0xb0..=0xbf => {
                let size = if opcode < 0xb8 { 1 } else { self.size };
                let value = self.immediate(cpu, size);
                write(cpu, Place::Register(low), size, value);
            }
            0xc0 | 0xc1 | 0xd0..=0xd3 => {
                let (operation, place) = self.operands(cpu);
                let count = match opcode {
                    0xc0 | 0xc1 => self.immediate(cpu, 1),
                    0xd0 | 0xd1 => 1,
                    _ => cpu.ecx & 0xff,
                };
                shift(cpu, operation, place, count, size);
            }
            0xc2 | 0xc3 if long => {
                let more = if opcode == 0xc2 { self.immediate(cpu, 2) } else { 0 };
                let target = cpu.pop();
                cpu.esp = cpu.esp.wrapping_add(more);
                return Some(Flow::Return(target));
            }
            0xc6 | 0xc7 => {
                let (_, place) = self.operands(cpu);
                let value = self.immediate(cpu, size);
                write(cpu, place, size, value);
            }
            0xc9 if long => {
                cpu.esp = cpu.ebp;
                cpu.ebp = cpu.pop();
            }
            0xe8 if long => return Some(Flow::Call(self.target(cpu, 4))),
            0xe9 if long => return Some(Flow::Jump(self.target(cpu, 4))),
            0xeb => return Some(Flow::Jump(self.target(cpu, 1))),
            0xf6 | 0xf7 => {
                let (operation, place) = self.operands(cpu);
                let a = read(cpu, place, size);
                match operation {
                    0 | 1 => {
                        let b = self.immediate(cpu, size);
                        sized!(cpu, size, and8 and16 and32, a, b);
                    }
                    2 => write(cpu, place, size, !a),
                    3 => {
                        let result = sized!(cpu, size, neg8 neg16 neg32, a);
                        write(cpu, place, size, result);
                    }
                    // The rest work on EAX and EDX.
                    _ => match (operation, size) {
                        (4, 1) => cpu.mul8(a as u8),
                        (4, 2) => cpu.mul16(a as u16),
                        (4, _) => cpu.mul32(a),
                        (5, 1) => cpu.imul8(a as u8),
                        (5, 2) => cpu.imul16(a as u16),
                        (5, _) => cpu.imul32(a),
                        (6, 1) => cpu.div8(a as u8),
                        (6, 2) => cpu.div16(a as u16),
                        (6, _) => cpu.div32(a),
                        (_, 1) => cpu.idiv8(a as u8),
                        (_, 2) => cpu.idiv16(a as u16),
                        _ => cpu.idiv32(a),
                    },
                }
            }
            0xfe | 0xff => {
                let (operation, place) = self.operands(cpu);
                let a = read(cpu, place, size);
                match operation {
                    0 => {
                        let result = sized!(cpu, size, inc8 inc16 inc32, a);
                        write(cpu, place, size, result);
                    }
                    1 => {
                        let result = sized!(cpu, size, dec8 dec16 dec32, a);
                        write(cpu, place, size, result);
                    }
                    2 if size == 4 => return Some(Flow::Call(a)),
                    4 if size == 4 => return Some(Flow::Jump(a)),
                    6 if size == 4 => cpu.push(a),
                    _ => return None,
                }
            }
            0x0f => return self.two_bytes(cpu),
            _ => return None,
        }
        Some(Flow::Next)
    }

    /// The instructions that start with 0f.
    fn two_bytes(&mut self, cpu: &mut Cpu) -> Option<Flow> {
        let opcode = self.immediate(cpu, 1) as u8;
        match opcode {
            0x80..=0x8f if self.size == 4 => {
                let target = self.target(cpu, 4);
                if condition(cpu, opcode) {
                    return Some(Flow::Jump(target));
                }
            }
            0x90..=0x9f => {
                let (_, place) = self.operands(cpu);
                let value = condition(cpu, opcode).into();
                write(cpu, place, 1, value);
            }
            0xaf => {
                let (number, place) = self.operands(cpu);
                let (a, b) = (read(cpu, Place::Register(number), self.size), read(cpu, place, self.size));
                let result = if self.size == 4 { cpu.imul2_32(a, b) } else { cpu.imul2_16(a as u16, b as u16).into() };
                write(cpu, Place::Register(number), self.size, result);
            }
            // `movzx` and `movsx`.
            0xb6 | 0xb7 | 0xbe | 0xbf => {
                let from = if opcode & 1 == 0 { 1 } else { 2 };
                let (number, place) = self.operands(cpu);
                let value = read(cpu, place, from);
                write(cpu, Place::Register(number), self.size, if opcode < 0xb8 { value } else { signed(value, from) });
            }
            _ => return None,
        }
        Some(Flow::Next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::test_cpu;

    /// Where translated code that called the program goes on.
    const BACK: u32 = 0x0104_0000;
    /// A function of the game: twice its argument.
    const DOUBLE: u32 = 0x0105_0000;
    /// A function of the game that calls the function pointer it is given with 5.
    const CALLS_BACK: u32 = 0x0106_0000;

    fn double(cpu: &mut Cpu) {
        cpu.eax = cpu.r32(cpu.esp + 4) * 2;
        cpu.returned_to = cpu.pop();
    }

    fn calls_back(cpu: &mut Cpu) {
        let function = cpu.r32(cpu.esp + 4);
        cpu.push(5);
        cpu.push(CALLS_BACK + 0x10);
        cpu.call(function);
        assert_eq!(cpu.returned_to, CALLS_BACK + 0x10);
        cpu.esp += 4;
        cpu.returned_to = cpu.pop();
    }

    /// Loads an image as the game does, with a jump to `entry` in front of it.
    fn load(cpu: &mut Cpu, image: &[u8], entry: u32) -> u32 {
        let block = cpu.allocate(image.len() as u32 + IMAGE);
        cpu.w8(block, JUMP);
        cpu.w32(block + 1, entry + IMAGE - JUMP_LENGTH);
        for (i, &byte) in image.iter().enumerate() {
            cpu.w8(block + IMAGE + i as u32, byte);
        }
        block
    }

    fn cpu() -> Cpu {
        let mut cpu = test_cpu();
        cpu.functions.insert(DOUBLE, double);
        cpu.functions.insert(CALLS_BACK, calls_back);
        cpu.esp = 0x8000;
        cpu
    }

    /// Calls the program with arguments and gives what it returns, checking the stack.
    fn result(cpu: &mut Cpu, block: u32, arguments: &[u32]) -> u32 {
        let esp = cpu.esp;
        for &argument in arguments.iter().rev() {
            cpu.push(argument);
        }
        cpu.push(BACK);
        cpu.call(block);
        assert_eq!(cpu.returned_to, BACK);
        cpu.esp += 4 * arguments.len() as u32;
        assert_eq!(cpu.esp, esp);
        cpu.eax
    }

    #[test]
    fn a_loaded_program_picks_its_function_from_a_jump_table() {
        let mut cpu = cpu();
        // Table; mov edx, [esp+4]; cmp edx, 1; ja other; jmp cs:[edx*4+table];
        // first: push 21; call [the game's]; add esp, 4; ret. second: call inner; inc eax; ret.
        // other: or eax, -1; ret. inner: mov eax, 0x100; ret.
        let mut image = vec![0; 8];
        image.extend([0x8b, 0x54, 0x24, 0x04, 0x83, 0xfa, 0x01, 0x77, 0x1b, 0x2e, 0xff, 0x24, 0x95, 0, 0, 0, 0]);
        let first = image.len() as u32;
        image.extend([0x6a, 21, 0xff, 0x15, 0, 0, 0, 0, 0x83, 0xc4, 0x04, 0xc3]);
        let second = image.len() as u32;
        image.extend([0xe8, 6, 0, 0, 0, 0x40, 0xc3]);
        image.extend([0x83, 0xc8, 0xff, 0xc3]);
        image.extend([0xb8, 0, 1, 0, 0, 0xc3]);
        let pointer = image.len() as u32;
        image.extend(DOUBLE.to_le_bytes());
        let block = load(&mut cpu, &image, 8);
        // What the game does with the list of relocations.
        let base = block + IMAGE;
        cpu.w32(base, base + first);
        cpu.w32(base + 4, base + second);
        cpu.w32(base + 21, base);
        cpu.w32(base + first + 4, base + pointer);
        assert_eq!(result(&mut cpu, block, &[0]), 42);
        assert_eq!(result(&mut cpu, block, &[1]), 0x101);
        assert_eq!(result(&mut cpu, block, &[2]), u32::MAX);
    }

    #[test]
    fn the_game_can_call_back_into_a_loaded_program() {
        let mut cpu = cpu();
        // push callback; mov eax, game; call eax; add esp, 4; ret. callback: mov eax, [esp+4]; shl eax, 4; ret.
        let mut image = vec![0x68, 0, 0, 0, 0, 0xb8];
        image.extend(CALLS_BACK.to_le_bytes());
        image.extend([0xff, 0xd0, 0x83, 0xc4, 0x04, 0xc3]);
        let callback = image.len() as u32;
        image.extend([0x8b, 0x44, 0x24, 0x04, 0xc1, 0xe0, 0x04, 0xc3]);
        let block = load(&mut cpu, &image, 0);
        cpu.w32(block + IMAGE + 1, block + IMAGE + callback);
        assert_eq!(result(&mut cpu, block, &[]), 0x50);
    }

    #[test]
    fn a_loaded_program_loops_and_uses_bytes_and_words() {
        let mut cpu = cpu();
        // xor eax, eax; mov ecx, 5; again: add eax, ecx; dec ecx; jne again (15);
        // mov ah, al; add ah, 1 (0x100f); cwde; mov [esp-8], ax; movzx edx, byte [esp-7]; imul eax, edx, 3; ret.
        let image = [
            0x31, 0xc0, 0xb9, 5, 0, 0, 0, 0x01, 0xc8, 0x49, 0x75, 0xfb, 0x88, 0xc4, 0x80, 0xc4, 0x01, 0x98, 0x66, 0x89, 0x44, 0x24, 0xf8, 0x0f, 0xb6, 0x54, 0x24, 0xf9, 0x6b, 0xc2, 0x03, 0xc3,
        ];
        let block = load(&mut cpu, &image, 0);
        assert_eq!(result(&mut cpu, block, &[]), 0x10 * 3);
    }

    #[test]
    fn a_program_that_jumps_into_the_game_returns_through_it() {
        let mut cpu = cpu();
        // mov eax, game; jmp eax.
        let mut image = vec![0xb8];
        image.extend(DOUBLE.to_le_bytes());
        image.extend([0xff, 0xe0]);
        let block = load(&mut cpu, &image, 0);
        assert_eq!(result(&mut cpu, block, &[8]), 16);
    }

    #[test]
    #[should_panic(expected = "at 0x1 in its image: d9 ee")]
    fn an_unknown_instruction_is_named() {
        let mut cpu = cpu();
        let block = load(&mut cpu, &[0x40, 0xd9, 0xee, 0xc3, 0, 0, 0, 0], 0);
        result(&mut cpu, block, &[]);
    }

    #[test]
    #[should_panic(expected = "no recompiled code")]
    fn a_wild_call_into_the_heap_is_still_reported() {
        let mut cpu = cpu();
        let block = cpu.allocate(64);
        cpu.fill(block, 64, 0);
        result(&mut cpu, block, &[]);
    }
}
