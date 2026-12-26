//! Patch 1.30 for the CD version of Lands of Lore II, taken from the file players download
//! (`ll2_130e.zip`, `ll2_130f.zip`, `ll2_130g.zip`, or the `LL2-130E.EXE` and so on in it, also
//! packed as `.7z`), so an
//! installed 1.06 gets the program the port runs without the 16-bit patcher.
//!
//! The `.EXE` is a self-extractor of Pocket Soft's .RTPatch 3.00. Its member `PATCH.RTP` has
//! a record for each file: a whole new file, or a program of copy and change steps against the
//! file of 1.06 (docs/formats.md, "Patch 1.30"). The port takes the DOS program, and the text
//! files and room programs 1.30 adds. It writes nothing unless the program that comes out is
//! one it runs.
//! Nothing of the game is in this file.
//!
//! The stream codec and the step program are as worked out by rtptool
//! (https://github.com/bwrsandman/rtptool), whose `codec.rs` and `apply.rs`
//! this follows, under its licence:
//!
//! MIT License
//!
//! Copyright (c) 2026 Sandy Carter
//!
//! Permission is hereby granted, free of charge, to any person obtaining a
//! copy of this software and associated documentation files (the
//! "Software"), to deal in the Software without restriction, including
//! without limitation the rights to use, copy, modify, merge, publish,
//! distribute, sublicense, and/or sell copies of the Software, and to permit
//! persons to whom the Software is furnished to do so, subject to the
//! following conditions:
//!
//! The above copyright notice and this permission notice shall be included
//! in all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
//! OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
//! MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN
//! NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
//! DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
//! OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE
//! USE OR OTHER DEALINGS IN THE SOFTWARE.

use super::sevenzip;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The program the port runs, which the patch changes.
const PROGRAM: &str = "LOLG.DAT";
/// The files 1.30 adds for it: the texts of its new options, the credits, and
const ADDED: [&str; 2] = ["OPTTEXT.TRR", "CREDITS.TRR"];
/// in this folder four room programs, which the game takes before those in its archives.
const ROOMS: &str = "WOMS";
const ADDED_ROOMS: [&str; 4] = ["DANIEL_.WOM", "SETTLE3_.WOM", "SETTLE4_.WOM", "WPN_.WOM"];

/// The DOS program of version 1.06, which tells a game that wants the patch, and what the patch
/// makes of it. Both are the same on the English, French and German CDs, and with each patch:
/// only the texts it adds differ, so the languages are told apart by those (`speaks`).
const OLD_PROGRAM: &str = "102b962d0591392fcbc92b475428a75807e1730163f6a446c674f3ccc89c79f4";
pub const CD_PROGRAM: &str = "9aa18fe51164a159f33cd6361737ba2eeeb0d797042d718793047cc6d2077647";
/// The archive with the game's texts in its language, not packed.
const GAME_TEXTS: &str = "LOCALLNG.MIX";

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `name` in the folder, matched without regard to case, if it's there.
fn find(folder: &Path, name: &str) -> Option<PathBuf> {
    let exact = folder.join(name);
    if exact.exists() {
        return Some(exact);
    }
    std::fs::read_dir(folder).ok()?.flatten().map(|entry| entry.path())
        .find(|path| path.file_name().is_some_and(|file| file.to_string_lossy().eq_ignore_ascii_case(name)))
}

/// Whether the folder holds the game at 1.06, without the patch.
pub fn wanted(folder: &str) -> bool {
    find(Path::new(folder), PROGRAM).and_then(|program| std::fs::read(program).ok()).is_some_and(|bytes| sha256(&bytes) == OLD_PROGRAM)
}

/// Whether the folder holds the CD version with the patch.
pub fn is_cd_version(folder: &Path) -> bool {
    find(folder, PROGRAM).and_then(|program| std::fs::read(program).ok()).is_some_and(|bytes| sha256(&bytes) == CD_PROGRAM)
}

/// Larger than any form the patch comes in: a picked disc image isn't read as one.
const LARGEST_PATCH: u64 = 16 << 20;

/// `PATCH.RTP` from what the player picked, if it's a patch for this game: the zip or `.7z`,
/// the self-extractor in it, or `PATCH.RTP` itself. `None` is some other file, and an error a
/// `.7z` without the patch or one the port can't read.
pub fn patch_data(picked: &Path) -> Result<Option<Vec<u8>>, String> {
    if !std::fs::metadata(picked).is_ok_and(|file| file.is_file() && file.len() <= LARGEST_PATCH) {
        return Ok(None);
    }
    let Ok(bytes) = std::fs::read(picked) else { return Ok(None) };
    if !sevenzip::is_7z(&bytes) {
        return Ok(patch_in(bytes));
    }
    let folders = sevenzip::folders(&bytes, 4 * LARGEST_PATCH as usize)?;
    folders.into_iter().find_map(patch_in).map(Some).ok_or_else(|| "there's no patch 1.30 for this game in the .7z".to_string())
}

/// The patch in a file's bytes, or in those of several files one after another.
fn patch_in(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let is_patch = |data: &Vec<u8>| record(data, PROGRAM).is_some();
    extracted(&bytes)
        .or_else(|| zip_members(&bytes).into_iter().find_map(|member| extracted(&member)))
        .filter(is_patch)
        .or_else(|| Some(bytes).filter(is_patch))
}

/// The self-extractor's `PATCH.RTP`. A member is its name (a length byte before it, a 0 after
/// it), a byte, its date and time, its size, its packed size and the stream.
fn extracted(program: &[u8]) -> Option<Vec<u8>> {
    const NAME: &[u8] = b"\x09PATCH.RTP\0";
    let head = program.windows(NAME.len()).position(|bytes| bytes == NAME)? + NAME.len();
    let size = le32(program.get(head..head + 13)?, 5);
    decompress(program, head + 13, size.min(LARGEST_PATCH as usize)).ok().filter(|data| data.len() == size)
}

/// What the patch has for one file.
struct Record<'a> {
    /// For a changed file, its size at 1.06.
    old_size: Option<usize>,
    size: usize,
    /// The new file, or the steps that make it.
    data: &'a [u8],
}

/// Where a record's block has the file's size, the length of its second name, and that name,
/// counted from the first name.
const SIZE_AT: usize = 16;
const NAME_LENGTH_AT: usize = 42;
const NAME_AT: usize = 43;

/// The size in the block at `at`, and where the block ends, if it's one for `name`.
fn block(patch: &[u8], at: usize, name: &str) -> Option<(usize, usize)> {
    let named = |at: usize| patch.get(at..at + name.len() + 1).is_some_and(|bytes| &bytes[..name.len()] == name.as_bytes() && bytes[name.len()] == 0);
    let end = at + NAME_AT + name.len() + 1;
    (named(at) && patch.get(at + NAME_LENGTH_AT).is_some_and(|&length| length as usize == name.len() + 1) && named(at + NAME_AT)).then(|| (le32(patch, at + SIZE_AT), end))
}

/// The record of a file: the length of its data twice, then a block for the file, or for a
/// changed one a block each for the old and the new file, then the data.
fn record<'a>(patch: &'a [u8], name: &str) -> Option<Record<'a>> {
    (8..patch.len().saturating_sub(name.len())).filter(|&at| patch[at] == name.as_bytes()[0]).find_map(|at| {
        let (first_size, first_end) = block(patch, at, name)?;
        let length = le32(patch, at - 8);
        if length != le32(patch, at - 4) {
            return None;
        }
        let (old_size, size, start) = match block(patch, first_end, name) {
            Some((size, end)) => (Some(first_size), size, end),
            None => (None, first_size, first_end),
        };
        Some(Record { old_size, size, data: patch.get(start..start.checked_add(length)?)? })
    })
}

/// The texts in a file: what lies between zeros and has no control codes, without the short ones,
/// which any language may have.
fn texts(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes.split(|&byte| byte == 0).map(<[u8]>::trim_ascii).filter(|text| text.len() >= 4 && text.iter().all(|&byte| byte >= 0x20))
}

/// Whether the game's texts are in the language of those the patch adds: most of the patch's are
/// in the game at 1.06 already. Of about 187 the game in the patch's language has 95%, in
/// another at most 6% (English, French and German, 2026-12-25).
fn speaks(game: &[u8], patch: &[u8]) -> bool {
    let wanted: HashSet<&[u8]> = texts(patch).collect();
    let found: HashSet<&[u8]> = texts(game).filter(|text| wanted.contains(text)).collect();
    found.len() * 2 >= wanted.len()
}

/// Puts the patch into the game folder and returns how many files it wrote. `runs` says
/// whether the port runs a program with these contents. Everything is made and checked before
/// anything is written, and the program of 1.06 stays beside the new one.
pub fn apply_to(folder: &str, patch: &[u8], runs: &dyn Fn(&[u8]) -> bool) -> Result<usize, String> {
    let root = Path::new(folder);
    let program = find(root, PROGRAM).ok_or_else(|| format!("{PROGRAM} isn't in the game folder"))?;
    let old = std::fs::read(&program).map_err(|error| format!("{}: {error}", program.display()))?;
    if runs(&old) {
        return Err("the game has patch 1.30 already".to_string());
    }
    // Another language's patch would make the same program and add texts in its language.
    // A game without its archive of texts can't be told; it wouldn't start either.
    let game_texts = find(root, GAME_TEXTS).and_then(|archive| std::fs::read(archive).ok());
    if let (Some(game), Some(added)) = (game_texts, record(patch, ADDED[0])) {
        if !speaks(&game, added.data) {
            return Err("this patch is for the game in another language. ll2_130e.zip is the English one, ll2_130f.zip the French, ll2_130g.zip the German".to_string());
        }
    }
    let change = record(patch, PROGRAM).ok_or("the patch has nothing for this game")?;
    if change.old_size != Some(old.len()) {
        return Err(format!("{PROGRAM} isn't the one of version 1.06 this patch is for"));
    }
    // Steps for another file with the same length may stop with an error or make a wrong file.
    let made = apply(&old, change.data, change.size).ok().filter(|bytes| runs(bytes))
        .ok_or("this patch doesn't fit the game")?;

    let rooms = find(root, ROOMS).unwrap_or_else(|| root.join(ROOMS));
    let mut files = Vec::new();
    for (folder, name) in ADDED.map(|name| (root, name)).into_iter().chain(ADDED_ROOMS.map(|name| (rooms.as_path(), name))) {
        let added = record(patch, name).filter(|added| added.old_size.is_none() && added.size == added.data.len());
        let added = added.ok_or_else(|| format!("the patch lacks {name}"))?;
        files.push((find(folder, name).unwrap_or_else(|| folder.join(name)), added.data.to_vec()));
    }
    // The program last: until it's there, the game still counts as 1.06 and can be patched again.
    let kept = program.with_file_name(format!("{PROGRAM}.106"));
    if !kept.exists() {
        std::fs::copy(&program, &kept).map_err(|error| format!("{}: {error}", kept.display()))?;
    }
    std::fs::create_dir_all(&rooms).map_err(|error| format!("{}: {error}", rooms.display()))?;
    files.push((program, made));
    for (target, bytes) in &files {
        write_whole(target, bytes)?;
    }
    Ok(files.len())
}

/// Writes a file under another name and then gives it its own, so a full disk leaves the old one.
fn write_whole(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".new");
    let partial = target.with_file_name(name);
    let written = std::fs::write(&partial, bytes).and_then(|_| std::fs::rename(&partial, target));
    written.map_err(|error| {
        let _ = std::fs::remove_file(&partial);
        format!("{}: {error}", target.display())
    })
}

// Zip: its local headers are found by their signature.

fn le16(bytes: &[u8], at: usize) -> usize {
    bytes[at] as usize | (bytes[at + 1] as usize) << 8
}

fn le32(bytes: &[u8], at: usize) -> usize {
    le16(bytes, at) | le16(bytes, at + 2) << 16
}

/// The programs in a zip, unpacked.
fn zip_members(zip: &[u8]) -> Vec<Vec<u8>> {
    let mut members = Vec::new();
    let mut at = 0;
    while at + 30 <= zip.len() {
        if zip[at..at + 4] != [0x50, 0x4b, 0x03, 0x04] {
            at += 1;
            continue;
        }
        let (flags, method) = (le16(zip, at + 6), le16(zip, at + 8));
        let (packed, size) = (le32(zip, at + 18), le32(zip, at + 22));
        let name_end = at + 30 + le16(zip, at + 26);
        let data = name_end + le16(zip, at + 28);
        let program = zip.get(at + 30..name_end).is_some_and(|name| name.to_ascii_uppercase().ends_with(b".EXE"));
        at += 4;
        if !program || size as u64 > LARGEST_PATCH {
            continue;
        }
        // With flag 8 the sizes come after the data: deflate knows its own end.
        let end = if flags & 8 != 0 { zip.len() } else { data.saturating_add(packed) };
        let Some(stored) = zip.get(data..end) else { continue };
        match method {
            0 if flags & 8 == 0 => members.push(stored.to_vec()),
            8 => members.extend(inflate(stored, size)),
            _ => {}
        }
    }
    members
}

/// Deflate (RFC 1951), enough for a zip's members.
fn inflate(input: &[u8], size: usize) -> Result<Vec<u8>, String> {
    struct Bits<'a> {
        input: &'a [u8],
        at: usize,
        buffer: u32,
        count: u32,
    }
    impl Bits<'_> {
        fn take(&mut self, n: u32) -> Result<u32, String> {
            while self.count < n {
                let byte = *self.input.get(self.at).ok_or("deflate data ends early")?;
                self.at += 1;
                self.buffer |= (byte as u32) << self.count;
                self.count += 8;
            }
            let value = self.buffer & ((1u32 << n) - 1);
            self.buffer >>= n;
            self.count -= n;
            Ok(value)
        }
    }
    /// Code counts per length and the symbols in code order.
    struct Huffman {
        counts: [u16; 16],
        symbols: Vec<u16>,
    }
    impl Huffman {
        fn new(lengths: &[u8]) -> Huffman {
            let mut counts = [0u16; 16];
            for &length in lengths {
                counts[length as usize] += 1;
            }
            counts[0] = 0;
            let mut offsets = [0u16; 16];
            for length in 1..15 {
                offsets[length + 1] = offsets[length] + counts[length];
            }
            let mut symbols = vec![0u16; lengths.len()];
            for (symbol, &length) in lengths.iter().enumerate() {
                if length != 0 {
                    symbols[offsets[length as usize] as usize] = symbol as u16;
                    offsets[length as usize] += 1;
                }
            }
            Huffman { counts, symbols }
        }
        fn decode(&self, bits: &mut Bits) -> Result<u16, String> {
            let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
            for length in 1..16 {
                code |= bits.take(1)? as i32;
                let count = self.counts[length] as i32;
                if code - count < first {
                    return Ok(self.symbols[(index + (code - first)) as usize]);
                }
                index += count;
                first = (first + count) << 1;
                code <<= 1;
            }
            Err("bad deflate code".into())
        }
    }
    const LENGTH_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const LENGTH_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const DISTANCE_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    const DISTANCE_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

    let mut bits = Bits { input, at: 0, buffer: 0, count: 0 };
    let mut out = Vec::with_capacity(size);
    loop {
        let last = bits.take(1)?;
        match bits.take(2)? {
            0 => {
                bits.buffer = 0;
                bits.count = 0;
                let length = le16(input, bits.at);
                let start = bits.at + 4;
                out.extend_from_slice(input.get(start..start + length).ok_or("stored block ends early")?);
                bits.at = start + length;
            }
            kind @ (1 | 2) => {
                let (literals, distances) = if kind == 1 {
                    let mut lengths = [0u8; 288];
                    lengths[..144].fill(8);
                    lengths[144..256].fill(9);
                    lengths[256..280].fill(7);
                    lengths[280..].fill(8);
                    (Huffman::new(&lengths), Huffman::new(&[5u8; 30]))
                } else {
                    let literal_count = bits.take(5)? as usize + 257;
                    let distance_count = bits.take(5)? as usize + 1;
                    let code_count = bits.take(4)? as usize + 4;
                    let mut code_lengths = [0u8; 19];
                    for &place in &ORDER[..code_count] {
                        code_lengths[place] = bits.take(3)? as u8;
                    }
                    let codes = Huffman::new(&code_lengths);
                    let mut lengths = Vec::with_capacity(literal_count + distance_count);
                    while lengths.len() < literal_count + distance_count {
                        let symbol = codes.decode(&mut bits)?;
                        let (value, repeat) = match symbol {
                            0..=15 => (symbol as u8, 1),
                            16 => (*lengths.last().ok_or("repeat with nothing before")?, 3 + bits.take(2)? as usize),
                            17 => (0, 3 + bits.take(3)? as usize),
                            _ => (0, 11 + bits.take(7)? as usize),
                        };
                        lengths.extend(std::iter::repeat(value).take(repeat));
                    }
                    (Huffman::new(&lengths[..literal_count]), Huffman::new(&lengths[literal_count..literal_count + distance_count]))
                };
                loop {
                    let symbol = literals.decode(&mut bits)? as usize;
                    if symbol < 256 {
                        out.push(symbol as u8);
                    } else if symbol == 256 {
                        break;
                    } else {
                        let index = symbol - 257;
                        let length = *LENGTH_BASE.get(index).ok_or("bad length")? as usize + bits.take(LENGTH_EXTRA[index] as u32)? as usize;
                        let index = distances.decode(&mut bits)? as usize;
                        let distance = *DISTANCE_BASE.get(index).ok_or("bad distance")? as usize + bits.take(DISTANCE_EXTRA[index] as u32)? as usize;
                        if distance > out.len() {
                            return Err("deflate distance too far".into());
                        }
                        for _ in 0..length {
                            out.push(out[out.len() - distance]);
                        }
                    }
                }
            }
            _ => return Err("bad deflate block".into()),
        }
        if last == 1 {
            return Ok(out);
        }
    }
}

// The .RTPatch stream: an MSB-first bit stream, LZSS with adaptive Huffman
// codes for literals, lengths and distances (rtptool's `codec.rs`).

const STREAM_MAGIC: u32 = 0xb59c;

struct BitIn {
    pos: usize,
    end: usize,
    bl: u32,
}

impl BitIn {
    fn bit(&mut self, buf: &[u8]) -> Result<u8, String> {
        if self.pos >= self.end {
            return Err("patch stream ends early".into());
        }
        let value = (buf[self.pos] >> (self.bl - 1)) & 1;
        self.bl -= 1;
        if self.bl == 0 {
            self.pos += 1;
            self.bl = 8;
        }
        Ok(value)
    }

    fn bits(&mut self, n: u32, buf: &[u8]) -> Result<u32, String> {
        let mut value = 0;
        for _ in 0..n {
            value = (value << 1) | self.bit(buf)? as u32;
        }
        Ok(value)
    }
}

/// The adaptive Huffman tree, laid out in bytes as the patcher's own was.
struct HuffTree {
    m: Vec<u8>,
}

impl HuffTree {
    fn r16u(&self, off: usize) -> u32 {
        self.m[off] as u32 | ((self.m[off + 1] as u32) << 8)
    }

    fn r16s(&self, off: usize) -> i32 {
        let v = self.r16u(off);
        if v & 0x8000 != 0 { v as i32 - 0x10000 } else { v as i32 }
    }

    fn w16(&mut self, off: usize, val: i32) {
        let v = (val & 0xffff) as u16;
        self.m[off] = v as u8;
        self.m[off + 1] = (v >> 8) as u8;
    }

    fn r32(&self, off: usize) -> usize {
        u32::from_le_bytes(self.m[off..off + 4].try_into().unwrap()) as usize
    }

    fn w32(&mut self, off: usize, val: usize) {
        self.m[off..off + 4].copy_from_slice(&(val as u32).to_le_bytes());
    }

    fn new(esc_bits: u32, num_levels: usize, init_period: u32, upd_period: u32) -> Self {
        let alpha = 1usize << esc_bits;
        let off_groupcnt = 0x34usize;
        let off_symtab = num_levels * 2 + 0x34;
        let off_slot = num_levels * 6 + 0x38;
        let off_weight = num_levels * 6 + 0x40 + alpha * 4;
        let off_limit = off_weight + 4 + alpha * 2;
        let mut t = HuffTree { m: vec![0u8; off_limit + 0xc0 + 0x100] };
        t.w16(0x32, init_period as i32);
        t.w16(0x02, init_period as i32);
        t.w16(0x00, init_period as i32);
        t.w16(0x30, upd_period as i32);
        t.w16(0x2e, upd_period as i32);
        t.w16(0x2c, upd_period as i32);
        t.w16(0x06, esc_bits as i32);
        t.w16(0x04, num_levels as i32);
        t.w32(0x0c, off_groupcnt);
        t.w32(0x20, off_symtab);
        t.w32(0x1c, off_slot);
        t.w32(0x18, off_weight);
        t.w32(0x14, off_limit);
        t.w32(0x10, off_limit);
        t.w16(0x0a, 1);
        t.w16(0x08, 1);
        t.w16(off_groupcnt, 2);
        for i in 1..num_levels {
            t.w16(off_groupcnt + i * 2, 0);
        }
        t.w32(off_symtab, off_slot);
        for i in 1..=num_levels {
            t.w32(off_symtab + i * 4, off_slot + 8);
        }
        let wbase = off_weight + alpha * 2;
        t.w32(off_slot, wbase);
        for i in 1..=(alpha + 1) {
            t.w32(off_slot + i * 4, wbase + 2);
        }
        for j in 0..alpha {
            t.w16(off_weight + j * 2, 0x8000);
        }
        t.w16(off_weight + alpha * 2, 0);
        t.w16(off_weight + alpha * 2 + 2, 0);
        t.w16(0x24, alpha as i32);
        let lim = t.r32(0x10);
        for k in 0..0x30 {
            t.w32(lim + k * 4, 0);
        }
        t.build_limits(0);
        t
    }

    fn build_limits(&mut self, start: usize) {
        let gc = self.r32(0x0c);
        let lim = self.r32(0x10);
        let num = self.r16u(0x04) as usize;
        let mut s3: i32 = if start == 0 { 2 } else { self.r16s(lim + (start - 1) * 8) * 2 };
        for level in start..num {
            let s4 = s3 - self.r16s(gc + level * 2);
            self.w16(lim + level * 8, s4);
            s3 = s4 * 2;
            self.w16(lim + level * 8 + 2, s3);
            self.w16(lim + level * 8 + 4, s4 * 4);
            self.w16(lim + level * 8 + 6, s4 * 16);
        }
    }

    /// True when the countdown reaches zero and the tree is to be rebuilt.
    fn update_freq(&mut self, sym: usize) -> bool {
        let w = self.r32(0x18);
        let cur = self.r16u(w + sym * 2);
        self.w16(w + sym * 2, (cur + 1) as i32);
        let cnt = self.r16s(0x00) - 1;
        self.w16(0x00, cnt);
        (cnt & 0xffff) == 0
    }

    /// Registers a new symbol; returns the lowest level for `build_limits`.
    fn add_symbol(&mut self, newsym: usize) -> usize {
        let w = self.r32(0x18);
        let slot = self.r32(0x1c);
        let gc = self.r32(0x0c);
        let st = self.r32(0x20);
        let iv = newsym * 2;
        self.w16(w + iv, 1);
        let n_slots = self.r16u(0x08) as usize;
        self.w32(slot + n_slots * 4, w + iv);
        let n_slots = n_slots + 1;
        self.w16(0x08, n_slots as i32);
        if n_slots == 2 {
            return 0;
        }
        let n_groups = self.r16u(0x0a) as usize;
        let num = self.r16u(0x04) as usize;
        let level = if n_groups < num {
            self.w16(0x0a, (n_groups + 1) as i32);
            n_groups.wrapping_sub(1) & 0xffff
        } else {
            let mut u = n_groups.wrapping_sub(2) & 0xffff;
            while self.r16s(gc + u * 2) == 0 {
                u = u.wrapping_sub(1) & 0xffff;
            }
            u
        };
        let v = self.r16s(gc + level * 2);
        self.w16(gc + level * 2, v - 1);
        let v = self.r16s(gc + 2 + level * 2);
        self.w16(gc + 2 + level * 2, v + 2);
        let v = self.r32(st + (level + 1) * 4);
        self.w32(st + (level + 1) * 4, v.wrapping_sub(4));
        for u in (level + 2)..=num {
            let v = self.r32(st + u * 4);
            self.w32(st + u * 4, v.wrapping_add(4));
        }
        level
    }

    fn rebuild(&mut self) {
        let slot = self.r32(0x1c);
        let symt = self.r32(0x20);
        let gc = self.r32(0x0c);
        let n_slots = self.r16u(0x08) as usize;
        let upd = self.r16s(0x2c);
        let num = self.r16u(0x04) as usize;
        let mut maxw: u32 = 0;
        self.w16(0x2c, upd - 1);

        // Halve the weights when the period says so, and find the largest.
        for i in 0..n_slots {
            let p = self.r32(slot + i * 4);
            let mut wv = self.r16u(p);
            if ((upd - 1) & 0xffff) == 0 {
                wv >>= 1;
                self.w16(p, wv as i32);
            }
            maxw = maxw.max(wv);
        }

        // Partition the slots by weight, heaviest first, a bit at a time.
        if maxw != 0 {
            let mut mask = 0x8000u32;
            while (maxw & mask) == 0 {
                mask = (mask >> 1) | 0x8000;
            }
            let mut la: usize = 0;
            while la < n_slots {
                let pcur = self.r32(slot + la * 4);
                if (self.r16u(pcur) & mask) == 0 {
                    let mut u17 = la + 1;
                    let mut ins = la;
                    if n_slots <= u17 {
                        break;
                    }
                    let mut u5 = ins;
                    while u17 < n_slots {
                        let pp = slot + u17 * 4;
                        let p9 = self.r32(pp);
                        u5 = ins;
                        if (self.r16u(p9) & mask) != 0 {
                            u5 = ins + 1;
                            let pcur_val = self.r32(slot + ins * 4);
                            self.w32(slot + ins * 4, p9);
                            self.w32(pp, pcur_val);
                        }
                        u17 += 1;
                        ins = u5;
                    }
                    if u5 != la {
                        la = u5 - 1;
                    }
                    let nm = mask >> 1;
                    mask = nm | 0x8000;
                    if (nm & 1) != 0 {
                        break;
                    }
                } else {
                    la += 1;
                }
            }
        }

        // Rebalance the groups of each code length.
        let mut la: usize = 0;
        let mut n_groups = self.r16u(0x0a) as usize;
        let mut ustk = n_groups.wrapping_sub(1) & 0xffff;
        let mut moved: i32 = 0;
        if n_groups != 0 {
            loop {
                let pgc = gc + la * 2;
                let p2 = symt + la * 4;
                let g = self.r16u(pgc) as usize;
                if g == 0 {
                    la += 1;
                } else {
                    let p1 = self.r32(p2 + 4);
                    let w_first = self.r16u(self.r32(self.r32(p2)));
                    let w_last = self.r16u(self.r32(p1.wrapping_sub(4)));
                    let w_last2 = self.r16u(self.r32(p1.wrapping_sub(8)));
                    if g < 3 || ((num.wrapping_sub(1)) & 0xffff) == la || w_first < w_last + w_last2 {
                        let mut p16 = p2 + 4;
                        let mut found = false;
                        let mut acc = self.r16u(self.r32(p1.wrapping_sub(4))) as i32;
                        let mut u17 = la + 2;
                        while u17 < n_groups {
                            let p4 = symt + u17 * 4;
                            let w = self.r16s(self.r32(self.r32(p4)));
                            acc = (acc - w) & 0xffff;
                            let gcnt17 = self.r16u(gc + u17 * 2);
                            let wn = self.r16u(self.r32(self.r32(p4).wrapping_add(4)));
                            if gcnt17 > 1 && ((acc & 0x8000) != 0 || (acc as u32) < wn) {
                                found = true;
                                break;
                            }
                            u17 += 1;
                        }
                        if !found {
                            la += 1;
                        } else {
                            let v = self.r16s(pgc);
                            self.w16(pgc, v - 1);
                            moved += 1;
                            la += 1;
                            let v = self.r32(p16);
                            self.w32(p16, v.wrapping_sub(4));
                            let v = self.r16s(gc + la * 2);
                            self.w16(gc + la * 2, v + 2);
                            let v = self.r32(p2 + 8);
                            self.w32(p2 + 8, v.wrapping_add(4));
                            if la < u17.wrapping_sub(1) & 0xffff {
                                let span = u17.wrapping_sub(1) - la;
                                la += span;
                                for _ in 0..span {
                                    let v = self.r32(p16 + 8);
                                    self.w32(p16 + 8, v.wrapping_add(4));
                                    p16 += 4;
                                }
                            }
                            let v = self.r16s(gc + la * 2);
                            self.w16(gc + la * 2, v + 1);
                            let v = self.r32(p16 + 4);
                            self.w32(p16 + 4, v.wrapping_add(4));
                            let v = self.r16s(gc + 2 + la * 2);
                            self.w16(gc + 2 + la * 2, v - 2);
                            if self.r16s(gc + ustk * 2) == 0 {
                                n_groups -= 1;
                                self.w16(0x0a, n_groups as i32);
                                ustk = ustk.wrapping_sub(1) & 0xffff;
                            }
                            la = 0;
                        }
                    } else {
                        moved += 1;
                        let v = self.r16s(pgc.wrapping_sub(2));
                        self.w16(pgc.wrapping_sub(2), v + 1);
                        let v = self.r16s(pgc);
                        self.w16(pgc, v - 3);
                        let v = self.r16s(gc + 2 + la * 2);
                        self.w16(gc + 2 + la * 2, v + 2);
                        let v = self.r32(p2);
                        self.w32(p2, v.wrapping_add(4));
                        let v = self.r32(p2 + 4);
                        self.w32(p2 + 4, v.wrapping_sub(8));
                        if ustk == la {
                            n_groups += 1;
                            self.w16(0x0a, n_groups as i32);
                            ustk = ustk.wrapping_add(1) & 0xffff;
                        }
                        la = 0;
                    }
                }
                if la >= n_groups {
                    break;
                }
            }
        }

        // Tune the periods by how much moved.
        if moved < 0x10 {
            if moved < 8 && self.r16u(0x2e) != 1 {
                let v = self.r16u(0x02);
                self.w16(0x02, (v << 1) as i32);
                let v = self.r16u(0x2c);
                self.w16(0x2c, (v >> 1) as i32);
                let v = self.r16u(0x2e);
                self.w16(0x2e, (v >> 1) as i32);
            }
        } else {
            let v = self.r16u(0x32);
            self.w16(0x02, v as i32);
            let v = self.r16u(0x30);
            self.w16(0x2e, v as i32);
        }
        let v = self.r16u(0x02);
        self.w16(0x00, v as i32);
        if self.r16u(0x2c) == 0 {
            let v = self.r16u(0x2e);
            self.w16(0x2c, v as i32);
        }
    }

    fn decode(&mut self, bi: &mut BitIn, buf: &[u8]) -> Result<u16, String> {
        if bi.pos >= bi.end {
            return Err("patch stream ends early".into());
        }
        let bl = bi.bl as i32;
        let mut val = ((1i32 << bl) - 1) & buf[bi.pos] as i32;
        let mut idx = bl - 1;
        let mut tot = bl;
        let lim = self.r32(0x10);
        if (val as u32) < self.r16u(lim + (idx as usize) * 8) {
            loop {
                bi.pos += 1;
                if bi.pos >= bi.end {
                    return Err("patch stream ends early".into());
                }
                idx += 8;
                tot += 8;
                val = (((val & 0xff) << 8) | buf[bi.pos] as i32) & 0xffff;
                if (val as u32) >= self.r16u(lim + (idx as usize) * 8) {
                    break;
                }
            }
        }
        idx -= 1;
        let mut cnt = (tot - 1) & 0xff;
        let mut unused: i32 = 0;
        while cnt != 0 {
            let lim_off = lim.wrapping_add(2).wrapping_add((idx as usize).wrapping_mul(8));
            let threshold = if lim_off < self.m.len().saturating_sub(1) { self.r16u(lim_off) as i32 } else { 0 };
            if val < threshold {
                break;
            }
            idx -= 1;
            cnt -= 1;
            val >>= 1;
            unused += 1;
        }
        let symt = self.r32(0x20);
        let level = ((idx + 1) & 0xffff) as usize;
        let slot_arr = self.r32(symt + level * 4);
        let k = (val - self.r16s(lim + level * 8)) as usize & 0xffff;
        let p = self.r32(slot_arr + k * 4);
        let sym = ((p.wrapping_sub(self.r32(0x18))) >> 1) as u16;
        if unused == 0 {
            unused = 8;
            bi.pos += 1;
        }
        bi.bl = unused as u32;
        if self.update_freq(sym as usize) {
            self.rebuild();
            self.build_limits(0);
        }
        if sym == self.r16u(0x24) as u16 {
            // A symbol not seen before, sent as it is.
            let raw = bi.bits(self.r16u(0x06), buf)?;
            let level = self.add_symbol(raw as usize);
            self.build_limits(level);
            return Ok(raw as u16);
        }
        Ok(sym)
    }
}

/// Decodes the stream at `offset`, up to `limit` bytes of output.
fn decompress(data: &[u8], offset: usize, limit: usize) -> Result<Vec<u8>, String> {
    let mut bi = BitIn { pos: offset, end: data.len(), bl: 8 };
    if bi.bits(16, data)? != STREAM_MAGIC {
        return Err("the patch isn't the expected one".into());
    }
    let raw_literals = bi.bits(8, data)? != 0;
    bi.bits(8, data)?;
    let init_period = bi.bits(12, data)?;
    let upd_period = bi.bits(12, data)?;
    let dist_bits = if bi.bits(4, data)? == 8 { 7 } else { 6 };
    let mut literals = (!raw_literals).then(|| HuffTree::new(8, 0x10, init_period, upd_period));
    let mut lengths = HuffTree::new(6, 0x0c, init_period, upd_period);
    let mut distances = HuffTree::new(6, 0x0c, init_period, upd_period);
    let mut out = Vec::with_capacity(limit.min(1 << 21));
    while out.len() < limit {
        if bi.bit(data)? == 0 {
            let byte = match literals.as_mut() {
                Some(tree) => tree.decode(&mut bi, data)?,
                None => bi.bits(8, data)? as u16,
            };
            out.push(byte as u8);
        } else {
            let low = bi.bits(dist_bits, data)?;
            let high = distances.decode(&mut bi, data)? as u32;
            let distance = (high << dist_bits) | low;
            if distance == 0 {
                break;
            }
            let length = (lengths.decode(&mut bi, data)? & 0x7f) as usize;
            let back = distance as usize + 1;
            for _ in 0..length {
                if out.len() >= limit {
                    break;
                }
                let at = out.len();
                out.push(if at >= back { out[at - back] } else { 0 });
            }
        }
    }
    Ok(out)
}

// A changed file's steps (rtptool's `apply.rs`), for one old file.

struct Steps<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Steps<'a> {
    fn byte(&mut self) -> Result<u8, String> {
        let byte = *self.data.get(self.pos).ok_or("patch steps end early")?;
        self.pos += 1;
        Ok(byte)
    }

    fn bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        let bytes = self.data.get(self.pos..self.pos + n).ok_or("patch steps end early")?;
        self.pos += n;
        Ok(bytes)
    }

    /// A number: the top bit is the sign, the run of ones after it says how
    /// many bytes follow (low byte first), and the rest are its top bits.
    fn number(&mut self) -> Result<i64, String> {
        let first = self.byte()? as u64;
        let mut count = 0u32;
        let mut mask = 0x40u64;
        while mask > 0 && (first & mask) != 0 {
            count += 1;
            mask >>= 1;
        }
        let value = if count == 0 {
            first & 0x3f
        } else {
            let mut tail = 0u64;
            for i in 0..count {
                tail |= (self.byte()? as u64) << (8 * i);
            }
            ((first & ((0x40u64 >> count) - 1)) << (8 * count)) | tail
        };
        Ok(if first & 0x80 != 0 { -(value as i64) } else { value as i64 })
    }

    fn size(&mut self) -> Result<usize, String> {
        usize::try_from(self.number()?).map_err(|_| "bad patch step".to_string())
    }
}

fn apply(old: &[u8], steps: &[u8], size: usize) -> Result<Vec<u8>, String> {
    let mut r = Steps { data: steps, pos: 0 };
    let mut out = vec![0u8; size];
    let mut at: usize = 0;
    let mut poke_at: i64 = 0;
    let mut gaps: Vec<(usize, usize)> = Vec::new();
    let mut templates: Vec<(usize, usize)> = Vec::new();

    fn grow(out: &mut Vec<u8>, n: usize) {
        if n > out.len() {
            out.resize(n, 0);
        }
    }
    fn copy(old: &[u8], out: &mut Vec<u8>, at: &mut usize, gaps: &mut Vec<(usize, usize)>, advance: usize, from: usize, count: usize) {
        if advance > 0 {
            gaps.push((*at, advance));
            *at += advance;
        }
        grow(out, *at + count);
        let end = (from + count).min(old.len());
        let length = end.saturating_sub(from);
        if length > 0 {
            out[*at..*at + length].copy_from_slice(&old[from..end]);
        }
        *at += count;
    }
    fn fill(out: &mut Vec<u8>, at: &mut usize, gaps: &mut Vec<(usize, usize)>, seek: usize, pattern: &[u8], count: usize) {
        if seek > 0 {
            gaps.push((*at, seek));
            *at += seek;
        }
        grow(out, *at + count);
        if pattern.iter().any(|&byte| byte != 0) {
            for i in 0..count {
                out[*at + i] = pattern[i % pattern.len()];
            }
        }
        *at += count;
    }
    fn poke(out: &mut Vec<u8>, at: i64, width: usize, delta: i64) {
        let Ok(p) = usize::try_from(at) else { return };
        grow(out, p + width);
        let mut bytes = [0u8; 8];
        bytes[..width].copy_from_slice(&out[p..p + width]);
        let value = (u64::from_le_bytes(bytes) as i64).wrapping_add(delta);
        out[p..p + width].copy_from_slice(&value.to_le_bytes()[..width]);
    }
    let signed = |byte: u8| byte as i8 as i64;

    while r.pos < steps.len() {
        match r.byte()? {
            0x01 => break,
            0x02 => {
                r.number()?;
                at = 0;
                poke_at = 0;
            }
            step @ (0x03 | 0x04) => {
                let advance = if step == 0x04 { r.size()? } else { 0 };
                let from = r.size()?;
                let count = r.size()?;
                copy(old, &mut out, &mut at, &mut gaps, advance, from, count);
            }
            0x05 => {
                if size > at {
                    gaps.push((at, size - at));
                }
                for &(gap, length) in &gaps {
                    grow(&mut out, gap + length);
                    out[gap..gap + length].copy_from_slice(r.bytes(length)?);
                }
                gaps.clear();
            }
            0x06 => {
                poke_at += r.number()?;
                let delta = signed(r.byte()?);
                poke(&mut out, poke_at, 1, delta);
            }
            0x07 | 0x0e => {
                poke_at = 0;
                let delta = signed(r.byte()?);
                for _ in 0..r.size()? {
                    poke_at += r.number()?;
                    poke(&mut out, poke_at, 1, delta);
                }
            }
            0x08 => {
                let from = r.size()?;
                let count = r.size()?;
                templates.push((from, count));
            }
            step @ (0x09 | 0x0a) => {
                let advance = if step == 0x0a { r.size()? } else { 0 };
                let &(from, count) = templates.get(r.size()?).ok_or("bad patch template")?;
                copy(old, &mut out, &mut at, &mut gaps, advance, from, count);
            }
            step @ (0x0b | 0x0c) => {
                let seek = if step == 0x0c { r.size()? } else { 0 };
                let count = r.size()?;
                fill(&mut out, &mut at, &mut gaps, seek, &[], count);
            }
            0x0d => {
                poke_at = 0;
                for _ in 0..r.size()? {
                    poke_at += r.number()?;
                    let delta = signed(r.byte()?);
                    poke(&mut out, poke_at, 1, delta);
                }
            }
            0x0f => {
                poke_at = 0;
                let delta = i16::from_le_bytes(r.bytes(2)?.try_into().unwrap()) as i64;
                for _ in 0..r.size()? {
                    poke_at += r.number()?;
                    poke(&mut out, poke_at, 2, delta);
                }
            }
            0x10 => {
                poke_at = 0;
                let delta = i32::from_le_bytes(r.bytes(4)?.try_into().unwrap()) as i64;
                for _ in 0..r.size()? {
                    poke_at += r.number()?;
                    poke(&mut out, poke_at, 4, delta);
                }
            }
            step @ (0x11..=0x16) => {
                let seek = if step >= 0x14 { r.size()? } else { 0 };
                let width = [1, 2, 4][((step - 0x11) % 3) as usize];
                let pattern = r.bytes(width)?.to_vec();
                let count = r.size()?;
                fill(&mut out, &mut at, &mut gaps, seek, &pattern, count);
            }
            other => return Err(format!("unknown patch step {other:#x}")),
        }
    }
    out.truncate(size);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inflates_stored_and_fixed_blocks() {
        // "hello" stored, and "hello hello hello" with fixed codes (Python's zlib, raw deflate).
        let stored = [1u8, 5, 0, 0xfa, 0xff, b'h', b'e', b'l', b'l', b'o'];
        assert_eq!(inflate(&stored, 5).unwrap(), b"hello");
        let fixed = [0xcbu8, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x90, 0x00];
        assert_eq!(inflate(&fixed, 17).unwrap(), b"hello hello hello");
    }

    #[test]
    fn step_numbers() {
        let mut steps = Steps { data: &[0x05, 0x85, 0x41, 0x34, 0x12], pos: 0 };
        assert_eq!(steps.number().unwrap(), 5);
        assert_eq!(steps.number().unwrap(), -5);
        // One byte follows: 0x01 << 8 | 0x34... with the top bits of 0x41 (one length bit, value 1).
        assert_eq!(steps.number().unwrap(), 0x0134);
    }

    #[test]
    fn steps_copy_and_fill_gaps() {
        // Copy 3 bytes from 2 after a gap of 2, then fill the gap and the tail.
        let old = b"abcdefgh";
        let steps = [0x04, 2, 2, 3, 0x05, b'X', b'Y', b'Z', 0x01];
        assert_eq!(apply(old, &steps, 6).unwrap(), b"XYcdeZ");
    }

    /// A block as in `PATCH.RTP`: the name in its field, the size, 22 bytes of checksum and
    /// dates, and the name again with its length.
    fn file_block(name: &str, size: usize) -> Vec<u8> {
        let mut block = name.as_bytes().to_vec();
        block.resize(SIZE_AT, 0);
        block.extend((size as u32).to_le_bytes());
        block.resize(NAME_LENGTH_AT, 0x23);
        block.push(name.len() as u8 + 1);
        block.extend(name.as_bytes());
        block.push(0);
        block
    }

    fn file_record(name: &str, old_size: Option<usize>, size: usize, data: &[u8]) -> Vec<u8> {
        let mut record = [(data.len() as u32).to_le_bytes(); 2].concat();
        record.extend(old_size.map(|old| file_block(name, old)).unwrap_or_default());
        record.extend(file_block(name, size));
        record.extend(data);
        record
    }

    const OLD: &[u8] = b"abcdefgh";
    const NEW: &[u8] = b"XYcdeZ";

    /// A patch from `OLD` to `NEW` with the two added files, after a name that isn't a record.
    fn small_patch() -> Vec<u8> {
        let mut patch = b"K*, about LOLG.DAT\0 and others".to_vec();
        patch.extend(file_record(PROGRAM, Some(OLD.len()), NEW.len(), &[0x04, 2, 2, 3, 0x05, b'X', b'Y', b'Z', 0x01]));
        patch.extend(file_record("OPTTEXT.TRR", None, 5, b"texts"));
        for name in ADDED_ROOMS {
            patch.extend(file_record(name, None, 4, b"room"));
        }
        patch.extend(file_record("CREDITS.TRR", None, 7, b"credits"));
        patch
    }

    fn game_folder(name: &str, program: &[u8]) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("rtpatch-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("lolg.dat"), program).unwrap();
        folder
    }

    #[test]
    fn the_patch_changes_the_program_and_adds_its_texts() {
        let folder = game_folder("changes", OLD);
        let place = folder.to_str().unwrap();
        assert_eq!(apply_to(place, &small_patch(), &|bytes| bytes == NEW), Ok(7));
        let read = |name: &str| std::fs::read(folder.join(name)).unwrap();
        assert_eq!(read("lolg.dat"), NEW, "under the name it had");
        assert_eq!(read("LOLG.DAT.106"), OLD);
        assert_eq!((read("OPTTEXT.TRR"), read("CREDITS.TRR")), (b"texts".to_vec(), b"credits".to_vec()));
        assert!(ADDED_ROOMS.iter().all(|name| read(&format!("WOMS/{name}")) == b"room"));
        assert!(apply_to(place, &small_patch(), &|bytes| bytes == NEW).unwrap_err().contains("already"));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_other_languages_patch_is_refused() {
        let folder = game_folder("language", OLD);
        let place = folder.to_str().unwrap();
        let apply = |game: &[u8]| {
            std::fs::write(folder.join(GAME_TEXTS), game).unwrap();
            apply_to(place, &small_patch(), &|bytes| bytes == NEW)
        };
        assert!(apply(b"\x01\0Texte\0context").unwrap_err().contains("another language"));
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2, "nothing written");
        assert_eq!(apply(b"\x01\0texts\0others"), Ok(7));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_language_is_known_by_the_texts_the_game_has_already() {
        let patch = b"\x02\0\0\0Menu principal\0Sauvegarder\0Charger\0Acc\x82l\x82ration\0OK\0";
        // Most of them, in any place and order; the new option isn't in the game yet.
        assert!(speaks(b"MIX\x01\0Charger\0\x07\0Sauvegarder\0 Menu principal \0", patch));
        // A word both languages have, however often, doesn't make them the same.
        assert!(!speaks(b"Main menu\0Save\0Charger\0Charger\0Charger\0OK\0", patch));
        assert!(!speaks(b"", patch));
    }

    #[test]
    fn a_patch_that_does_not_fit_writes_nothing() {
        // Another language's program with the same length, and one of another length.
        for program in [&b"ABCDEFGH"[..], b"abc"] {
            let folder = game_folder("unfit", program);
            assert!(apply_to(folder.to_str().unwrap(), &small_patch(), &|bytes| bytes == NEW).is_err());
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
            assert_eq!(std::fs::read(folder.join("lolg.dat")).unwrap(), program);
            std::fs::remove_dir_all(&folder).unwrap();
        }
    }

    #[test]
    fn a_cut_off_patch_has_no_record() {
        let patch = small_patch();
        for length in 0..patch.len() {
            let _ = record(&patch[..length], PROGRAM);
            assert!(record(&patch[..length], "CREDITS.TRR").is_none(), "at {length}");
        }
        assert!(record(&patch, "CREDITS.TRR").is_some());
    }

    #[test]
    fn a_zip_gives_its_programs() {
        let mut zip = b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0\0\0\0\0\x03\0\0\0\x03\0\0\0\x05\0\0\0a.txtabc".to_vec();
        zip.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0\0\0\0\0\x03\0\0\0\x03\0\0\0\x05\0\0\0p.exeMZ!");
        assert_eq!(zip_members(&zip), [b"MZ!".to_vec()]);
    }

    #[test]
    fn a_wrong_file_is_not_the_patch() {
        let file = std::env::temp_dir().join(format!("rtpatch-test-not-a-patch-{}", std::process::id()));
        for bytes in [&b"PK\x03\x04 not really"[..], b"", b"\x09PATCH.RTP\0"] {
            std::fs::write(&file, bytes).unwrap();
            assert_eq!(patch_data(&file), Ok(None));
        }
        std::fs::write(&file, small_patch()).unwrap();
        assert_eq!(patch_data(&file), Ok(Some(small_patch())));
        let _ = std::fs::remove_file(&file);
    }

    /// A `.7z` that holds `contents` as it is, not packed.
    fn stored_7z(contents: &[u8]) -> Vec<u8> {
        // Two bytes for a size: enough for these.
        let size = [0x80 | (contents.len() >> 8) as u8, contents.len() as u8];
        let mut header = b"\x01\x04\x06\x00\x01\x09".to_vec();
        header.extend(size);
        header.extend(b"\x00\x07\x0b\x01\x00\x01\x01\x00\x0c");
        header.extend(size);
        header.extend(b"\x00\x00\x00");
        let mut archive = b"7z\xbc\xaf\x27\x1c\x00\x04\0\0\0\0".to_vec();
        archive.extend((contents.len() as u64).to_le_bytes());
        archive.extend((header.len() as u64).to_le_bytes());
        archive.extend([0; 4]);
        archive.extend(contents);
        archive.extend(header);
        archive
    }

    #[test]
    fn a_7z_with_the_patch_is_taken_and_another_says_why_not() {
        let file = std::env::temp_dir().join(format!("rtpatch-test-7z-{}", std::process::id()));
        assert!(small_patch().len() < 1 << 14);
        std::fs::write(&file, stored_7z(&small_patch())).unwrap();
        assert_eq!(patch_data(&file), Ok(Some(small_patch())));
        std::fs::write(&file, stored_7z(b"a picture")).unwrap();
        assert!(patch_data(&file).unwrap_err().contains("no patch 1.30"));
        std::fs::write(&file, &stored_7z(&small_patch())[..40]).unwrap();
        assert!(patch_data(&file).unwrap_err().contains("damaged"));
        let _ = std::fs::remove_file(&file);
    }
}
