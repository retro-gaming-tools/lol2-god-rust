//! A real-mode processor, for the 16-bit code a DOS/4GW program copies into DOS memory.
//!
//! Lands of Lore II carries about 8 KB of 16-bit code: the mouse driver calls it from real
//! mode (an event queue and the software pointer), and it sits behind `int 60h`. The
//! recompiler translates 32-bit code only, so this runs such code as it stands, a few
//! instructions at a time, on the guest's memory. It knows the 8086, 186 and 286 instructions,
//! the 386's operand-size prefix and its `movzx`, `movsx` and `imul`. Anything else stops the
//! run with an error naming the opcode, so nothing is guessed. It is no general emulator: no
//! protected mode, no 32-bit addressing, no x87, no timing.
//!
//! The machine knows nothing of the runtime: memory, interrupts and ports come through
//! [`Bus`], which keeps it testable on hand-assembled bytes.

use std::collections::HashMap;

pub const CF: u32 = 0x001;
const PF: u32 = 0x004;
const AF: u32 = 0x010;
pub const ZF: u32 = 0x040;
const SF: u32 = 0x080;
pub const IF: u32 = 0x200;
const DF: u32 = 0x400;
const OF: u32 = 0x800;
/// The flags `popf` and `iret` load: the arithmetic flags, direction and interrupt.
const FLAGS_KEPT: u32 = CF | PF | AF | ZF | SF | IF | DF | OF;

/// Register numbers in an instruction's encoding.
pub const AX: usize = 0;
pub const CX: usize = 1;
pub const DX: usize = 2;
pub const BX: usize = 3;
pub const SP: usize = 4;
pub const BP: usize = 5;
pub const SI: usize = 6;
pub const DI: usize = 7;

/// Segment registers in an instruction's encoding.
pub const ES: usize = 0;
pub const CS: usize = 1;
pub const SS: usize = 2;
pub const DS: usize = 3;
pub const FS: usize = 4;
pub const GS: usize = 5;

/// The registers.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// EAX, ECX, EDX, EBX, ESP, EBP, ESI, EDI.
    pub r: [u32; 8],
    /// ES, CS, SS, DS, FS, GS.
    pub seg: [u16; 6],
    pub ip: u16,
    pub flags: u32,
}

/// What the machine reaches outside itself.
pub trait Bus {
    fn read8(&mut self, linear: u32) -> u8;
    fn write8(&mut self, linear: u32, value: u8);
    /// The handler the program itself put in an interrupt's vector, as segment and offset.
    fn handler(&self, number: u8) -> Option<(u16, u16)>;
    /// An interrupt the runtime answers itself, with the registers in `state` (and the
    /// carry flag as DOS reports errors). False when it doesn't know the call.
    fn interrupt(&mut self, state: &mut State, number: u8) -> bool;
    fn port_in(&mut self, port: u16, size: u32) -> u32;
    fn port_out(&mut self, port: u16, size: u32, value: u32);
}

/// A segment and offset where a run ends: the return address the caller pushed.
pub type Stop = (u16, u16);

/// Where the BIOS and DOS entry points are, as DPMI reports a real-mode vector to a program
/// that wants to chain to it: `BIOS_SEGMENT:BIOS_ENTRIES + n` is "interrupt n", and the
/// runtime answers it when the machine gets there, then returns as `iret` does.
pub const BIOS_SEGMENT: u16 = 0xf000;
pub const BIOS_ENTRIES: u16 = 0x1000;
/// The entry that stands for VBE's window function (mode information's pointer at 0Ch):
/// BH 0 sets and 1 gets the position of the window in DX, and it returns with `retf`. A
/// program may call it with a far call or through its own `int` stub, so it leaves the
/// stack as a far return does, not as `iret` does.
pub const WINDOW_FUNCTION: u8 = 0xf5;

/// Instructions one run may take, so that a loop that never ends is an error and not a hang.
const MOST_STEPS: u64 = 20_000_000;

/// Runs from `state`'s CS:IP until the machine reaches `stop`.
pub fn run<B: Bus>(bus: &mut B, state: &mut State, stop: Stop) -> Result<(), String> {
    let mut machine = Machine { s: &mut *state, bus: &mut *bus, over: None, wide: false, rep: None, start: 0 };
    // The last jumps, calls and returns, for a message when the run goes wrong: where it
    // went wrong is rarely where it was sent.
    let mut transfers: std::collections::VecDeque<String> = std::collections::VecDeque::new();
    for _ in 0..MOST_STEPS {
        let before = (machine.s.seg[CS], machine.s.ip);
        if before == stop {
            return Ok(());
        }
        let outcome = machine.step();
        let after = (machine.s.seg[CS], machine.s.ip);
        if after.0 != before.0 || after.1 < before.1 || after.1 > before.1.saturating_add(8) {
            if transfers.len() == 12 {
                transfers.pop_front();
            }
            transfers.push_back(format!("{:04x}:{:04x} to {:04x}:{:04x}", before.0, before.1, after.0, after.1));
        }
        if let Err(message) = outcome {
            let recently = transfers.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            return Err(format!("{message}; the last jumps, calls and returns: {recently}"));
        }
    }
    Err(format!("the real-mode code ran {MOST_STEPS} instructions without returning (at {:04x}:{:04x})", machine.s.seg[CS], machine.s.ip))
}

/// A far return address on the stack, then a run: for calling a real-mode handler that
/// ends with `retf`. `flags_too` pushes the flags first, for one that ends with `iret`.
pub fn call_far<B: Bus>(bus: &mut B, state: &mut State, target: (u16, u16), stop: Stop, flags_too: bool) -> Result<(), String> {
    {
        let mut machine = Machine { s: &mut *state, bus: &mut *bus, over: None, wide: false, rep: None, start: 0 };
        if flags_too {
            let flags = machine.s.flags;
            machine.push(2, flags);
        }
        machine.push(2, u32::from(stop.0));
        machine.push(2, u32::from(stop.1));
    }
    state.seg[CS] = target.0;
    state.ip = target.1;
    run(bus, state, stop)
}

struct Machine<'a, B: Bus> {
    s: &'a mut State,
    bus: &'a mut B,
    /// The segment a prefix chose for this instruction's memory operand.
    over: Option<usize>,
    /// The operand-size prefix: 32-bit operands.
    wide: bool,
    /// A repeat prefix: true for `rep`/`repz`, false for `repnz`.
    rep: Option<bool>,
    /// Where this instruction began, for messages.
    start: u16,
}

/// Where a ModRM operand is.
#[derive(Clone, Copy)]
enum Rm {
    Reg(usize),
    Mem(usize, u16),
}

fn mask(size: u32) -> u32 {
    match size {
        1 => 0xff,
        2 => 0xffff,
        _ => 0xffff_ffff,
    }
}

fn sign(size: u32) -> u32 {
    1 << (size * 8 - 1)
}

fn extend(value: u32, size: u32) -> i64 {
    match size {
        1 => i64::from(value as u8 as i8),
        2 => i64::from(value as u16 as i16),
        _ => i64::from(value as i32),
    }
}

impl<B: Bus> Machine<'_, B> {
    fn linear(&self, segment: usize, offset: u16) -> u32 {
        (u32::from(self.s.seg[segment]) << 4) + u32::from(offset)
    }

    fn read(&mut self, segment: usize, offset: u16, size: u32) -> u32 {
        let mut value = 0;
        for i in 0..size {
            let at = self.linear(segment, offset.wrapping_add(i as u16));
            value |= u32::from(self.bus.read8(at)) << (8 * i);
        }
        value
    }

    fn write(&mut self, segment: usize, offset: u16, size: u32, value: u32) {
        for i in 0..size {
            let at = self.linear(segment, offset.wrapping_add(i as u16));
            self.bus.write8(at, (value >> (8 * i)) as u8);
        }
    }

    fn fetch8(&mut self) -> u32 {
        let value = self.read(CS, self.s.ip, 1);
        self.s.ip = self.s.ip.wrapping_add(1);
        value
    }

    fn fetch16(&mut self) -> u32 {
        let value = self.read(CS, self.s.ip, 2);
        self.s.ip = self.s.ip.wrapping_add(2);
        value
    }

    fn fetch(&mut self, size: u32) -> u32 {
        match size {
            1 => self.fetch8(),
            2 => self.fetch16(),
            _ => self.fetch16() | self.fetch16() << 16,
        }
    }

    fn reg(&self, index: usize, size: u32) -> u32 {
        match size {
            1 => (self.s.r[index & 3] >> if index >= 4 { 8 } else { 0 }) & 0xff,
            2 => self.s.r[index] & 0xffff,
            _ => self.s.r[index],
        }
    }

    fn set_reg(&mut self, index: usize, size: u32, value: u32) {
        match size {
            1 => {
                let (slot, shift) = (index & 3, if index >= 4 { 8 } else { 0 });
                self.s.r[slot] = self.s.r[slot] & !(0xff << shift) | (value & 0xff) << shift;
            }
            2 => self.s.r[index] = self.s.r[index] & !0xffff | value & 0xffff,
            _ => self.s.r[index] = value,
        }
    }

    fn word_reg(&self, index: usize) -> u16 {
        self.s.r[index] as u16
    }

    fn push(&mut self, size: u32, value: u32) {
        let sp = self.word_reg(SP).wrapping_sub(size as u16);
        self.set_reg(SP, 2, u32::from(sp));
        self.write(SS, sp, size, value);
    }

    fn pop(&mut self, size: u32) -> u32 {
        let sp = self.word_reg(SP);
        let value = self.read(SS, sp, size);
        self.set_reg(SP, 2, u32::from(sp.wrapping_add(size as u16)));
        value
    }

    /// The operand size of an instruction with a word form: 2, or 4 after the prefix.
    fn word(&self) -> u32 {
        if self.wide {
            4
        } else {
            2
        }
    }

    /// Reads a ModRM byte: the register field and the operand it names.
    fn modrm(&mut self) -> (usize, Rm) {
        let byte = self.fetch8();
        let (mode, field, rm) = (byte >> 6, ((byte >> 3) & 7) as usize, (byte & 7) as usize);
        if mode == 3 {
            return (field, Rm::Reg(rm));
        }
        let (bx, bp, si, di) = (self.word_reg(BX), self.word_reg(BP), self.word_reg(SI), self.word_reg(DI));
        let (base, mut segment) = match rm {
            0 => (bx.wrapping_add(si), DS),
            1 => (bx.wrapping_add(di), DS),
            2 => (bp.wrapping_add(si), SS),
            3 => (bp.wrapping_add(di), SS),
            4 => (si, DS),
            5 => (di, DS),
            6 => (bp, SS),
            _ => (bx, DS),
        };
        let (base, displacement) = match (mode, rm) {
            (0, 6) => {
                segment = DS;
                (0, self.fetch16() as u16)
            }
            (0, _) => (base, 0),
            (1, _) => (base, self.fetch8() as u8 as i8 as u16),
            _ => (base, self.fetch16() as u16),
        };
        (field, Rm::Mem(self.over.unwrap_or(segment), base.wrapping_add(displacement)))
    }

    fn get(&mut self, rm: Rm, size: u32) -> u32 {
        match rm {
            Rm::Reg(index) => self.reg(index, size),
            Rm::Mem(segment, offset) => self.read(segment, offset, size),
        }
    }

    fn put(&mut self, rm: Rm, size: u32, value: u32) {
        match rm {
            Rm::Reg(index) => self.set_reg(index, size, value),
            Rm::Mem(segment, offset) => self.write(segment, offset, size, value),
        }
    }

    fn flag(&self, bit: u32) -> bool {
        self.s.flags & bit != 0
    }

    fn set_flag(&mut self, bit: u32, on: bool) {
        if on {
            self.s.flags |= bit;
        } else {
            self.s.flags &= !bit;
        }
    }

    /// Sign, zero and parity from a result.
    fn result_flags(&mut self, result: u32, size: u32) {
        let result = result & mask(size);
        self.set_flag(ZF, result == 0);
        self.set_flag(SF, result & sign(size) != 0);
        self.set_flag(PF, (result as u8).count_ones() % 2 == 0);
    }

    fn add(&mut self, a: u32, b: u32, carry: u32, size: u32) -> u32 {
        let total = u64::from(a & mask(size)) + u64::from(b & mask(size)) + u64::from(carry);
        let result = total as u32 & mask(size);
        self.set_flag(CF, total > u64::from(mask(size)));
        self.set_flag(OF, (a ^ result) & (b ^ result) & sign(size) != 0);
        self.set_flag(AF, (a ^ b ^ result) & 0x10 != 0);
        self.result_flags(result, size);
        result
    }

    fn sub(&mut self, a: u32, b: u32, borrow: u32, size: u32) -> u32 {
        let (a, b) = (a & mask(size), b & mask(size));
        let result = a.wrapping_sub(b).wrapping_sub(borrow) & mask(size);
        self.set_flag(CF, u64::from(a) < u64::from(b) + u64::from(borrow));
        self.set_flag(OF, (a ^ b) & (a ^ result) & sign(size) != 0);
        self.set_flag(AF, (a ^ b ^ result) & 0x10 != 0);
        self.result_flags(result, size);
        result
    }

    fn logic(&mut self, result: u32, size: u32) -> u32 {
        let result = result & mask(size);
        self.set_flag(CF, false);
        self.set_flag(OF, false);
        self.set_flag(AF, false);
        self.result_flags(result, size);
        result
    }

    /// One of the eight arithmetic operations by its number in the encoding; `None` for
    /// `cmp`, which keeps the flags only.
    fn alu(&mut self, op: usize, a: u32, b: u32, size: u32) -> Option<u32> {
        let carry = u32::from(self.flag(CF));
        Some(match op {
            0 => self.add(a, b, 0, size),
            1 => self.logic(a | b, size),
            2 => self.add(a, b, carry, size),
            3 => self.sub(a, b, carry, size),
            4 => self.logic(a & b, size),
            5 => self.sub(a, b, 0, size),
            6 => self.logic(a ^ b, size),
            _ => {
                self.sub(a, b, 0, size);
                return None;
            }
        })
    }

    fn condition(&self, code: u32) -> bool {
        let (cf, zf, sf, of, pf) = (self.flag(CF), self.flag(ZF), self.flag(SF), self.flag(OF), self.flag(PF));
        let result = match code >> 1 {
            0 => of,
            1 => cf,
            2 => zf,
            3 => cf || zf,
            4 => sf,
            5 => pf,
            6 => sf != of,
            _ => zf || sf != of,
        };
        result != (code & 1 != 0)
    }

    fn shift(&mut self, op: usize, value: u32, count: u32, size: u32) -> u32 {
        let count = count & 0x1f;
        if count == 0 {
            return value;
        }
        let bits = size * 8;
        let value = value & mask(size);
        let msb = |v: u32| v & sign(size) != 0;
        match op {
            // rol
            0 => {
                let c = count % bits;
                let result = if c == 0 { value } else { (value << c | value >> (bits - c)) & mask(size) };
                self.set_flag(CF, result & 1 != 0);
                self.set_flag(OF, msb(result) != (result & 1 != 0));
                result
            }
            // ror
            1 => {
                let c = count % bits;
                let result = if c == 0 { value } else { (value >> c | value << (bits - c)) & mask(size) };
                self.set_flag(CF, msb(result));
                self.set_flag(OF, msb(result) != (result & (sign(size) >> 1) != 0));
                result
            }
            // rcl, rcr: one bit at a time through the carry
            2 | 3 => {
                let mut result = value;
                let mut carry = self.flag(CF);
                for _ in 0..count % (bits + 1) {
                    if op == 2 {
                        let out = msb(result);
                        result = (result << 1 | u32::from(carry)) & mask(size);
                        carry = out;
                    } else {
                        let out = result & 1 != 0;
                        result = result >> 1 | if carry { sign(size) } else { 0 };
                        carry = out;
                    }
                }
                self.set_flag(CF, carry);
                result
            }
            // shl, sal
            4 | 6 => {
                let wide = u64::from(value) << count;
                let result = wide as u32 & mask(size);
                self.set_flag(CF, wide >> bits & 1 != 0);
                self.set_flag(OF, msb(result) != (wide >> bits & 1 != 0));
                self.set_flag(AF, false);
                self.result_flags(result, size);
                result
            }
            // shr
            5 => {
                let result = if count >= 32 { 0 } else { value >> count };
                self.set_flag(CF, value >> (count - 1) & 1 != 0);
                self.set_flag(OF, msb(value));
                self.set_flag(AF, false);
                self.result_flags(result, size);
                result
            }
            // sar
            _ => {
                let signed = extend(value, size);
                let result = (signed >> count.min(63)) as u32 & mask(size);
                self.set_flag(CF, signed >> (count - 1).min(63) & 1 != 0);
                self.set_flag(OF, false);
                self.set_flag(AF, false);
                self.result_flags(result, size);
                result
            }
        }
    }

    /// Group 3's `mul`, `imul`, `div` and `idiv` on the accumulator.
    fn multiply_divide(&mut self, op: usize, operand: u32, size: u32) -> Result<(), String> {
        let operand = operand & mask(size);
        match op {
            4 | 5 => {
                let signed = op == 5;
                let accumulator = self.reg(AX, size);
                let product: i128 = if signed {
                    i128::from(extend(accumulator, size)) * i128::from(extend(operand, size))
                } else {
                    i128::from(accumulator) * i128::from(operand)
                };
                let low = product as u32 & mask(size);
                let high = (product >> (size * 8)) as u32 & mask(size);
                match size {
                    1 => self.set_reg(AX, 2, (high << 8) | low),
                    _ => {
                        self.set_reg(AX, size, low);
                        self.set_reg(DX, size, high);
                    }
                }
                let fits = if signed { i128::from(extend(low, size)) == product } else { high == 0 };
                self.set_flag(CF, !fits);
                self.set_flag(OF, !fits);
                Ok(())
            }
            _ => {
                let signed = op == 7;
                if operand == 0 {
                    return Err(format!("real-mode division by zero at {:04x}:{:04x}", self.s.seg[CS], self.start));
                }
                let dividend: i128 = match size {
                    1 => i128::from(self.reg(AX, 2)),
                    _ => i128::from(self.reg(DX, size)) << (size * 8) | i128::from(self.reg(AX, size)),
                };
                let (dividend, divisor) = if signed {
                    let width = size * 16;
                    let shifted = (dividend << (128 - width)) >> (128 - width);
                    (shifted, i128::from(extend(operand, size)))
                } else {
                    (dividend, i128::from(operand))
                };
                let (quotient, remainder) = (dividend / divisor, dividend % divisor);
                let fits = if signed {
                    quotient >= -(1_i128 << (size * 8 - 1)) && quotient < 1_i128 << (size * 8 - 1)
                } else {
                    quotient < 1_i128 << (size * 8)
                };
                if !fits {
                    return Err(format!("real-mode division overflow at {:04x}:{:04x}", self.s.seg[CS], self.start));
                }
                let (quotient, remainder) = (quotient as u32 & mask(size), remainder as u32 & mask(size));
                match size {
                    1 => self.set_reg(AX, 2, remainder << 8 | quotient),
                    _ => {
                        self.set_reg(AX, size, quotient);
                        self.set_reg(DX, size, remainder);
                    }
                }
                Ok(())
            }
        }
    }

    fn jump_relative(&mut self, displacement: u32, size: u32) {
        let displacement = if size == 1 { displacement as u8 as i8 as u16 } else { displacement as u16 };
        self.s.ip = self.s.ip.wrapping_add(displacement);
    }

    fn interrupt(&mut self, number: u8) -> Result<(), String> {
        if let Some((segment, offset)) = self.bus.handler(number) {
            let flags = self.s.flags;
            self.push(2, flags);
            self.push(2, u32::from(self.s.seg[CS]));
            self.push(2, u32::from(self.s.ip));
            self.set_flag(IF, false);
            self.s.seg[CS] = segment;
            self.s.ip = offset;
            return Ok(());
        }
        if self.bus.interrupt(self.s, number) {
            return Ok(());
        }
        Err(format!(
            "the runtime doesn't have real-mode int {number:02x}h with ax={:04x} bx={:04x} cx={:04x} dx={:04x} yet (called at {:04x}:{:04x})",
            self.s.r[AX] & 0xffff,
            self.s.r[BX] & 0xffff,
            self.s.r[CX] & 0xffff,
            self.s.r[DX] & 0xffff,
            self.s.seg[CS],
            self.start
        ))
    }

    /// The machine has jumped to the BIOS entry of an interrupt, with the frame an `int` pushed:
    /// the runtime answers it, and the return is an `iret` that keeps the carry flag the
    /// answer set, as the BIOS's handlers hand it back.
    fn bios_entry(&mut self, number: u8) -> Result<(), String> {
        if number == WINDOW_FUNCTION {
            // The window function is VBE function 4F05h with AX left out.
            self.s.r[AX] = self.s.r[AX] & !0xffff | 0x4f05;
            if !self.bus.interrupt(self.s, 0x10) {
                return Err(format!("the runtime doesn't have VBE function 4f05h for the window function (BH {:02x})", self.reg(7, 1)));
            }
            self.s.ip = self.pop(2) as u16;
            self.s.seg[CS] = self.pop(2) as u16;
            return Ok(());
        }
        if !self.bus.interrupt(self.s, number) {
            return Err(format!(
                "the runtime doesn't have real-mode int {number:02x}h with ax={:04x} bx={:04x} cx={:04x} dx={:04x} yet (reached by a jump to its BIOS entry)",
                self.s.r[AX] & 0xffff,
                self.s.r[BX] & 0xffff,
                self.s.r[CX] & 0xffff,
                self.s.r[DX] & 0xffff
            ));
        }
        let carry = self.s.flags & CF;
        self.s.ip = self.pop(2) as u16;
        self.s.seg[CS] = self.pop(2) as u16;
        let flags = self.pop(2);
        self.s.flags = (flags & FLAGS_KEPT & !CF) | carry | 2;
        Ok(())
    }

    fn unsupported(&self, opcode: &str) -> String {
        format!("real-mode opcode {opcode} at {:04x}:{:04x} isn't supported", self.s.seg[CS], self.start)
    }

    /// One string instruction, repeated as the prefix says.
    fn string(&mut self, opcode: u32) -> Result<(), String> {
        let size = if opcode & 1 == 0 { 1 } else { self.word() };
        let source = self.over.unwrap_or(DS);
        let step = if self.flag(DF) { (size as u16).wrapping_neg() } else { size as u16 };
        let compares = matches!(opcode, 0xa6 | 0xa7 | 0xae | 0xaf);
        loop {
            if self.rep.is_some() && self.word_reg(CX) == 0 {
                return Ok(());
            }
            let (si, di) = (self.word_reg(SI), self.word_reg(DI));
            match opcode {
                0xa4 | 0xa5 => {
                    let value = self.read(source, si, size);
                    self.write(ES, di, size, value);
                    self.set_reg(SI, 2, u32::from(si.wrapping_add(step)));
                    self.set_reg(DI, 2, u32::from(di.wrapping_add(step)));
                }
                0xa6 | 0xa7 => {
                    let (a, b) = (self.read(source, si, size), self.read(ES, di, size));
                    self.sub(a, b, 0, size);
                    self.set_reg(SI, 2, u32::from(si.wrapping_add(step)));
                    self.set_reg(DI, 2, u32::from(di.wrapping_add(step)));
                }
                0xaa | 0xab => {
                    let value = self.reg(AX, size);
                    self.write(ES, di, size, value);
                    self.set_reg(DI, 2, u32::from(di.wrapping_add(step)));
                }
                0xac | 0xad => {
                    let value = self.read(source, si, size);
                    self.set_reg(AX, size, value);
                    self.set_reg(SI, 2, u32::from(si.wrapping_add(step)));
                }
                _ => {
                    let (a, b) = (self.reg(AX, size), self.read(ES, di, size));
                    self.sub(a, b, 0, size);
                    self.set_reg(DI, 2, u32::from(di.wrapping_add(step)));
                }
            }
            let Some(while_equal) = self.rep else { return Ok(()) };
            let count = self.word_reg(CX).wrapping_sub(1);
            self.set_reg(CX, 2, u32::from(count));
            // `repz` goes on while the operands are equal, `repnz` while they differ.
            if compares && self.flag(ZF) != while_equal {
                return Ok(());
            }
        }
    }

    fn step(&mut self) -> Result<(), String> {
        self.over = None;
        self.wide = false;
        self.rep = None;
        self.start = self.s.ip;
        if self.s.seg[CS] == BIOS_SEGMENT && (BIOS_ENTRIES..BIOS_ENTRIES + 0x100).contains(&self.s.ip) {
            return self.bios_entry((self.s.ip - BIOS_ENTRIES) as u8);
        }
        // Two zero bytes are `add [bx+si],al`: far more likely memory that holds no code, a
        // jump through a vector nobody set, than an instruction.
        if self.read(CS, self.s.ip, 2) == 0 {
            return Err(format!("real-mode code runs into zeroed memory at {:04x}:{:04x}", self.s.seg[CS], self.s.ip));
        }
        let mut opcode = self.fetch8();
        loop {
            match opcode {
                0x26 => self.over = Some(ES),
                0x2e => self.over = Some(CS),
                0x36 => self.over = Some(SS),
                0x3e => self.over = Some(DS),
                0x64 => self.over = Some(FS),
                0x65 => self.over = Some(GS),
                0x66 => self.wide = true,
                0xf0 => {}
                0xf2 => self.rep = Some(false),
                0xf3 => self.rep = Some(true),
                0x67 => return Err(self.unsupported("67 (32-bit addressing)")),
                _ => break,
            }
            opcode = self.fetch8();
        }
        let word = self.word();
        match opcode {
            // The arithmetic block: add, or, adc, sbb, and, sub, xor, cmp in six forms each.
            0x00..=0x3f if opcode & 7 < 6 => {
                let op = (opcode >> 3) as usize;
                let size = if opcode & 1 == 0 { 1 } else { word };
                match opcode & 7 {
                    0 | 1 => {
                        let (field, rm) = self.modrm();
                        let (a, b) = (self.get(rm, size), self.reg(field, size));
                        if let Some(result) = self.alu(op, a, b, size) {
                            self.put(rm, size, result);
                        }
                    }
                    2 | 3 => {
                        let (field, rm) = self.modrm();
                        let (a, b) = (self.reg(field, size), self.get(rm, size));
                        if let Some(result) = self.alu(op, a, b, size) {
                            self.set_reg(field, size, result);
                        }
                    }
                    _ => {
                        let b = self.fetch(size);
                        let a = self.reg(AX, size);
                        if let Some(result) = self.alu(op, a, b, size) {
                            self.set_reg(AX, size, result);
                        }
                    }
                }
            }
            // push and pop of the segment registers.
            0x06 | 0x0e | 0x16 | 0x1e => {
                let value = u32::from(self.s.seg[(opcode >> 3) as usize]);
                self.push(word, value);
            }
            0x07 | 0x17 | 0x1f => {
                let value = self.pop(word);
                self.s.seg[(opcode >> 3) as usize] = value as u16;
            }
            0x40..=0x47 => {
                let index = (opcode & 7) as usize;
                let cf = self.flag(CF);
                let value = self.reg(index, word);
                let result = self.add(value, 1, 0, word);
                self.set_flag(CF, cf);
                self.set_reg(index, word, result);
            }
            0x48..=0x4f => {
                let index = (opcode & 7) as usize;
                let cf = self.flag(CF);
                let value = self.reg(index, word);
                let result = self.sub(value, 1, 0, word);
                self.set_flag(CF, cf);
                self.set_reg(index, word, result);
            }
            0x50..=0x57 => {
                let index = (opcode & 7) as usize;
                // `push sp` pushes the value from before the instruction.
                let value = self.reg(index, word);
                self.push(word, value);
            }
            0x58..=0x5f => {
                let value = self.pop(word);
                self.set_reg((opcode & 7) as usize, word, value);
            }
            0x60 => {
                let before = self.reg(SP, word);
                for index in [AX, CX, DX, BX] {
                    let value = self.reg(index, word);
                    self.push(word, value);
                }
                self.push(word, before);
                for index in [BP, SI, DI] {
                    let value = self.reg(index, word);
                    self.push(word, value);
                }
            }
            0x61 => {
                for index in [DI, SI, BP] {
                    let value = self.pop(word);
                    self.set_reg(index, word, value);
                }
                self.pop(word);
                for index in [BX, DX, CX, AX] {
                    let value = self.pop(word);
                    self.set_reg(index, word, value);
                }
            }
            0x68 => {
                let value = self.fetch(word);
                self.push(word, value);
            }
            0x6a => {
                let value = self.fetch8() as u8 as i8 as i32 as u32;
                self.push(word, value & mask(word));
            }
            0x69 | 0x6b => {
                let (field, rm) = self.modrm();
                let immediate = if opcode == 0x69 { self.fetch(word) } else { self.fetch8() as u8 as i8 as i32 as u32 };
                let value = self.get(rm, word);
                self.signed_product(field, extend(value, word), extend(immediate, word), word);
            }
            0x70..=0x7f => {
                let displacement = self.fetch8();
                if self.condition(opcode & 0xf) {
                    self.jump_relative(displacement, 1);
                }
            }
            0x80 | 0x81 | 0x82 | 0x83 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (field, rm) = self.modrm();
                let immediate = if opcode == 0x81 { self.fetch(size) } else { self.fetch8() as u8 as i8 as i32 as u32 & mask(size) };
                let a = self.get(rm, size);
                if let Some(result) = self.alu(field, a, immediate, size) {
                    self.put(rm, size, result);
                }
            }
            0x84 | 0x85 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (field, rm) = self.modrm();
                let (a, b) = (self.get(rm, size), self.reg(field, size));
                self.logic(a & b, size);
            }
            0x86 | 0x87 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (field, rm) = self.modrm();
                let (a, b) = (self.get(rm, size), self.reg(field, size));
                self.put(rm, size, b);
                self.set_reg(field, size, a);
            }
            0x88 | 0x89 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (field, rm) = self.modrm();
                let value = self.reg(field, size);
                self.put(rm, size, value);
            }
            0x8a | 0x8b => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (field, rm) = self.modrm();
                let value = self.get(rm, size);
                self.set_reg(field, size, value);
            }
            0x8c => {
                let (field, rm) = self.modrm();
                if field > 5 {
                    return Err(self.unsupported("8c with a segment register above GS"));
                }
                let value = u32::from(self.s.seg[field]);
                self.put(rm, if matches!(rm, Rm::Reg(_)) { word } else { 2 }, value);
            }
            0x8d => {
                let (field, rm) = self.modrm();
                let Rm::Mem(_, offset) = rm else { return Err(self.unsupported("8d with a register operand")) };
                self.set_reg(field, word, u32::from(offset));
            }
            0x8e => {
                let (field, rm) = self.modrm();
                if field > 5 || field == CS {
                    return Err(self.unsupported("8e into CS"));
                }
                self.s.seg[field] = self.get(rm, 2) as u16;
            }
            0x8f => {
                let value = self.pop(word);
                let (_, rm) = self.modrm();
                self.put(rm, word, value);
            }
            0x90 => {}
            0x91..=0x97 => {
                let index = (opcode & 7) as usize;
                let (a, b) = (self.reg(AX, word), self.reg(index, word));
                self.set_reg(AX, word, b);
                self.set_reg(index, word, a);
            }
            // cbw, cwde
            0x98 => {
                if self.wide {
                    let value = self.reg(AX, 2) as u16 as i16 as i32 as u32;
                    self.set_reg(AX, 4, value);
                } else {
                    let value = self.reg(AX, 1) as u8 as i8 as i16 as u16 as u32;
                    self.set_reg(AX, 2, value);
                }
            }
            // cwd, cdq
            0x99 => {
                let negative = self.reg(AX, word) & sign(word) != 0;
                self.set_reg(DX, word, if negative { mask(word) } else { 0 });
            }
            0x9a => {
                let offset = self.fetch16();
                let segment = self.fetch16();
                self.push(2, u32::from(self.s.seg[CS]));
                self.push(2, u32::from(self.s.ip));
                self.s.seg[CS] = segment as u16;
                self.s.ip = offset as u16;
            }
            0x9c => {
                let flags = self.s.flags | 2;
                self.push(word, flags);
            }
            0x9d => {
                let flags = self.pop(word);
                self.s.flags = flags & FLAGS_KEPT | 2;
            }
            // sahf, lahf
            0x9e => {
                let ah = self.reg(4, 1);
                self.s.flags = self.s.flags & !0xd5 | ah & 0xd5;
            }
            0x9f => {
                let flags = self.s.flags & 0xd5 | 2;
                self.set_reg(4, 1, flags);
            }
            0xa0..=0xa3 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let offset = self.fetch16() as u16;
                let segment = self.over.unwrap_or(DS);
                if opcode < 0xa2 {
                    let value = self.read(segment, offset, size);
                    self.set_reg(AX, size, value);
                } else {
                    let value = self.reg(AX, size);
                    self.write(segment, offset, size, value);
                }
            }
            0xa4..=0xa7 | 0xaa..=0xaf => self.string(opcode)?,
            0xa8 | 0xa9 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let immediate = self.fetch(size);
                let value = self.reg(AX, size);
                self.logic(value & immediate, size);
            }
            0xb0..=0xb7 => {
                let value = self.fetch8();
                self.set_reg((opcode & 7) as usize, 1, value);
            }
            0xb8..=0xbf => {
                let value = self.fetch(word);
                self.set_reg((opcode & 7) as usize, word, value);
            }
            0xc0 | 0xc1 | 0xd0..=0xd3 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (field, rm) = self.modrm();
                let count = match opcode {
                    0xc0 | 0xc1 => self.fetch8(),
                    0xd0 | 0xd1 => 1,
                    _ => self.reg(CX, 1),
                };
                let value = self.get(rm, size);
                let result = self.shift(field, value, count, size);
                self.put(rm, size, result);
            }
            0xc2 | 0xc3 => {
                let release = if opcode == 0xc2 { self.fetch16() as u16 } else { 0 };
                self.s.ip = self.pop(2) as u16;
                let sp = self.word_reg(SP).wrapping_add(release);
                self.set_reg(SP, 2, u32::from(sp));
            }
            0xc4 | 0xc5 => {
                let (field, rm) = self.modrm();
                let Rm::Mem(segment, offset) = rm else { return Err(self.unsupported("a far-pointer load from a register")) };
                let value = self.read(segment, offset, word);
                let selector = self.read(segment, offset.wrapping_add(word as u16), 2) as u16;
                self.set_reg(field, word, value);
                self.s.seg[if opcode == 0xc4 { ES } else { DS }] = selector;
            }
            0xc6 | 0xc7 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (_, rm) = self.modrm();
                let value = self.fetch(size);
                self.put(rm, size, value);
            }
            0xc8 => {
                let (frame, level) = (self.fetch16(), self.fetch8());
                if level != 0 {
                    return Err(self.unsupported("enter with a nesting level"));
                }
                let bp = self.reg(BP, 2);
                self.push(2, bp);
                let sp = self.word_reg(SP);
                self.set_reg(BP, 2, u32::from(sp));
                self.set_reg(SP, 2, u32::from(sp.wrapping_sub(frame as u16)));
            }
            0xc9 => {
                let bp = self.reg(BP, 2);
                self.set_reg(SP, 2, bp);
                let value = self.pop(2);
                self.set_reg(BP, 2, value);
            }
            0xca | 0xcb => {
                let release = if opcode == 0xca { self.fetch16() as u16 } else { 0 };
                self.s.ip = self.pop(2) as u16;
                self.s.seg[CS] = self.pop(2) as u16;
                let sp = self.word_reg(SP).wrapping_add(release);
                self.set_reg(SP, 2, u32::from(sp));
            }
            0xcc => self.interrupt(3)?,
            0xcd => {
                let number = self.fetch8() as u8;
                self.interrupt(number)?;
            }
            0xcf => {
                self.s.ip = self.pop(2) as u16;
                self.s.seg[CS] = self.pop(2) as u16;
                let flags = self.pop(2);
                self.s.flags = flags & FLAGS_KEPT | 2;
            }
            // xlat
            0xd7 => {
                let offset = self.word_reg(BX).wrapping_add(self.reg(AX, 1) as u16);
                let value = self.read(self.over.unwrap_or(DS), offset, 1);
                self.set_reg(AX, 1, value);
            }
            0xe0..=0xe3 => {
                let displacement = self.fetch8();
                let count = self.word_reg(CX).wrapping_sub(u16::from(opcode != 0xe3));
                if opcode != 0xe3 {
                    self.set_reg(CX, 2, u32::from(count));
                }
                let taken = match opcode {
                    0xe0 => count != 0 && !self.flag(ZF),
                    0xe1 => count != 0 && self.flag(ZF),
                    0xe2 => count != 0,
                    _ => count == 0,
                };
                if taken {
                    self.jump_relative(displacement, 1);
                }
            }
            0xe4..=0xe7 | 0xec..=0xef => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let port = if opcode < 0xe8 { self.fetch8() as u16 } else { self.word_reg(DX) };
                if opcode & 2 == 0 {
                    let value = self.bus.port_in(port, size);
                    self.set_reg(AX, size, value);
                } else {
                    let value = self.reg(AX, size);
                    self.bus.port_out(port, size, value);
                }
            }
            0xe8 => {
                let displacement = self.fetch16();
                self.push(2, u32::from(self.s.ip));
                self.jump_relative(displacement, 2);
            }
            0xe9 => {
                let displacement = self.fetch16();
                self.jump_relative(displacement, 2);
            }
            0xea => {
                let offset = self.fetch16();
                let segment = self.fetch16();
                self.s.seg[CS] = segment as u16;
                self.s.ip = offset as u16;
            }
            0xeb => {
                let displacement = self.fetch8();
                self.jump_relative(displacement, 1);
            }
            0xf5 => {
                let carry = self.flag(CF);
                self.set_flag(CF, !carry);
            }
            0xf6 | 0xf7 => {
                let size = if opcode & 1 == 0 { 1 } else { word };
                let (field, rm) = self.modrm();
                let value = self.get(rm, size);
                match field {
                    0 | 1 => {
                        let immediate = self.fetch(size);
                        self.logic(value & immediate, size);
                    }
                    2 => self.put(rm, size, !value & mask(size)),
                    3 => {
                        let result = self.sub(0, value, 0, size);
                        self.set_flag(CF, value & mask(size) != 0);
                        self.put(rm, size, result);
                    }
                    _ => self.multiply_divide(field, value, size)?,
                }
            }
            0xf8 => self.set_flag(CF, false),
            0xf9 => self.set_flag(CF, true),
            0xfa => self.set_flag(IF, false),
            0xfb => self.set_flag(IF, true),
            0xfc => self.set_flag(DF, false),
            0xfd => self.set_flag(DF, true),
            0xfe | 0xff => {
                let size = if opcode == 0xfe { 1 } else { word };
                let (field, rm) = self.modrm();
                match field {
                    0 | 1 => {
                        let cf = self.flag(CF);
                        let value = self.get(rm, size);
                        let result = if field == 0 { self.add(value, 1, 0, size) } else { self.sub(value, 1, 0, size) };
                        self.set_flag(CF, cf);
                        self.put(rm, size, result);
                    }
                    2 if opcode == 0xff => {
                        let target = self.get(rm, 2);
                        self.push(2, u32::from(self.s.ip));
                        self.s.ip = target as u16;
                    }
                    3 if opcode == 0xff => {
                        let Rm::Mem(segment, offset) = rm else { return Err(self.unsupported("ff /3 with a register")) };
                        let (target, selector) = (self.read(segment, offset, 2), self.read(segment, offset.wrapping_add(2), 2));
                        self.push(2, u32::from(self.s.seg[CS]));
                        self.push(2, u32::from(self.s.ip));
                        self.s.seg[CS] = selector as u16;
                        self.s.ip = target as u16;
                    }
                    4 if opcode == 0xff => self.s.ip = self.get(rm, 2) as u16,
                    5 if opcode == 0xff => {
                        let Rm::Mem(segment, offset) = rm else { return Err(self.unsupported("ff /5 with a register")) };
                        let (target, selector) = (self.read(segment, offset, 2), self.read(segment, offset.wrapping_add(2), 2));
                        self.s.seg[CS] = selector as u16;
                        self.s.ip = target as u16;
                    }
                    6 if opcode == 0xff => {
                        let value = self.get(rm, word);
                        self.push(word, value);
                    }
                    _ => return Err(self.unsupported(&format!("{opcode:02x} /{field}"))),
                }
            }
            0x0f => {
                let second = self.fetch8();
                self.two_byte(second)?;
            }
            _ => return Err(self.unsupported(&format!("{opcode:02x}"))),
        }
        Ok(())
    }

    /// `imul` into a register, with the carry and overflow flags set when the product doesn't fit.
    fn signed_product(&mut self, register: usize, a: i64, b: i64, size: u32) {
        let product = i128::from(a) * i128::from(b);
        let low = product as u32 & mask(size);
        let fits = i128::from(extend(low, size)) == product;
        self.set_flag(CF, !fits);
        self.set_flag(OF, !fits);
        self.set_reg(register, size, low);
    }

    /// The instructions after the `0f` escape that the 16-bit code uses.
    fn two_byte(&mut self, opcode: u32) -> Result<(), String> {
        let word = self.word();
        match opcode {
            0x80..=0x8f => {
                let displacement = self.fetch16();
                if self.condition(opcode & 0xf) {
                    self.jump_relative(displacement, 2);
                }
            }
            0x90..=0x9f => {
                let (_, rm) = self.modrm();
                let value = u32::from(self.condition(opcode & 0xf));
                self.put(rm, 1, value);
            }
            0xa0 | 0xa8 => {
                let value = u32::from(self.s.seg[if opcode == 0xa0 { FS } else { GS }]);
                self.push(word, value);
            }
            0xa1 | 0xa9 => {
                let value = self.pop(word) as u16;
                self.s.seg[if opcode == 0xa1 { FS } else { GS }] = value;
            }
            0xaf => {
                let (field, rm) = self.modrm();
                let (a, b) = (self.reg(field, word), self.get(rm, word));
                self.signed_product(field, extend(a, word), extend(b, word), word);
            }
            0xb4 | 0xb5 => {
                let (field, rm) = self.modrm();
                let Rm::Mem(segment, offset) = rm else { return Err(self.unsupported("lfs or lgs from a register")) };
                let value = self.read(segment, offset, word);
                let selector = self.read(segment, offset.wrapping_add(word as u16), 2) as u16;
                self.set_reg(field, word, value);
                self.s.seg[if opcode == 0xb4 { FS } else { GS }] = selector;
            }
            0xb6 | 0xb7 | 0xbe | 0xbf => {
                let source = if opcode & 1 == 0 { 1 } else { 2 };
                let (field, rm) = self.modrm();
                let value = self.get(rm, source);
                let value = if opcode >= 0xbe { extend(value, source) as u32 & mask(word) } else { value };
                self.set_reg(field, word, value);
            }
            _ => return Err(self.unsupported(&format!("0f {opcode:02x}"))),
        }
        Ok(())
    }
}

/// A table for tests and for callers that keep real-mode vectors: the program's own handlers.
pub type Vectors = HashMap<u8, (u16, u16)>;

#[cfg(test)]
mod tests {
    use super::*;

    /// A megabyte of memory, the program's vectors and what the machine asked of the world.
    struct Test {
        memory: Vec<u8>,
        vectors: Vectors,
        interrupts: Vec<u8>,
        ports: Vec<(u16, u32, u32)>,
        /// AX as the runtime saw it at the last `int 10h`.
        video_ax: u32,
    }

    impl Test {
        fn new() -> Self {
            Test { memory: vec![0; 0x11_0000], vectors: Vectors::new(), interrupts: Vec::new(), ports: Vec::new(), video_ax: 0 }
        }

        /// Puts code at 0100:0000 (linear 0x1000) and returns a state ready to run it, with the
        /// stack at 0200:0100 and the data segments at 0300.
        fn load(&mut self, code: &[u8]) -> State {
            self.memory[0x1000..0x1000 + code.len()].copy_from_slice(code);
            let mut state = State::default();
            state.seg = [0x300, 0x100, 0x200, 0x300, 0, 0];
            state.r[SP] = 0x100;
            state
        }
    }

    impl Bus for Test {
        fn read8(&mut self, linear: u32) -> u8 {
            self.memory[linear as usize]
        }
        fn write8(&mut self, linear: u32, value: u8) {
            self.memory[linear as usize] = value;
        }
        fn handler(&self, number: u8) -> Option<(u16, u16)> {
            self.vectors.get(&number).copied()
        }
        fn interrupt(&mut self, state: &mut State, number: u8) -> bool {
            self.interrupts.push(number);
            if number == 0x21 {
                state.r[AX] = 0x1234;
                state.flags |= CF;
                true
            } else if number == 0x10 {
                self.video_ax = state.r[AX];
                state.r[DX] = 0x77;
                true
            } else {
                false
            }
        }
        fn port_in(&mut self, port: u16, size: u32) -> u32 {
            self.ports.push((port, size, u32::MAX));
            0x5a
        }
        fn port_out(&mut self, port: u16, size: u32, value: u32) {
            self.ports.push((port, size, value));
        }
    }

    /// Runs `code` until it returns to 0100:ffff with a near `ret`.
    fn run_code(test: &mut Test, code: &[u8]) -> State {
        let mut state = test.load(code);
        // The return address for the final `ret`.
        state.r[SP] -= 2;
        test.memory[0x2000 + state.r[SP] as usize] = 0xff;
        test.memory[0x2000 + state.r[SP] as usize + 1] = 0xff;
        run(test, &mut state, (0x100, 0xffff)).unwrap();
        state
    }

    #[test]
    fn moves_and_adds_set_the_flags_of_the_width() {
        // mov al,0xff; add al,1 (carry, zero); pushf; pop cx; mov bx,0x7fff; add bx,1 (overflow, sign); ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xb0, 0xff, 0x04, 0x01, 0x9c, 0x59, 0xbb, 0xff, 0x7f, 0x83, 0xc3, 0x01, 0xc3]);
        assert_eq!(state.r[AX] & 0xff, 0);
        assert_eq!(state.r[BX] & 0xffff, 0x8000);
        assert!(state.flags & OF != 0 && state.flags & SF != 0 && state.flags & ZF == 0);
        // The flags after the first add, which `pushf` and `pop cx` kept: carry and zero.
        assert!(state.r[CX] & CF != 0 && state.r[CX] & ZF != 0);
    }

    #[test]
    fn a_double_word_add_carries_through_adc() {
        // mov ax,0xffff; mov dx,0; add ax,1; adc dx,0; ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xb8, 0xff, 0xff, 0xba, 0, 0, 0x05, 1, 0, 0x83, 0xd2, 0, 0xc3]);
        assert_eq!((state.r[DX] & 0xffff, state.r[AX] & 0xffff), (1, 0));
    }

    #[test]
    fn loops_and_conditional_jumps_count() {
        // mov cx,5; xor ax,ax; L: add ax,cx; dec cx; jne L; ret   (ax = 15)
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xb9, 5, 0, 0x31, 0xc0, 0x01, 0xc8, 0x49, 0x75, 0xfb, 0xc3]);
        assert_eq!(state.r[AX] & 0xffff, 15);
        assert_eq!(state.r[CX] & 0xffff, 0);
    }

    #[test]
    fn memory_operands_use_the_right_segments() {
        // mov word [bx+si+2],0x1234 (DS); mov ax,[bp+4] (SS); mov cx,es:[0]; ret
        let mut test = Test::new();
        test.memory[0x2000 + 0x10 + 4] = 0x78; // SS:BP+4
        test.memory[0x2000 + 0x10 + 5] = 0x56;
        test.memory[0x3000] = 0x34; // ES:0 (ES = DS = 0x300)
        test.memory[0x3001] = 0x12;
        let mut state = test.load(&[0xc7, 0x40, 0x02, 0x34, 0x12, 0x8b, 0x46, 0x04, 0x26, 0x8b, 0x0e, 0, 0, 0xc3]);
        state.r[BX] = 0x10;
        state.r[SI] = 0x04;
        state.r[BP] = 0x10;
        state.r[SP] -= 2;
        test.memory[0x2000 + state.r[SP] as usize] = 0xff;
        test.memory[0x2000 + state.r[SP] as usize + 1] = 0xff;
        run(&mut test, &mut state, (0x100, 0xffff)).unwrap();
        assert_eq!(u16::from_le_bytes([test.memory[0x3000 + 0x10 + 4 + 2], test.memory[0x3000 + 0x10 + 4 + 3]]), 0x1234);
        assert_eq!(state.r[AX] & 0xffff, 0x5678);
        assert_eq!(state.r[CX] & 0xffff, 0x1234);
    }

    #[test]
    fn rep_stos_and_movs_copy_and_fill() {
        // cld; mov di,0x20; mov cx,4; mov ax,0xabcd; rep stosw; mov si,0x20; mov di,0x40; mov cx,8; rep movsb; ret
        let mut test = Test::new();
        let code = [0xfc, 0xbf, 0x20, 0, 0xb9, 4, 0, 0xb8, 0xcd, 0xab, 0xf3, 0xab, 0xbe, 0x20, 0, 0xbf, 0x40, 0, 0xb9, 8, 0, 0xf3, 0xa4, 0xc3];
        let mut state = test.load(&code);
        state.seg[ES] = 0x300;
        state.r[SP] -= 2;
        test.memory[0x2000 + state.r[SP] as usize] = 0xff;
        test.memory[0x2000 + state.r[SP] as usize + 1] = 0xff;
        run(&mut test, &mut state, (0x100, 0xffff)).unwrap();
        assert_eq!(&test.memory[0x3020..0x3028], &[0xcd, 0xab, 0xcd, 0xab, 0xcd, 0xab, 0xcd, 0xab]);
        assert_eq!(&test.memory[0x3040..0x3048], &[0xcd, 0xab, 0xcd, 0xab, 0xcd, 0xab, 0xcd, 0xab]);
        assert_eq!(state.r[CX] & 0xffff, 0);
    }

    #[test]
    fn call_enter_leave_and_far_returns_keep_the_stack_straight() {
        // call F; ret ; F: enter 4,0; mov word [bp-2],7; leave; ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xe8, 1, 0, 0xc3, 0xc8, 4, 0, 0, 0xc7, 0x46, 0xfe, 7, 0, 0xc9, 0xc3]);
        assert_eq!(state.r[SP] & 0xffff, 0x100);
        // The local was written below the old frame.
        assert_eq!(test.memory[0x2000 + 0xf8], 7);
    }

    #[test]
    fn far_calls_and_lret_cross_segments() {
        // call far 0150:0000 ; ret.  At 0150:0000 (linear 0x1500): mov ax,0x4242; retf
        let mut test = Test::new();
        test.memory[0x1500..0x1505].copy_from_slice(&[0xb8, 0x42, 0x42, 0xcb, 0]);
        let state = run_code(&mut test, &[0x9a, 0, 0, 0x50, 0x01, 0xc3]);
        assert_eq!(state.r[AX] & 0xffff, 0x4242);
        assert_eq!(state.seg[CS], 0x100);
    }

    #[test]
    fn multiplication_and_division_use_the_wide_accumulator() {
        // mov ax,300; mov bx,500; mul bx (dx:ax = 150000); mov cx,1000; div cx (ax = 150, dx = 0); ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xb8, 0x2c, 1, 0xbb, 0xf4, 1, 0xf7, 0xe3, 0xb9, 0xe8, 3, 0xf7, 0xf1, 0xc3]);
        assert_eq!((state.r[AX] & 0xffff, state.r[DX] & 0xffff), (150, 0));
        // idiv of a negative number: -7 / 2 = -3 remainder -1
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xb8, 0xf9, 0xff, 0x99, 0xb9, 2, 0, 0xf7, 0xf9, 0xc3]);
        assert_eq!((state.r[AX] & 0xffff, state.r[DX] & 0xffff), (0xfffd, 0xffff));
    }

    #[test]
    fn shifts_and_the_sign_extending_moves() {
        // mov ax,0x8001; shl ax,1 (carry set, ax 2); pushf; pop cx; mov al,0x80; cbw (ax 0xff80);
        // sar ax,2 (0xffe0); ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xb8, 1, 0x80, 0xd1, 0xe0, 0x9c, 0x59, 0xb0, 0x80, 0x98, 0xc1, 0xf8, 2, 0xc3]);
        assert_eq!(state.r[AX] & 0xffff, 0xffe0);
        assert!(state.r[CX] & CF != 0);
    }

    #[test]
    fn the_operand_size_prefix_makes_32_bit_operands() {
        // mov dword [0x10],0x10000000 ; test dword [0x10],0x10000000 ; ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0x66, 0xc7, 0x06, 0x10, 0, 0, 0, 0, 0x10, 0x66, 0xf7, 0x06, 0x10, 0, 0, 0, 0, 0x10, 0xc3]);
        assert_eq!(&test.memory[0x3010..0x3014], &[0, 0, 0, 0x10]);
        assert!(state.flags & ZF == 0);
    }

    #[test]
    fn interrupts_go_to_the_programs_handler_or_to_the_runtime() {
        // int 0x21 (the runtime: sets ax and carry); int 0x60 (the program's handler: mov bx,9; iret); ret
        let mut test = Test::new();
        test.memory[0x1600..0x1604].copy_from_slice(&[0xbb, 9, 0, 0xcf]);
        test.vectors.insert(0x60, (0x160, 0));
        let state = run_code(&mut test, &[0xcd, 0x21, 0xcd, 0x60, 0xc3]);
        assert_eq!(test.interrupts, vec![0x21]);
        assert_eq!((state.r[AX] & 0xffff, state.r[BX] & 0xffff), (0x1234, 9));
        assert_eq!(state.r[SP] & 0xffff, 0x100);
    }

    #[test]
    fn a_jump_to_a_bios_entry_is_answered_by_the_runtime_and_returns_as_iret() {
        // int 60h, whose handler is `jmp far cs:[0x20]` to the BIOS entry of int 21h
        // (F000:1021); the runtime sets ax and the carry flag; ret.
        let mut test = Test::new();
        test.memory[0x1600..0x1605].copy_from_slice(&[0x2e, 0xff, 0x2e, 0x20, 0x00]);
        test.memory[0x1620..0x1624].copy_from_slice(&[0x21, 0x10, 0x00, 0xf0]);
        test.vectors.insert(0x60, (0x160, 0));
        let state = run_code(&mut test, &[0xcd, 0x60, 0xc3]);
        assert_eq!(state.r[AX] & 0xffff, 0x1234);
        assert!(state.flags & CF != 0, "the answer's carry flag is handed back");
        assert_eq!(state.r[SP] & 0xffff, 0x100);
        assert_eq!(test.interrupts, vec![0x21]);
    }

    #[test]
    fn the_window_function_is_vbe_4f05_and_returns_with_a_far_return() {
        // mov bx,0x0100 (BH 1: get); mov ax,0x4f06 (any AX: the function sets its own);
        // call far F000:10F5; ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xbb, 0x00, 0x01, 0xb8, 0x06, 0x4f, 0x9a, 0xf5, 0x10, 0x00, 0xf0, 0xc3]);
        assert_eq!(test.video_ax & 0xffff, 0x4f05);
        assert_eq!(state.r[DX] & 0xffff, 0x77);
        assert_eq!(state.r[BX] & 0xffff, 0x0100);
        assert_eq!(state.r[SP] & 0xffff, 0x100, "a far call and its far return leave the stack as it was");
    }

    #[test]
    fn the_window_function_works_through_an_int_stub_too() {
        // int 60h, whose handler is `jmp far cs:[0x20]` to the window function: the iret frame
        // the `int` pushed is left unread on the stack, as a far return leaves it.
        let mut test = Test::new();
        test.memory[0x1600..0x1605].copy_from_slice(&[0x2e, 0xff, 0x2e, 0x20, 0x00]);
        test.memory[0x1620..0x1624].copy_from_slice(&[0xf5, 0x10, 0x00, 0xf0]);
        test.vectors.insert(0x60, (0x160, 0));
        let mut state = test.load(&[0xcd, 0x60, 0xc3]);
        // The caller is a runtime call that ends where the far return goes.
        call_far(&mut test, &mut state, (0x100, 0), (0x100, 2), true).unwrap();
        assert_eq!(test.video_ax & 0xffff, 0x4f05);
    }

    #[test]
    fn a_bios_entry_the_runtime_doesnt_know_is_an_error() {
        let mut test = Test::new();
        test.memory[0x1600..0x1605].copy_from_slice(&[0x2e, 0xff, 0x2e, 0x20, 0x00]);
        test.memory[0x1620..0x1624].copy_from_slice(&[0x16, 0x10, 0x00, 0xf0]);
        test.vectors.insert(0x60, (0x160, 0));
        let mut state = test.load(&[0xcd, 0x60, 0xc3]);
        let error = run(&mut test, &mut state, (0x100, 0xffff)).unwrap_err();
        assert!(error.contains("int 16h"), "{error}");
    }

    #[test]
    fn an_interrupt_nobody_answers_is_an_error_that_names_it() {
        let mut test = Test::new();
        let mut state = test.load(&[0xb8, 0x05, 0x4f, 0xcd, 0x77, 0xc3]);
        let error = run(&mut test, &mut state, (0x100, 0xffff)).unwrap_err();
        assert!(error.contains("int 77h") && error.contains("ax=4f05"), "{error}");
    }

    #[test]
    fn ports_reach_the_bus() {
        // in al,0x60; out 0x20,al; ret
        let mut test = Test::new();
        let state = run_code(&mut test, &[0xe4, 0x60, 0xe6, 0x20, 0xc3]);
        assert_eq!(state.r[AX] & 0xff, 0x5a);
        assert_eq!(test.ports, vec![(0x60, 1, u32::MAX), (0x20, 1, 0x5a)]);
    }

    #[test]
    fn an_unknown_opcode_stops_the_run_with_its_place() {
        let mut test = Test::new();
        let mut state = test.load(&[0x90, 0xd8, 0xc3]);
        let error = run(&mut test, &mut state, (0x100, 0xffff)).unwrap_err();
        assert!(error.contains("d8") && error.contains("0100:0001"), "{error}");
    }

    #[test]
    fn a_jump_into_zeroed_memory_is_an_error_that_says_where_it_came_from() {
        // call far 0000:0000 (nothing there)
        let mut test = Test::new();
        let mut state = test.load(&[0x90, 0x9a, 0, 0, 0, 0, 0xc3]);
        let error = run(&mut test, &mut state, (0x100, 0xffff)).unwrap_err();
        assert!(error.contains("zeroed memory at 0000:0000"), "{error}");
        assert!(error.contains("0100:0001 to 0000:0000"), "{error}");
    }

    #[test]
    fn a_loop_that_never_ends_is_an_error() {
        let mut test = Test::new();
        let mut state = test.load(&[0xeb, 0xfe]);
        let error = run(&mut test, &mut state, (0x100, 0xffff)).unwrap_err();
        assert!(error.contains("without returning"), "{error}");
    }

    #[test]
    fn call_far_runs_a_handler_that_ends_with_retf() {
        // The handler: add ax,bx; retf
        let mut test = Test::new();
        let mut state = test.load(&[0x01, 0xd8, 0xcb]);
        state.r[AX] = 2;
        state.r[BX] = 3;
        call_far(&mut test, &mut state, (0x100, 0), (0x500, 0), false).unwrap();
        assert_eq!(state.r[AX] & 0xffff, 5);
        assert_eq!(state.r[SP] & 0xffff, 0x100);
    }
}
