//! Finds the code in an image by following it from what is certainly code.
//!
//! Starts at the entry point and the exports, and adds anything that looks like
//! a pointer to code: base relocations, values stored in data sections, and
//! immediates in the code already found. Follows branches and calls, and reads
//! the jump tables behind indirect jumps.

use crate::pe::Image;
use iced_x86::{Code, Decoder, DecoderOptions, FlowControl, Instruction, Mnemonic, OpKind, Register};
use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Default)]
pub struct Report {
    pub instructions: BTreeMap<u32, Instruction>,
    /// Real function entries: called, exported, or pointed at and not inside other code.
    pub functions: BTreeSet<u32>,
    /// Addresses inside functions that a pointer might reach.
    pub entries: BTreeSet<u32>,
    pub jump_tables: BTreeMap<u32, Vec<u32>>,
    pub unresolved_jumps: Vec<u32>,
    pub invalid: Vec<u32>,
    pub mnemonics: BTreeMap<Mnemonic, usize>,
    /// Functions found in code that nothing found leads to (DOS programs).
    pub unreached: usize,
}

/// How many instructions back a computed jump looks for where its target came from.
const LOOK_BACK: usize = 64;

/// Where a jump into an unrolled run of code can land (Watcom's scalers and fills
/// compute how far into the run to start from the count that is left over): the
/// value of `r` for each count from 0 to MASK, after the few instructions that turn
/// `and r, MASK` into the address, whether the jump is `jmp r` or goes through a
/// local that `r` was stored in (`mov [ebp - N], r`, then `jmp [ebp - N]`). The
/// compiler writes the arithmetic in several ways (`imul r, r, -13`, or `lea r,
/// [r + r*2]`, `neg r`, `lea r, [r + r*2 + BASE]`), so the instructions are run for
/// each count instead of being matched by shape. Anything it doesn't know between
/// the mask and the store (a call, a branch, a write to `r` it can't follow) gives
/// up, and the jump stays unresolved.
fn computed_targets(recent: &[Instruction], jump: &Instruction) -> Option<Vec<u32>> {
    let mut end = recent.len().checked_sub(1)?; // the jump is the last of `recent`
    let register = match jump.op0_kind() {
        OpKind::Register => jump.op0_register(),
        OpKind::Memory if jump.memory_index() == Register::None && jump.memory_base() != Register::None => {
            // The local the target was stored in: the last `mov [that], r` before.
            let store = recent[..end].iter().rposition(|i| {
                i.mnemonic() == Mnemonic::Mov
                    && i.op0_kind() == OpKind::Memory
                    && i.op1_kind() == OpKind::Register
                    && i.memory_base() == jump.memory_base()
                    && i.memory_index() == Register::None
                    && i.memory_displacement32() == jump.memory_displacement32()
            })?;
            end = store;
            recent[store].op1_register()
        }
        _ => return None,
    }
    .full_register32();
    // The count is bounded by the last `and r, MASK` before.
    let and = recent[..end].iter().rposition(|i| {
        i.mnemonic() == Mnemonic::And && i.op_count() == 2 && i.op0_kind() == OpKind::Register && i.op0_register().full_register32() == register && is_immediate(i.op1_kind())
    })?;
    let mask = recent[and].immediate(1) as u32;
    // A run is a few dozen steps long at most: anything else isn't this.
    if mask == 0 || mask > 0xff {
        return None;
    }
    (0..=mask).map(|count| recent[and + 1..end].iter().try_fold(count, |value, instruction| step(instruction, register, value))).collect()
}

/// The instruction at `address` and those before it in address order, oldest first,
/// as long as each ends where the next begins and there are no more than `LOOK_BACK`.
/// Empty when there is no instruction at `address`. Where two end at the same place
/// (a false start decoded the last byte of a `mov` as `clc` in Lands of Lore II's
/// `0x1200f1`, and Low resolution stopped there), the longer run is the real one.
fn lead_up(instructions: &BTreeMap<u32, Instruction>, address: u32) -> Vec<Instruction> {
    let Some(&jump) = instructions.get(&address) else { return Vec::new() };
    const LONGEST: usize = 15;
    let first = address.saturating_sub((LOOK_BACK * LONGEST) as u32);
    // For each place an instruction ends: how many lead up to it, and where the last starts.
    let mut runs: BTreeMap<u32, (usize, u32)> = BTreeMap::new();
    for (&at, instruction) in instructions.range(first..address) {
        let length = 1 + runs.get(&at).map_or(0, |run| run.0);
        let run = runs.entry(at + instruction.len() as u32).or_insert((0, at));
        if length > run.0 {
            *run = (length, at);
        }
    }
    let mut recent = vec![jump];
    let mut next = address;
    while let Some(&(_, at)) = runs.get(&next).filter(|_| recent.len() < LOOK_BACK) {
        recent.push(instructions[&at]);
        next = at;
    }
    recent.reverse();
    recent
}

fn is_immediate(kind: OpKind) -> bool {
    !matches!(kind, OpKind::Register | OpKind::Memory)
}

/// The value of `register` after one instruction, given its value before; the
/// instructions that leave it alone pass it through.
fn step(instruction: &Instruction, register: Register, value: u32) -> Option<u32> {
    if instruction.flow_control() != FlowControl::Next {
        return None;
    }
    // These change registers without naming them.
    if matches!(
        instruction.mnemonic(),
        Mnemonic::Xchg | Mnemonic::Xadd | Mnemonic::Cmpxchg | Mnemonic::Mul | Mnemonic::Div | Mnemonic::Idiv | Mnemonic::Cdq | Mnemonic::Cwd | Mnemonic::Cwde | Mnemonic::Loop | Mnemonic::Movsb | Mnemonic::Movsd | Mnemonic::Movsw | Mnemonic::Stosb | Mnemonic::Stosd | Mnemonic::Stosw | Mnemonic::Lodsb | Mnemonic::Lodsd | Mnemonic::Lodsw | Mnemonic::Scasb | Mnemonic::Scasd | Mnemonic::Cmpsb | Mnemonic::Cmpsd | Mnemonic::Popa | Mnemonic::Popad
    ) || (instruction.mnemonic() == Mnemonic::Imul && instruction.op_count() == 1)
    {
        return None;
    }
    let names = |r: Register| r != Register::None && r.full_register32() == register;
    if instruction.op_count() == 0 || instruction.op0_kind() != OpKind::Register || !names(instruction.op0_register()) {
        return Some(value);
    }
    let immediate = |n: u32| instruction.immediate(n) as u32;
    let with_immediate = instruction.op_count() == 2 && is_immediate(instruction.op1_kind());
    Some(match instruction.mnemonic() {
        Mnemonic::Cmp | Mnemonic::Test | Mnemonic::Push => value,
        Mnemonic::And if with_immediate => value & immediate(1),
        Mnemonic::Add if with_immediate => value.wrapping_add(immediate(1)),
        Mnemonic::Sub if with_immediate => value.wrapping_sub(immediate(1)),
        Mnemonic::Shl if with_immediate => value.wrapping_shl(immediate(1)),
        Mnemonic::Shr if with_immediate => value.wrapping_shr(immediate(1)),
        Mnemonic::Neg => 0u32.wrapping_sub(value),
        Mnemonic::Imul if instruction.op_count() == 3 && names(instruction.op1_register()) && is_immediate(instruction.op2_kind()) => value.wrapping_mul(immediate(2)),
        Mnemonic::Lea => {
            // Only `register` may be in the address, as the base and the index.
            let part = |r: Register| if r == Register::None { Some(0) } else if names(r) { Some(value) } else { None };
            let base = part(instruction.memory_base())?;
            let index = part(instruction.memory_index())?.wrapping_mul(instruction.memory_index_scale());
            base.wrapping_add(index).wrapping_add(instruction.memory_displacement32())
        }
        _ => return None,
    })
}

fn decode_at(image: &Image, address: u32) -> Option<Instruction> {
    let offset = address.checked_sub(image.base)? as usize;
    let bytes = image.memory.get(offset..(offset + 16).min(image.memory.len()))?;
    let mut decoder = Decoder::with_ip(32, bytes, address as u64, DecoderOptions::NONE);
    Some(decoder.decode())
}

/// True if code at this address decodes cleanly for a few instructions.
fn plausible_code(image: &Image, mut address: u32) -> bool {
    for _ in 0..4 {
        let Some(instruction) = decode_at(image, address) else { return false };
        if instruction.code() == Code::INVALID || !image.is_code(address) {
            return false;
        }
        match instruction.flow_control() {
            FlowControl::Return | FlowControl::UnconditionalBranch | FlowControl::IndirectBranch => return true,
            _ => address += instruction.len() as u32,
        }
    }
    true
}

fn pointers_in_data(image: &Image) -> Vec<u32> {
    let mut found = Vec::new();
    for section in image.sections.iter().filter(|s| !s.executable) {
        // At every byte, not every fourth: hand-written assembly packs its
        // records, so a code pointer can sit at any offset.
        for address in section.start..section.end.saturating_sub(3) {
            if let Some(value) = image.u32_at(address) {
                if image.is_code(value) {
                    found.push(value);
                }
            }
        }
    }
    found
}

/// Reads a table behind `jmp [index*4+table]`, which the compiler lays out as
/// consecutive pointers. It ends at the first value that isn't code.
///
/// An index that never is 0 lets the compiler put the table's base before its
/// first pointer, inside the code in front of it, as MSVC's `memcpy` does with
/// `jmp [eax*4+table]` for eax from 1 to 3. So a few leading values that aren't
/// code are skipped.
fn read_jump_table(image: &Image, table: u32) -> Vec<u32> {
    let mut targets = Vec::new();
    let mut at = table;
    for _ in 0..3 {
        if image.u32_at(at).is_some_and(|value| !image.is_code(value)) {
            at += 4;
        }
    }
    while let Some(value) = image.u32_at(at) {
        if !image.is_code(value) || targets.len() >= 1024 {
            break;
        }
        targets.push(value);
        at += 4;
    }
    targets
}

struct Walk<'a> {
    image: &'a Image,
    slots: BTreeSet<u32>,
    report: Report,
    work: Vec<u32>,
    candidates: Vec<u32>,
    called: BTreeSet<u32>,
    pointed: BTreeSet<u32>,
}

pub fn discover(image: &Image) -> Report {
    let exports = image.exports.iter().map(|e| e.address).filter(|&a| image.is_code(a));
    let mut work: Vec<u32> = exports.collect();
    if image.entry != 0 {
        work.push(image.entry);
    }
    let mut candidates: Vec<u32> = image.relocated.iter().filter_map(|&at| image.u32_at(at)).filter(|&v| image.is_code(v)).collect();
    candidates.extend(pointers_in_data(image));
    // Watcom's int386 runs a computed interrupt by jumping into a table of
    // `int N; ret` stubs, so each stub is a function nothing calls directly.
    if image.is_dos() {
        work.extend(interrupt_stubs(image));
    }
    let called = work.iter().copied().collect();
    let slots = image.imports.iter().map(|i| i.slot).collect();
    let mut walk = Walk { image, slots, report: Report::default(), work, candidates, called, pointed: BTreeSet::new() };

    let mut seen: HashSet<u32> = HashSet::new();
    loop {
        loop {
            while let Some(address) = walk.work.pop() {
                walk.follow(address);
            }
            let Some(candidate) = walk.candidates.pop() else { break };
            if !seen.insert(candidate) {
                continue;
            }
            if walk.report.instructions.contains_key(&candidate) {
                walk.pointed.insert(candidate);
            } else if plausible_code(image, candidate) {
                walk.pointed.insert(candidate);
                walk.work.push(candidate);
            }
        }
        if walk.resolve_computed_jumps() {
            continue;
        }
        // Hand-written assembly also keeps tables of code pointers between its
        // routines, inside the code section. Whatever no instruction covers
        // may be such a table, and what it points at may hold more.
        let found: Vec<u32> = pointers_between_code(image, &walk.report).into_iter().filter(|value| !seen.contains(value)).collect();
        if !found.is_empty() {
            walk.candidates.extend(found);
            continue;
        }
        // Last, and once only, a DOS program's code that nothing found leads
        // to: Watcom links whole libraries, so most of what's left is
        // functions nothing calls directly. Translated too, a call through a
        // pointer discovery missed still finds code. After that, what's left
        // is data.
        let gaps = if image.is_dos() && walk.report.unreached == 0 { unreached_functions(image, &walk.report) } else { Vec::new() };
        if gaps.is_empty() {
            break;
        }
        walk.report.unreached += gaps.len();
        walk.called.extend(&gaps);
        walk.work.extend(gaps);
    }
    walk.finish()
}

/// The `int N; ret` stubs in runs of at least 16 in a row: three bytes apart,
/// or four with a `nop` after each, as Watcom's int386 and the DOS/4GW
/// interface code lay them out.
fn interrupt_stubs(image: &Image) -> Vec<u32> {
    let mut found = Vec::new();
    for section in image.sections.iter().filter(|s| s.executable) {
        let bytes = &image.memory[(section.start - image.base) as usize..(section.end - image.base) as usize];
        let stub = |at: usize, stride: usize| at + stride <= bytes.len() && bytes[at] == 0xcd && bytes[at + 2] == 0xc3 && (stride == 3 || bytes[at + 3] == 0x90);
        let mut at = 0;
        while at < bytes.len() {
            let mut taken = false;
            for stride in [4, 3] {
                let mut end = at;
                while stub(end, stride) {
                    end += stride;
                }
                if (end - at) / stride >= 16 {
                    found.extend((at..end).step_by(stride).map(|offset| section.start + offset as u32));
                    at = end;
                    taken = true;
                    break;
                }
            }
            if !taken {
                at += 1;
            }
        }
    }
    found
}

/// Watcom's padding between functions: `lea` and `mov` that change nothing,
/// `nop`, `int3` and zeros. Returns its length at the start of `bytes`.
fn padding_len(bytes: &[u8]) -> usize {
    const SIX: [[u8; 6]; 4] = [[0x8d, 0x80, 0, 0, 0, 0], [0x8d, 0x92, 0, 0, 0, 0], [0x8d, 0x89, 0, 0, 0, 0], [0x8d, 0x9b, 0, 0, 0, 0]];
    const FOUR: [[u8; 4]; 2] = [[0x8d, 0x54, 0x22, 0], [0x8d, 0x44, 0x20, 0]];
    const THREE: [[u8; 3]; 6] = [[0x8d, 0x40, 0], [0x8d, 0x52, 0], [0x8d, 0x49, 0], [0x8d, 0x5b, 0], [0x8d, 0x76, 0], [0x8d, 0x7f, 0]];
    const TWO: [[u8; 2]; 7] = [[0x8b, 0xc0], [0x8b, 0xd2], [0x8b, 0xdb], [0x8b, 0xc9], [0x8b, 0xff], [0x8b, 0xf6], [0x89, 0xc0]];
    if SIX.iter().any(|p| bytes.starts_with(p)) {
        6
    } else if FOUR.iter().any(|p| bytes.starts_with(p)) {
        4
    } else if THREE.iter().any(|p| bytes.starts_with(p)) {
        3
    } else if TWO.iter().any(|p| bytes.starts_with(p)) {
        2
    } else if matches!(bytes.first(), Some(0x90 | 0xcc | 0x00)) {
        1
    } else {
        0
    }
}

/// True if `start..end` decodes cleanly as compiled code, without
/// instructions a compiler doesn't emit, and ends in a return or a jump
/// followed by nothing but padding.
fn looks_like_function(image: &Image, start: u32, end: u32) -> bool {
    use Mnemonic as M;
    let bytes = &image.memory[(start - image.base) as usize..(end - image.base) as usize];
    let mut decoder = Decoder::with_ip(32, bytes, start as u64, DecoderOptions::NONE);
    while decoder.can_decode() {
        let i = decoder.decode();
        if i.code() == Code::INVALID
            || matches!(i.mnemonic(), M::Arpl | M::Bound | M::Into | M::Aaa | M::Aas | M::Daa | M::Das | M::Salc | M::Hlt | M::Insb | M::Insd | M::Outsb | M::Outsd | M::Les | M::Lds)
        {
            return false;
        }
        if matches!(i.flow_control(), FlowControl::Return | FlowControl::UnconditionalBranch | FlowControl::IndirectBranch) {
            // Data would end it off an instruction boundary, or before a
            // return or jump.
            let mut at = (i.next_ip() as u32 - start) as usize;
            while at < bytes.len() {
                let n = padding_len(&bytes[at..]);
                if n == 0 {
                    break;
                }
                at += n;
            }
            if at >= bytes.len() {
                return true;
            }
        }
    }
    false
}

/// The starts of stretches of code that no instruction found covers and that
/// look like whole functions, once the padding before them is skipped. A
/// stretch that starts with a code pointer is a table, not code.
fn unreached_functions(image: &Image, report: &Report) -> Vec<u32> {
    let mut found = Vec::new();
    for section in image.sections.iter().filter(|s| s.executable) {
        let mut covered = vec![false; (section.end - section.start) as usize];
        for (&address, instruction) in report.instructions.range(section.start..section.end) {
            let start = (address - section.start) as usize;
            let end = (start + instruction.len()).min(covered.len());
            covered[start..end].fill(true);
        }
        let base = (section.start - image.base) as usize;
        let mut at = 0;
        while at < covered.len() {
            if covered[at] {
                at += 1;
                continue;
            }
            let mut end = at;
            while end < covered.len() && !covered[end] {
                end += 1;
            }
            let mut start = at;
            while start < end {
                let n = padding_len(&image.memory[base + start..base + end]);
                if n == 0 || start + n > end {
                    break;
                }
                start += n;
            }
            let address = section.start + start as u32;
            if end - start >= 8 && !image.u32_at(address).is_some_and(|v| image.is_code(v)) && looks_like_function(image, address, section.start + end as u32) {
                found.push(address);
            }
            at = end;
        }
    }
    found
}

/// Values that point into code, read from the bytes of the code sections that
/// no instruction found so far covers.
fn pointers_between_code(image: &Image, report: &Report) -> Vec<u32> {
    let mut found = Vec::new();
    for section in image.sections.iter().filter(|s| s.executable) {
        let mut covered = vec![false; (section.end - section.start) as usize];
        for (&address, instruction) in report.instructions.range(section.start..section.end) {
            let start = (address - section.start) as usize;
            let end = (start + instruction.len()).min(covered.len());
            covered[start..end].fill(true);
        }
        for address in section.start..section.end.saturating_sub(3) {
            let at = (address - section.start) as usize;
            if covered[at..at + 4].iter().any(|&byte| byte) {
                continue;
            }
            if let Some(value) = image.u32_at(address) {
                if image.is_code(value) {
                    found.push(value);
                }
            }
        }
    }
    found
}

impl Walk<'_> {
    /// Case labels and addresses inside functions also look like pointers, so a
    /// pointed-at address only counts as an entry if nothing jumps or falls into it.
    fn finish(mut self) -> Report {
        let mut inside: HashSet<u32> = HashSet::new();
        for (&address, instruction) in &self.report.instructions {
            let next = address + instruction.len() as u32;
            match instruction.flow_control() {
                FlowControl::UnconditionalBranch => {
                    inside.insert(instruction.near_branch_target() as u32);
                }
                FlowControl::ConditionalBranch => {
                    inside.insert(instruction.near_branch_target() as u32);
                    inside.insert(next);
                }
                FlowControl::Next | FlowControl::Call | FlowControl::IndirectCall | FlowControl::Interrupt => {
                    inside.insert(next);
                }
                _ => {}
            }
        }
        let cases: HashSet<u32> = self.report.jump_tables.values().flatten().copied().collect();
        inside.extend(&cases);
        let pointed = self.pointed.iter().copied().filter(|address| !inside.contains(address));
        let functions: BTreeSet<u32> = self.called.iter().copied().chain(pointed).collect();
        // Anything else pointed at may still be reached through a pointer, so it
        // gets an entry for indirect calls, without splitting the code around it.
        // A jump table in a data section can run on into tables of function
        // pointers behind it, as hand-written assembly keeps them, so only the
        // cases of tables inside the code are certain to be mere labels.
        let labels: HashSet<u32> = self
            .report
            .jump_tables
            .iter()
            .filter(|(jump, _)| self.report.instructions.get(jump).is_some_and(|i| self.image.is_code(i.memory_displacement32())))
            .flat_map(|(_, targets)| targets.iter().copied())
            .collect();
        self.report.entries = self.pointed.iter().copied().filter(|a| !functions.contains(a) && !labels.contains(a)).collect();
        self.report.functions = functions;
        self.report
    }

    fn is_import(&self, instruction: &Instruction) -> bool {
        instruction.memory_base() == Register::None
            && instruction.memory_index() == Register::None
            && self.slots.contains(&instruction.memory_displacement32())
    }

    fn follow(&mut self, start: u32) {
        let image = self.image;
        let mut address = start;
        loop {
            if self.report.instructions.contains_key(&address) || !image.is_code(address) {
                return;
            }
            let Some(instruction) = decode_at(image, address) else { return };
            if instruction.code() == Code::INVALID {
                self.report.invalid.push(address);
                return;
            }
            self.report.instructions.insert(address, instruction);
            *self.report.mnemonics.entry(instruction.mnemonic()).or_default() += 1;
            for operand in 0..instruction.op_count() {
                if instruction.op_kind(operand) == OpKind::Immediate32 && image.is_code(instruction.immediate32()) {
                    self.candidates.push(instruction.immediate32());
                }
            }
            let next = address + instruction.len() as u32;
            match instruction.flow_control() {
                FlowControl::Next | FlowControl::Interrupt | FlowControl::IndirectCall | FlowControl::Exception | FlowControl::XbeginXabortXend => address = next,
                FlowControl::ConditionalBranch => {
                    self.work.push(instruction.near_branch_target() as u32);
                    address = next;
                }
                FlowControl::UnconditionalBranch => address = instruction.near_branch_target() as u32,
                FlowControl::Call => {
                    let target = instruction.near_branch_target() as u32;
                    if image.is_code(target) {
                        self.called.insert(target);
                        self.work.push(target);
                    }
                    address = next;
                }
                FlowControl::IndirectBranch => {
                    if !self.is_import(&instruction) {
                        self.jump_table(address, &instruction);
                    }
                    return;
                }
                _ => return,
            }
        }
    }

    /// Computed jumps into an unrolled run (see `computed_targets`), once the
    /// instructions before them are known: the setup can be in an earlier block,
    /// which a branch led past before it was followed. True when a jump was
    /// resolved, whose targets are then followed.
    fn resolve_computed_jumps(&mut self) -> bool {
        let mut found = false;
        for address in std::mem::take(&mut self.report.unresolved_jumps) {
            let targets = self.computed_at(address);
            if targets.is_empty() {
                self.report.unresolved_jumps.push(address);
            } else {
                self.work.extend(&targets);
                self.report.jump_tables.insert(address, targets);
                found = true;
            }
        }
        found
    }

    /// Where the computed jump at `address` can land, from the instructions that
    /// lead up to it in address order, as long as each follows on from the one before.
    fn computed_at(&self, address: u32) -> Vec<u32> {
        let recent = lead_up(&self.report.instructions, address);
        let Some(jump) = recent.last() else { return Vec::new() };
        computed_targets(&recent, jump).map(|targets| targets.into_iter().filter(|&target| self.image.is_code(target)).collect()).unwrap_or_default()
    }

    fn jump_table(&mut self, address: u32, instruction: &Instruction) {
        let targets = if instruction.op0_kind() == OpKind::Memory && instruction.memory_index_scale() == 4 {
            read_jump_table(self.image, instruction.memory_displacement32())
        } else {
            Vec::new()
        };
        if targets.is_empty() {
            self.report.unresolved_jumps.push(address);
        } else {
            self.work.extend(&targets);
            self.report.jump_tables.insert(address, targets);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_all(bytes: &[u8]) -> Vec<Instruction> {
        let mut decoder = Decoder::with_ip(32, bytes, 0x120833, DecoderOptions::NONE);
        let mut instructions = Vec::new();
        while decoder.can_decode() {
            instructions.push(decoder.decode());
        }
        instructions
    }

    /// The start of a scaler in Lands of Lore II: the run's place comes from the low
    /// five bits of the count, 13 bytes a step back from the end of the run, kept in
    /// a local and jumped through.
    const SCALER: [u8; 41] = [
        0x89, 0xd9, // mov ecx, ebx
        0x89, 0x45, 0xc8, // mov [ebp-0x38], eax
        0x83, 0xe1, 0x1f, // and ecx, 0x1f
        0x8b, 0x45, 0x34, // mov eax, [ebp+0x34]
        0xc1, 0xeb, 0x05, // shr ebx, 5
        0x6b, 0xc9, 0xf3, // imul ecx, ecx, -13
        0x89, 0x5d, 0xc4, // mov [ebp-0x3c], ebx
        0x8d, 0x89, 0xff, 0x09, 0x12, 0x00, // lea ecx, [ecx+0x1209ff]
        0x89, 0x4d, 0xb8, // mov [ebp-0x48], ecx
        0x8b, 0x5d, 0xc4, // mov ebx, [ebp-0x3c]
        0x56, // push esi
        0x89, 0x5d, 0xbc, // mov [ebp-0x44], ebx
        0x57, // push edi
        0x31, 0xc9, // xor ecx, ecx
        0x31, 0xdb, // xor ebx, ebx
    ];

    #[test]
    fn a_jump_through_a_local_into_an_unrolled_run_has_a_place_for_each_count() {
        let mut bytes = SCALER.to_vec();
        bytes.extend([0xff, 0x65, 0xb8]); // jmp [ebp-0x48]
        let instructions = decode_all(&bytes);
        let jump = *instructions.last().unwrap();
        let targets = computed_targets(&instructions, &jump).expect("the shape is there");
        assert_eq!(targets.len(), 32);
        assert_eq!(targets[0], 0x1209ff);
        assert_eq!(targets[1], 0x1209ff - 13);
        assert_eq!(targets[31], 0x1209ff - 13 * 31);
    }

    /// The other scaler's start (9 bytes a step), where the compiler multiplied with
    /// `lea` twice and a `neg` between: -9 times the count, from the end of the run.
    #[test]
    fn a_multiplication_written_as_lea_and_neg_gives_the_same_kind_of_places() {
        let bytes = [
            0x89, 0xd9, // mov ecx, ebx
            0x83, 0xe1, 0x1f, // and ecx, 0x1f
            0x8d, 0x0c, 0x49, // lea ecx, [ecx+ecx*2]
            0xc1, 0xeb, 0x05, // shr ebx, 5
            0xf7, 0xd9, // neg ecx
            0x89, 0x5d, 0xc4, // mov [ebp-0x3c], ebx
            0x8d, 0x8c, 0x49, 0x02, 0x08, 0x12, 0x00, // lea ecx, [ecx+ecx*2+0x120802]
            0x89, 0x4d, 0xb8, // mov [ebp-0x48], ecx
            0x56, // push esi
            0x57, // push edi
            0x31, 0xc9, // xor ecx, ecx
            0x8b, 0x5d, 0xc4, // mov ebx, [ebp-0x3c]
            0xff, 0x65, 0xb8, // jmp [ebp-0x48]
        ];
        let instructions = decode_all(&bytes);
        let targets = computed_targets(&instructions, instructions.last().unwrap()).expect("the arithmetic is followed");
        assert_eq!(targets.len(), 32);
        assert_eq!(targets[0], 0x120802);
        assert_eq!(targets[1], 0x120802 - 9);
        // The place the game stopped at: two steps before the end of the run.
        assert_eq!(targets[2], 0x1207f0);
        assert_eq!(targets[31], 0x120802 - 9 * 31);
    }

    #[test]
    fn a_jump_through_the_register_itself_is_read_too() {
        // and eax, 7; imul eax, eax, 9; lea eax, [eax+0x5000]; jmp eax
        let bytes = [0x83, 0xe0, 0x07, 0x6b, 0xc0, 0x09, 0x8d, 0x80, 0x00, 0x50, 0x00, 0x00, 0xff, 0xe0];
        let instructions = decode_all(&bytes);
        let jump = *instructions.last().unwrap();
        let targets = computed_targets(&instructions, &jump).expect("the shape is there");
        assert_eq!(targets, vec![0x5000, 0x5009, 0x5012, 0x501b, 0x5024, 0x502d, 0x5036, 0x503f]);
    }

    /// The instructions by address, as discovery has them.
    fn by_address(bytes: &[u8]) -> BTreeMap<u32, Instruction> {
        decode_all(bytes).into_iter().map(|instruction| (instruction.ip() as u32, instruction)).collect()
    }

    #[test]
    fn the_lead_up_to_a_jump_runs_back_while_instructions_follow_on() {
        let mut bytes = SCALER.to_vec();
        bytes.extend([0xff, 0x65, 0xb8]); // jmp [ebp-0x48]
        let map = by_address(&bytes);
        let jump_at = *map.keys().last().unwrap();
        // Every instruction there is, the jump last.
        let all = lead_up(&map, jump_at);
        assert_eq!(all.len(), map.len());
        assert_eq!(all.last().unwrap().ip() as u32, jump_at);
        assert_eq!(all[0].ip() as u32, 0x120833);
        // The same targets as the straight-line run gives.
        let targets = computed_targets(&all, all.last().unwrap()).expect("the setup is all there");
        assert_eq!(targets.len(), 32);
        // A gap (an instruction discovery hasn't reached) ends the run: only what is
        // after the gap is there, and then the setup isn't, so nothing is guessed.
        let mut with_gap = map.clone();
        let gap_at = *with_gap.keys().nth(6).unwrap();
        with_gap.remove(&gap_at);
        let cut = lead_up(&with_gap, jump_at);
        assert_eq!(cut.len(), map.len() - 7);
        assert_eq!(computed_targets(&cut, cut.last().unwrap()), None);
        // No instruction at the address: nothing.
        assert!(lead_up(&map, jump_at + 1).is_empty());
    }

    /// The low-resolution sprite copy in Lands of Lore II: a false start inside the
    /// `mov [ebp-8], ecx` (its last byte, 0xf8, is `clc`) ends where that ends too.
    #[test]
    fn a_false_start_inside_the_setup_does_not_cut_the_lead_up() {
        let bytes = [
            0x89, 0xc1, // mov ecx, eax
            0x83, 0xe1, 0x1f, // and ecx, 0x1f
            0x8d, 0x0c, 0x89, // lea ecx, [ecx+ecx*4]
            0xf7, 0xd9, // neg ecx
            0xc1, 0xe8, 0x05, // shr eax, 5
            0x8d, 0x0c, 0x4d, 0x39, 0x02, 0x12, 0x00, // lea ecx, [ecx*2+0x120239]
            0x89, 0x4d, 0xf8, // mov [ebp-8], ecx
            0x89, 0xc1, // mov ecx, eax
            0xff, 0x65, 0xf8, // jmp [ebp-8]
        ];
        let mut map = by_address(&bytes);
        let jump_at = *map.keys().last().unwrap();
        let inside = jump_at - 3; // the `mov`'s last byte
        map.insert(inside, Decoder::with_ip(32, &[0xf8], inside as u64, DecoderOptions::NONE).decode());
        let recent = lead_up(&map, jump_at);
        let targets = computed_targets(&recent, recent.last().unwrap()).expect("the setup is found past the false start");
        assert_eq!(targets.len(), 32);
        // Where the game stopped: two steps of ten bytes before the end of the run.
        assert_eq!(targets[2], 0x120225);
    }

    #[test]
    fn other_computed_jumps_are_left_alone() {
        // No mask: how far the run goes is unknown.
        let no_mask = [0x6b, 0xc0, 0x09, 0x8d, 0x80, 0x00, 0x50, 0x00, 0x00, 0xff, 0xe0];
        let instructions = decode_all(&no_mask);
        assert_eq!(computed_targets(&instructions, instructions.last().unwrap()), None);
        // A mask of the wrong register is another value.
        let other_register = [0x83, 0xe1, 0x07, 0x6b, 0xc0, 0x09, 0x8d, 0x80, 0x00, 0x50, 0x00, 0x00, 0xff, 0xe0];
        let instructions = decode_all(&other_register);
        assert_eq!(computed_targets(&instructions, instructions.last().unwrap()), None);
        // The local was stored to by something else than the register of the `lea`.
        let mut bytes = SCALER.to_vec();
        bytes.extend([0xff, 0x65, 0xb0]); // jmp [ebp-0x50]: nothing stored there
        let instructions = decode_all(&bytes);
        assert_eq!(computed_targets(&instructions, instructions.last().unwrap()), None);
        // A jump alone has nothing before it.
        let alone = decode_all(&[0xff, 0xe0]);
        assert_eq!(computed_targets(&alone, &alone[0]), None);
        // Something between the mask and the jump that the arithmetic can't follow
        // (here `mov eax, [ebx]` changes the register): no guess.
        let unknown = [0x83, 0xe0, 0x07, 0x8b, 0x03, 0x8d, 0x80, 0x00, 0x50, 0x00, 0x00, 0xff, 0xe0];
        let instructions = decode_all(&unknown);
        assert_eq!(computed_targets(&instructions, instructions.last().unwrap()), None);
        // A branch in between: the path isn't one run.
        let branch = [0x83, 0xe0, 0x07, 0x74, 0x00, 0x8d, 0x80, 0x00, 0x50, 0x00, 0x00, 0xff, 0xe0];
        let instructions = decode_all(&branch);
        assert_eq!(computed_targets(&instructions, instructions.last().unwrap()), None);
    }
}
