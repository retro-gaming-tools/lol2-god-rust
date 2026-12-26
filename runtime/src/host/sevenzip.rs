//! Reads a `.7z`, which is how some sites pack patch 1.30: its files' data, unpacked, with no
//! crate and no other program. LZMA, LZMA2 and stored data are read, with or without the filter
//! 7-Zip puts on programs (BCJ x86). A password, or 7-Zip's rarer methods (BCJ2, PPMd, bzip2),
//! are not: `folders` says so.
//!
//! Written from the format's description (`7zFormat.txt`, LZMA specification), both public
//! domain. An archive comes from a stranger, so every size and place in it is checked.

const MAGIC: &[u8] = b"7z\xbc\xaf\x27\x1c";
/// The archive's start: the magic, the version, and where its header is.
const START: usize = 32;
const DAMAGED: &str = "the .7z is damaged";
const UNKNOWN: &str = "the .7z is packed in a way the port can't read. Unpack it and pick the file in it";

pub fn is_7z(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

/// The unpacked data of each folder, which is what 7z calls files packed together: they lie in
/// it one after another. More than `most` bytes in all is an error.
pub fn folders(archive: &[u8], most: usize) -> Result<Vec<Vec<u8>>, String> {
    if !is_7z(archive) || archive.len() < START {
        return Err(DAMAGED.to_string());
    }
    let number = |at: usize| u64::from_le_bytes(archive[at..at + 8].try_into().unwrap());
    let mut header = slice(archive, (START as u64).checked_add(number(12)), number(20))?.to_vec();
    // The header may be packed itself, and that one's header too.
    for _ in 0..4 {
        let mut reader = Reader { data: &header, at: 0 };
        match reader.byte()? {
            0x17 => {
                let streams = reader.streams()?;
                header = unpack(archive, &streams, most)?.into_iter().next().ok_or(DAMAGED)?;
            }
            0x01 => {
                return match reader.byte()? {
                    0x04 => unpack(archive, &reader.streams()?, most),
                    0x00 | 0x05 => Ok(Vec::new()),
                    _ => Err(UNKNOWN.to_string()),
                };
            }
            _ => return Err(DAMAGED.to_string()),
        }
    }
    Err(DAMAGED.to_string())
}

fn slice(bytes: &[u8], at: Option<u64>, size: u64) -> Result<&[u8], String> {
    let start = at.and_then(|at| usize::try_from(at).ok());
    let end = at.and_then(|at| at.checked_add(size)).and_then(|end| usize::try_from(end).ok());
    start.zip(end).and_then(|(start, end)| bytes.get(start..end)).ok_or_else(|| DAMAGED.to_string())
}

/// One step of a folder's packing: its method, that method's settings and how much comes out.
struct Coder {
    method: Vec<u8>,
    settings: Vec<u8>,
    size: u64,
}

/// A folder: its coders in the order they unpack.
type Folder = Vec<Coder>;

/// Where the packed data is, and how to unpack it: one packed stream for each folder.
struct Streams {
    place: u64,
    packed: Vec<u64>,
    folders: Vec<Folder>,
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, String> {
        self.at += 1;
        self.data.get(self.at - 1).copied().ok_or_else(|| DAMAGED.to_string())
    }

    fn take(&mut self, count: u64) -> Result<&'a [u8], String> {
        let taken = slice(self.data, Some(self.at as u64), count)?;
        self.at += taken.len();
        Ok(taken)
    }

    /// A number: the first byte's leading ones say how many bytes follow, its rest is the top.
    fn number(&mut self) -> Result<u64, String> {
        let first = self.byte()?;
        let mut value = 0u64;
        for byte in 0..8 {
            let mask = 0x80u8 >> byte;
            if first & mask == 0 {
                return Ok(value | ((first & (mask - 1)) as u64) << (8 * byte));
            }
            value |= (self.byte()? as u64) << (8 * byte);
        }
        Ok(value)
    }

    /// A count of things that take a byte each at least, so no more than there are bytes.
    fn count(&mut self) -> Result<usize, String> {
        let count = self.number()?;
        if count > self.data.len() as u64 { Err(DAMAGED.to_string()) } else { Ok(count as usize) }
    }

    /// Checksums of `count` things, which aren't used: the patch in the archive is checked.
    fn skip_checksums(&mut self, count: usize) -> Result<(), String> {
        let there = if self.byte()? != 0 {
            count
        } else {
            let bits = self.take(count.div_ceil(8) as u64)?;
            (0..count).filter(|index| bits[index / 8] & (0x80 >> (index % 8)) != 0).count()
        };
        self.take(there as u64 * 4).map(drop)
    }

    fn streams(&mut self) -> Result<Streams, String> {
        let mut streams = Streams { place: 0, packed: Vec::new(), folders: Vec::new() };
        loop {
            match self.byte()? {
                // The end, or how the folders split into files, which nothing here needs.
                0x00 | 0x08 => return Ok(streams),
                0x06 => {
                    streams.place = self.number()?;
                    let count = self.count()?;
                    loop {
                        match self.byte()? {
                            0x00 => break,
                            0x09 => streams.packed = (0..count).map(|_| self.number()).collect::<Result<_, _>>()?,
                            0x0a => self.skip_checksums(count)?,
                            _ => return Err(DAMAGED.to_string()),
                        }
                    }
                }
                0x07 => {
                    if self.byte()? != 0x0b {
                        return Err(DAMAGED.to_string());
                    }
                    let count = self.count()?;
                    if self.byte()? != 0 {
                        return Err(UNKNOWN.to_string());
                    }
                    let mut orders = Vec::new();
                    for _ in 0..count {
                        let (coders, order) = self.folder()?;
                        streams.folders.push(coders);
                        orders.push(order);
                    }
                    if self.byte()? != 0x0c {
                        return Err(DAMAGED.to_string());
                    }
                    for (folder, order) in streams.folders.iter_mut().zip(orders) {
                        for coder in folder.iter_mut() {
                            coder.size = self.number()?;
                        }
                        let mut coders: Vec<Option<Coder>> = folder.drain(..).map(Some).collect();
                        folder.extend(order.into_iter().filter_map(|index| coders[index].take()));
                    }
                    loop {
                        match self.byte()? {
                            0x00 => break,
                            0x0a => self.skip_checksums(count)?,
                            _ => return Err(DAMAGED.to_string()),
                        }
                    }
                }
                _ => return Err(DAMAGED.to_string()),
            }
        }
    }

    /// A folder's coders as they're listed, and the order they unpack in. Each takes one stream
    /// and gives one, so they form a chain.
    fn folder(&mut self) -> Result<(Folder, Vec<usize>), String> {
        let count = self.count()?;
        if !(1..=4).contains(&count) {
            return Err(UNKNOWN.to_string());
        }
        let mut coders = Vec::new();
        for _ in 0..count {
            let flags = self.byte()?;
            let method = self.take((flags & 15) as u64)?.to_vec();
            if flags & 0x10 != 0 && (self.number()?, self.number()?) != (1, 1) || flags & 0xc0 != 0 {
                return Err(UNKNOWN.to_string());
            }
            let settings = if flags & 0x20 != 0 { self.number().and_then(|size| self.take(size))?.to_vec() } else { Vec::new() };
            coders.push(Coder { method, settings, size: 0 });
        }
        // Pairs of a coder and the one whose output it takes.
        let pairs = (1..count).map(|_| Ok((self.number()? as usize, self.number()? as usize))).collect::<Result<Vec<_>, String>>()?;
        let mut order: Vec<usize> = (0..count).filter(|coder| pairs.iter().all(|(to, _)| to != coder)).take(1).collect();
        while let Some((next, _)) = order.last().and_then(|last| pairs.iter().find(|(_, from)| from == last)) {
            if *next >= count || order.contains(next) {
                return Err(DAMAGED.to_string());
            }
            order.push(*next);
        }
        if order.len() == count { Ok((coders, order)) } else { Err(DAMAGED.to_string()) }
    }
}

fn unpack(archive: &[u8], streams: &Streams, most: usize) -> Result<Vec<Vec<u8>>, String> {
    if streams.packed.len() != streams.folders.len() {
        return Err(DAMAGED.to_string());
    }
    let mut at = (START as u64).checked_add(streams.place);
    let mut unpacked: Vec<Vec<u8>> = Vec::new();
    let mut room = most;
    for (folder, &size) in streams.folders.iter().zip(&streams.packed) {
        let mut data = slice(archive, at, size)?.to_vec();
        at = at.and_then(|at| at.checked_add(size));
        for coder in folder {
            let size = usize::try_from(coder.size).ok().filter(|size| *size <= room).ok_or("the .7z holds more than the patch. Unpack it and pick the patch in it")?;
            data = match coder.method.as_slice() {
                [0x00] => data,
                [0x03, 0x01, 0x01] => lzma(&data, &coder.settings, size)?,
                [0x21] => lzma2(&data, size)?,
                [0x03, 0x03, 0x01, 0x03] | [0x04] => {
                    undo_x86(&mut data);
                    data
                }
                _ => return Err(UNKNOWN.to_string()),
            };
            if data.len() != size {
                return Err(DAMAGED.to_string());
            }
        }
        room = room.saturating_sub(data.len());
        unpacked.push(data);
    }
    Ok(unpacked)
}

// ---- LZMA ----

/// The range decoder: reads bits whose chance of being 0 is known.
struct Range<'a> {
    data: &'a [u8],
    at: usize,
    range: u32,
    code: u32,
}

/// Chances start even, at half of 2048.
const EVEN: u16 = 1024;

impl<'a> Range<'a> {
    fn new(data: &'a [u8]) -> Result<Range<'a>, String> {
        let start = data.get(..5).filter(|start| start[0] == 0).ok_or(DAMAGED)?;
        Ok(Range { data, at: 5, range: u32::MAX, code: u32::from_be_bytes(start[1..].try_into().unwrap()) })
    }

    fn fill(&mut self) -> Result<(), String> {
        if self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | *self.data.get(self.at).ok_or(DAMAGED)? as u32;
            self.at += 1;
        }
        Ok(())
    }

    fn bit(&mut self, chance: &mut u16) -> Result<usize, String> {
        let bound = (self.range >> 11) * *chance as u32;
        let bit = if self.code < bound {
            self.range = bound;
            *chance += (2048 - *chance) >> 5;
            0
        } else {
            self.range -= bound;
            self.code -= bound;
            *chance -= *chance >> 5;
            1
        };
        self.fill()?;
        Ok(bit)
    }

    /// `count` bits with even chances, highest first.
    fn plain(&mut self, count: u32) -> Result<usize, String> {
        let mut value = 0;
        for _ in 0..count {
            self.range >>= 1;
            let one = self.code >= self.range;
            if one {
                self.code -= self.range;
            }
            value = value << 1 | one as usize;
            self.fill()?;
        }
        Ok(value)
    }

    /// `count` bits, highest first, each with the chance for the bits before it.
    fn tree(&mut self, chances: &mut [u16], count: u32) -> Result<usize, String> {
        let mut at = 1;
        for _ in 0..count {
            at = at << 1 | self.bit(&mut chances[at])?;
        }
        Ok(at - (1 << count))
    }

    /// The same, lowest bit first.
    fn tree_reversed(&mut self, chances: &mut [u16], count: u32) -> Result<usize, String> {
        let (mut at, mut value) = (1, 0);
        for index in 0..count {
            let bit = self.bit(&mut chances[at])?;
            at = at << 1 | bit;
            value |= bit << index;
        }
        Ok(value)
    }
}

/// The chances for the length of a match.
struct Lengths {
    choice: [u16; 2],
    low: [[u16; 8]; 16],
    middle: [[u16; 8]; 16],
    high: [u16; 256],
}

impl Lengths {
    fn new() -> Lengths {
        Lengths { choice: [EVEN; 2], low: [[EVEN; 8]; 16], middle: [[EVEN; 8]; 16], high: [EVEN; 256] }
    }

    fn read(&mut self, range: &mut Range, position: usize) -> Result<usize, String> {
        if range.bit(&mut self.choice[0])? == 0 {
            Ok(2 + range.tree(&mut self.low[position], 3)?)
        } else if range.bit(&mut self.choice[1])? == 0 {
            Ok(10 + range.tree(&mut self.middle[position], 3)?)
        } else {
            Ok(18 + range.tree(&mut self.high, 8)?)
        }
    }
}

/// What the decoder has learned so far.
struct Lzma {
    /// How many bits of the byte before, and of the place, choose a literal's chances.
    literal_context: u32,
    literal_place: u32,
    /// How many bits of the place choose the other chances.
    place: u32,
    /// What the last few steps were (0 to 11; under 7 the last was a literal).
    state: usize,
    /// The last four distances, less one.
    last: [usize; 4],
    literal: Vec<[u16; 0x300]>,
    is_match: [[u16; 16]; 12],
    is_repeat: [u16; 12],
    is_repeat_older: [u16; 12],
    is_repeat_long: [[u16; 16]; 12],
    is_repeat_second: [u16; 12],
    is_repeat_third: [u16; 12],
    slot: [[u16; 64]; 4],
    special: [[u16; 32]; 14],
    align: [u16; 16],
    lengths: Lengths,
    repeat_lengths: Lengths,
}

impl Lzma {
    fn new(settings: u8) -> Result<Lzma, String> {
        if settings >= 9 * 5 * 5 {
            return Err(DAMAGED.to_string());
        }
        let settings = settings as u32;
        let (literal_context, literal_place, place) = (settings % 9, settings / 9 % 5, settings / 45);
        Ok(Lzma {
            literal_context,
            literal_place,
            place,
            state: 0,
            last: [0; 4],
            literal: vec![[EVEN; 0x300]; 1 << (literal_context + literal_place)],
            is_match: [[EVEN; 16]; 12],
            is_repeat: [EVEN; 12],
            is_repeat_older: [EVEN; 12],
            is_repeat_long: [[EVEN; 16]; 12],
            is_repeat_second: [EVEN; 12],
            is_repeat_third: [EVEN; 12],
            slot: [[EVEN; 64]; 4],
            special: [[EVEN; 32]; 14],
            align: [EVEN; 16],
            lengths: Lengths::new(),
            repeat_lengths: Lengths::new(),
        })
    }

    /// Unpacks until `out` holds `end` bytes. What's in it from `start` on can be copied from.
    fn run(&mut self, range: &mut Range, out: &mut Vec<u8>, start: usize, end: usize) -> Result<(), String> {
        while out.len() < end {
            let at = out.len() - start;
            let place = at & ((1 << self.place) - 1);
            let state = self.state;
            if range.bit(&mut self.is_match[state][place])? == 0 {
                self.literal(range, out, at)?;
                continue;
            }
            let length = if range.bit(&mut self.is_repeat[state])? == 0 {
                let length = self.lengths.read(range, place)?;
                let distance = self.distance(range, length)?;
                self.last = [distance, self.last[0], self.last[1], self.last[2]];
                self.state = if state < 7 { 7 } else { 10 };
                length
            } else if range.bit(&mut self.is_repeat_older[state])? == 0 {
                if range.bit(&mut self.is_repeat_long[state][place])? == 0 {
                    self.state = if state < 7 { 9 } else { 11 };
                    1
                } else {
                    self.repeated(range, place)?
                }
            } else {
                let which = if range.bit(&mut self.is_repeat_second[state])? == 0 { 1 } else { 2 + range.bit(&mut self.is_repeat_third[state])? };
                self.last[..=which].rotate_right(1);
                self.repeated(range, place)?
            };
            // A match that reaches past the end belongs to no archive of a known size.
            if self.last[0] >= at || length > end - out.len() {
                return Err(DAMAGED.to_string());
            }
            for _ in 0..length {
                out.push(out[out.len() - 1 - self.last[0]]);
            }
        }
        Ok(())
    }

    fn repeated(&mut self, range: &mut Range, place: usize) -> Result<usize, String> {
        self.state = if self.state < 7 { 8 } else { 11 };
        self.repeat_lengths.read(range, place)
    }

    fn literal(&mut self, range: &mut Range, out: &mut Vec<u8>, at: usize) -> Result<(), String> {
        let before = if at == 0 { 0 } else { out[out.len() - 1] as usize };
        let context = (at & ((1 << self.literal_place) - 1)) << self.literal_context | before >> (8 - self.literal_context);
        let chances = &mut self.literal[context];
        let mut symbol = 1;
        if self.state >= 7 {
            // After a match, the byte that would have come next in it helps, until it differs.
            let mut expected = *out.len().checked_sub(1 + self.last[0]).and_then(|from| out.get(from)).ok_or(DAMAGED)? as usize;
            while symbol < 0x100 {
                let guess = expected >> 7 & 1;
                expected <<= 1;
                let bit = range.bit(&mut chances[(1 + guess) << 8 | symbol])?;
                symbol = symbol << 1 | bit;
                if bit != guess {
                    break;
                }
            }
        }
        while symbol < 0x100 {
            symbol = symbol << 1 | range.bit(&mut chances[symbol])?;
        }
        out.push(symbol as u8);
        self.state = match self.state {
            0..=3 => 0,
            4..=9 => self.state - 3,
            _ => self.state - 6,
        };
        Ok(())
    }

    /// A new match's distance, less one.
    fn distance(&mut self, range: &mut Range, length: usize) -> Result<usize, String> {
        let slot = range.tree(&mut self.slot[(length - 2).min(3)], 6)?;
        if slot < 4 {
            return Ok(slot);
        }
        let bits = (slot >> 1) as u32 - 1;
        let base = (2 | slot & 1) << bits;
        if slot < 14 {
            Ok(base + range.tree_reversed(&mut self.special[slot], bits)?)
        } else {
            Ok(base + (range.plain(bits - 4)? << 4) + range.tree_reversed(&mut self.align, 4)?)
        }
    }
}

/// An LZMA stream with no header: the settings byte and the dictionary's size are in the archive.
fn lzma(data: &[u8], settings: &[u8], size: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    Lzma::new(*settings.first().ok_or(DAMAGED)?)?.run(&mut Range::new(data)?, &mut out, 0, size)?;
    Ok(out)
}

/// LZMA2: chunks of LZMA, or of plain bytes.
fn lzma2(data: &[u8], size: usize) -> Result<Vec<u8>, String> {
    let mut reader = Reader { data, at: 0 };
    let mut out: Vec<u8> = Vec::new();
    let mut start = 0;
    let mut lzma: Option<Lzma> = None;
    let mut settings = None;
    loop {
        let control = reader.byte()?;
        if control == 0 {
            return Ok(out);
        }
        if control == 1 || control >= 0xe0 {
            start = out.len();
        }
        let low = u16::from_be_bytes([reader.byte()?, reader.byte()?]) as usize + 1;
        if control < 0x80 {
            if control > 2 || out.len() + low > size {
                return Err(DAMAGED.to_string());
            }
            out.extend_from_slice(reader.take(low as u64)?);
            continue;
        }
        let end = out.len() + low + ((control as usize & 0x1f) << 16);
        let packed = u16::from_be_bytes([reader.byte()?, reader.byte()?]) as u64 + 1;
        if end > size {
            return Err(DAMAGED.to_string());
        }
        if control >= 0xc0 {
            settings = Some(reader.byte()?);
        }
        if control >= 0xa0 {
            lzma = Some(Lzma::new(settings.ok_or(DAMAGED)?)?);
        }
        lzma.as_mut().ok_or(DAMAGED)?.run(&mut Range::new(reader.take(packed)?)?, &mut out, start, end)?;
    }
}

// ---- BCJ x86 ----

/// Undoes 7-Zip's filter for programs, which turns the targets of calls and jumps (`E8`, `E9`)
/// from relative to absolute, as those repeat more and pack better.
fn undo_x86(data: &mut [u8]) {
    let outer = |byte: u8| byte == 0 || byte == 0xff;
    // Which of the last bytes were a call or jump left as it was.
    let mut mask = 0u32;
    let mut before: Option<usize> = None;
    let mut at = 0;
    while at + 5 <= data.len() {
        if data[at] & 0xfe != 0xe8 {
            at += 1;
            continue;
        }
        let since = before.map_or(at + 5, |before| at - before);
        before = Some(at);
        mask = if since > 5 { 0 } else { (0..since).fold(mask, |mask, _| (mask & 0x77) << 1) };
        let top = data[at + 4];
        if outer(top) && matches!(mask >> 1 & 7, 0 | 1 | 2 | 4) && mask >> 1 < 0x10 {
            let mut from = u32::from_le_bytes(data[at + 1..at + 5].try_into().unwrap());
            let to = loop {
                let to = from.wrapping_sub(at as u32 + 5);
                if mask == 0 {
                    break to;
                }
                let index = [0, 1, 2, 2, 3, 3, 3, 3][(mask >> 1) as usize & 7] * 8;
                if !outer((to >> (24 - index)) as u8) {
                    break to;
                }
                from = to ^ (((1u64 << (32 - index)) - 1) as u32);
            };
            // The top byte says only which way: all of bit 24.
            let to = to & 0x01ff_ffff;
            let to = if to & 0x0100_0000 != 0 { to | 0xff00_0000 } else { to };
            data[at + 1..at + 5].copy_from_slice(&to.to_le_bytes());
            at += 5;
            mask = 0;
        } else {
            at += 1;
            mask |= if outer(top) { 0x11 } else { 1 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up program: calls and jumps, near and far, among text that repeats.
    fn program() -> Vec<u8> {
        let mut data = b"MZ made up for a test ".to_vec();
        for index in 0..60u32 {
            data.push(if index % 3 == 0 { 0xe9 } else { 0xe8 });
            data.extend(0x400u32.wrapping_sub(data.len() as u32 * (index % 2 + 1)).to_le_bytes());
            data.extend(&b"push pop move call"[..(index % 7) as usize]);
            if index % 11 == 0 {
                data.extend([0xe8, 0xe8, 0, 0xff, 0xe9, 0, 0, 0, 0xff]);
            }
        }
        data
    }

    // Streams and archives of `program()`, made by Python's lzma and by bsdtar
    // (`analysis/lol2/sevenzip/vectors.py` in the tool's folder).
    const X86: &[u8] = &[77, 90, 32, 109, 97, 100, 101, 32, 117, 112, 32, 102, 111, 114, 32, 97, 32, 116, 101, 115, 116, 32, 233, 4, 4, 0, 0, 232, 232, 33, 255, 233, 0, 0, 0, 255, 232, 223, 3, 0, 0, 112, 232, 4, 4, 0, 0, 112, 117, 233, 210, 3, 0, 0, 112, 117, 115, 232, 4, 4, 0, 0, 112, 117, 115, 104, 232, 193, 3, 0, 0, 112, 117, 115, 104, 32, 233, 4, 4, 0, 0, 112, 117, 115, 104, 32, 112, 232, 172, 3, 0, 0, 232, 4, 4, 0, 0, 112, 233, 161, 3, 0, 0, 112, 117, 232, 4, 4, 0, 0, 112, 117, 115, 232, 146, 3, 0, 0, 112, 117, 115, 104, 232, 232, 128, 255, 233, 0, 0, 0, 255, 233, 4, 4, 0, 0, 112, 117, 115, 104, 32, 232, 118, 3, 0, 0, 112, 117, 115, 104, 32, 112, 232, 4, 4, 0, 0, 233, 102, 3, 0, 0, 112, 232, 4, 4, 0, 0, 112, 117, 232, 89, 3, 0, 0, 112, 117, 115, 233, 4, 4, 0, 0, 112, 117, 115, 104, 232, 72, 3, 0, 0, 112, 117, 115, 104, 32, 232, 4, 4, 0, 0, 112, 117, 115, 104, 32, 112, 233, 51, 3, 0, 0, 232, 4, 4, 0, 0, 112, 232, 232, 225, 255, 233, 0, 0, 0, 255, 232, 31, 3, 0, 0, 112, 117, 233, 4, 4, 0, 0, 112, 117, 115, 232, 16, 3, 0, 0, 112, 117, 115, 104, 232, 4, 4, 0, 0, 112, 117, 115, 104, 32, 233, 253, 2, 0, 0, 112, 117, 115, 104, 32, 112, 232, 4, 4, 0, 0, 232, 237, 2, 0, 0, 112, 233, 4, 4, 0, 0, 112, 117, 232, 224, 2, 0, 0, 112, 117, 115, 232, 4, 4, 0, 0, 112, 117, 115, 104, 233, 207, 2, 0, 0, 112, 117, 115, 104, 32, 232, 232, 68, 0, 234, 0, 0, 0, 255, 232, 4, 4, 0, 0, 112, 117, 115, 104, 32, 112, 232, 177, 2, 0, 0, 233, 4, 4, 0, 0, 112, 232, 166, 2, 0, 0, 112, 117, 232, 4, 4, 0, 0, 112, 117, 115, 233, 151, 2, 0, 0, 112, 117, 115, 104, 232, 4, 4, 0, 0, 112, 117, 115, 104, 32, 232, 132, 2, 0, 0, 112, 117, 115, 104, 32, 112, 233, 4, 4, 0, 0, 232, 116, 2, 0, 0, 112, 232, 4, 4, 0, 0, 112, 117, 232, 232, 162, 0, 234, 0, 0, 0, 255, 233, 94, 2, 0, 0, 112, 117, 115, 232, 4, 4, 0, 0, 112, 117, 115, 104, 232, 77, 2, 0, 0, 112, 117, 115, 104, 32, 233, 4, 4, 0, 0, 112, 117, 115, 104, 32, 112, 232, 56, 2, 0, 0, 232, 4, 4, 0, 0, 112, 233, 45, 2, 0, 0, 112, 117, 232, 4, 4, 0, 0, 112, 117, 115, 232, 30, 2, 0, 0, 112, 117, 115, 104, 233, 4, 4, 0, 0, 112, 117, 115, 104, 32, 232, 11, 2, 0, 0, 112, 117, 115, 104, 32, 112, 232, 232, 9, 1, 234, 0, 0, 0, 255, 232, 4, 4, 0, 0, 233, 242, 1, 0, 0, 112, 232, 4, 4, 0, 0, 112, 117, 232, 229, 1, 0, 0, 112, 117, 115];
    const LZMA: &[u8] = &[0, 38, 150, 128, 5, 209, 109, 39, 72, 146, 124, 155, 99, 39, 197, 68, 207, 208, 191, 195, 89, 157, 232, 16, 144, 184, 88, 131, 186, 138, 243, 199, 84, 67, 179, 168, 152, 14, 203, 138, 237, 106, 152, 246, 135, 115, 41, 9, 68, 90, 76, 8, 137, 201, 96, 218, 91, 202, 176, 27, 240, 94, 111, 225, 136, 153, 142, 2, 44, 115, 34, 36, 102, 193, 103, 157, 84, 78, 154, 57, 110, 68, 224, 88, 45, 171, 199, 148, 117, 84, 48, 29, 121, 100, 82, 134, 214, 87, 229, 87, 222, 140, 123, 117, 153, 115, 11, 220, 238, 7, 134, 19, 120, 140, 12, 39, 31, 22, 204, 197, 146, 111, 33, 92, 102, 62, 164, 175, 23, 164, 52, 193, 151, 175, 59, 69, 99, 252, 239, 42, 104, 60, 243, 176, 66, 207, 179, 88, 151, 159, 70, 77, 177, 121, 73, 20, 167, 43, 45, 111, 222, 192, 61, 108, 97, 103, 49, 95, 221, 193, 223, 38, 125, 58, 199, 203, 224, 46, 111, 159, 135, 82, 112, 223, 107, 147, 32, 55, 174, 220, 102, 49, 114, 114, 103, 251, 166, 10, 3, 115, 192, 178, 172, 22, 120, 114, 182, 255, 86, 62, 250, 44, 39, 117, 96, 105, 214, 161, 255, 100, 169, 176, 8, 212, 255, 142, 167, 41, 63, 126, 242, 176, 77, 235, 167, 167, 19, 5, 87, 88, 88, 68, 174, 176, 120, 253, 249, 22, 194];
    const LZMA2: &[u8] = &[224, 2, 37, 0, 243, 93, 0, 38, 150, 128, 5, 209, 109, 39, 72, 146, 124, 155, 99, 39, 197, 68, 207, 208, 191, 195, 89, 157, 232, 16, 144, 184, 88, 131, 186, 138, 243, 199, 84, 67, 179, 168, 152, 14, 203, 138, 237, 106, 152, 246, 135, 115, 41, 9, 68, 90, 76, 8, 137, 201, 96, 218, 91, 202, 176, 27, 240, 94, 111, 225, 136, 153, 142, 2, 44, 115, 34, 36, 102, 193, 103, 157, 84, 78, 154, 57, 110, 68, 224, 88, 45, 171, 199, 148, 117, 84, 48, 29, 121, 100, 82, 134, 214, 87, 229, 87, 222, 140, 123, 117, 153, 115, 11, 220, 238, 7, 134, 19, 120, 140, 12, 39, 31, 22, 204, 197, 146, 111, 33, 92, 102, 62, 164, 175, 23, 164, 52, 193, 151, 175, 59, 69, 99, 252, 239, 42, 104, 60, 243, 176, 66, 207, 179, 88, 151, 159, 70, 77, 177, 121, 73, 20, 167, 43, 45, 111, 222, 192, 61, 108, 97, 103, 49, 95, 221, 193, 223, 38, 125, 58, 199, 203, 224, 46, 111, 159, 135, 82, 112, 223, 107, 147, 32, 55, 174, 220, 102, 49, 114, 114, 103, 251, 166, 10, 3, 115, 192, 178, 172, 22, 120, 114, 182, 255, 86, 62, 250, 44, 39, 117, 96, 105, 214, 161, 255, 100, 169, 176, 8, 212, 255, 142, 167, 41, 63, 126, 242, 176, 77, 235, 167, 167, 19, 5, 87, 88, 85, 175, 8, 192, 0];
    const ARCHIVE: &[u8] = &[55, 122, 188, 175, 39, 28, 0, 3, 18, 204, 31, 174, 116, 1, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0, 0, 0, 0, 197, 143, 15, 60, 0, 57, 25, 72, 72, 102, 210, 76, 199, 161, 249, 201, 71, 173, 22, 54, 148, 136, 13, 136, 229, 62, 31, 163, 118, 229, 61, 168, 140, 120, 111, 151, 145, 172, 255, 80, 209, 252, 136, 17, 122, 102, 6, 39, 68, 23, 65, 246, 130, 85, 101, 101, 255, 69, 42, 119, 167, 177, 128, 199, 233, 72, 116, 75, 89, 239, 66, 54, 55, 72, 25, 99, 247, 16, 175, 127, 5, 83, 142, 139, 146, 24, 222, 135, 51, 109, 148, 204, 20, 74, 243, 238, 169, 24, 254, 222, 152, 41, 85, 210, 46, 166, 245, 202, 6, 185, 165, 240, 252, 217, 5, 146, 9, 115, 29, 146, 146, 148, 72, 14, 235, 212, 55, 199, 31, 117, 248, 14, 173, 80, 180, 183, 32, 183, 167, 18, 131, 189, 51, 87, 192, 48, 16, 253, 232, 227, 246, 156, 38, 181, 41, 39, 182, 45, 82, 61, 65, 218, 98, 125, 87, 124, 162, 69, 178, 193, 203, 247, 50, 48, 31, 160, 82, 88, 76, 124, 183, 188, 230, 20, 160, 217, 111, 30, 11, 222, 182, 120, 178, 117, 147, 216, 19, 115, 172, 196, 164, 125, 1, 213, 25, 42, 18, 7, 30, 44, 153, 177, 94, 57, 189, 96, 182, 172, 182, 128, 78, 83, 30, 38, 210, 235, 244, 193, 231, 82, 208, 117, 50, 148, 22, 63, 150, 11, 85, 244, 111, 226, 104, 166, 1, 0, 170, 23, 118, 23, 211, 31, 82, 53, 9, 52, 133, 92, 254, 228, 123, 157, 0, 0, 129, 51, 7, 174, 15, 213, 55, 221, 41, 185, 198, 102, 218, 142, 28, 97, 83, 27, 253, 114, 39, 82, 181, 110, 111, 175, 232, 218, 80, 209, 14, 193, 153, 67, 204, 46, 132, 96, 197, 172, 196, 236, 203, 176, 64, 179, 231, 178, 241, 155, 255, 17, 252, 251, 245, 255, 107, 27, 228, 54, 112, 178, 173, 101, 213, 28, 3, 142, 229, 224, 93, 160, 107, 112, 231, 18, 136, 248, 136, 157, 192, 197, 101, 168, 46, 32, 210, 67, 0, 112, 153, 63, 152, 42, 215, 49, 67, 228, 195, 129, 53, 219, 240, 155, 19, 4, 31, 255, 175, 81, 128, 0, 23, 6, 129, 2, 1, 9, 114, 0, 7, 11, 1, 0, 1, 35, 3, 1, 1, 5, 93, 0, 0, 128, 0, 12, 128, 148, 10, 1, 153, 12, 13, 124, 0, 0];
    const ARCHIVE_PPMD: &[u8] = &[55, 122, 188, 175, 39, 28, 0, 3, 239, 94, 200, 190, 15, 0, 0, 0, 0, 0, 0, 0, 98, 0, 0, 0, 0, 0, 0, 0, 201, 9, 89, 218, 0, 113, 241, 123, 123, 203, 248, 242, 228, 109, 103, 153, 1, 0, 0, 1, 4, 6, 0, 1, 9, 15, 0, 7, 11, 1, 0, 1, 35, 3, 4, 1, 5, 6, 0, 0, 0, 1, 12, 25, 0, 8, 10, 1, 112, 7, 202, 149, 0, 0, 5, 1, 17, 13, 0, 97, 0, 46, 0, 116, 0, 120, 0, 116, 0, 0, 0, 20, 10, 1, 0, 157, 246, 197, 196, 180, 148, 221, 1, 18, 10, 1, 0, 157, 246, 197, 196, 180, 148, 221, 1, 19, 10, 1, 0, 252, 244, 197, 196, 180, 148, 221, 1, 21, 6, 1, 0, 32, 128, 164, 129, 0, 0];
    const ARCHIVE_FILTER: &[u8] = &[55, 122, 188, 175, 39, 28, 0, 4, 226, 99, 160, 143, 229, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 236, 244, 167, 98, 224, 2, 37, 0, 221, 93, 0, 38, 150, 128, 5, 209, 109, 39, 72, 146, 124, 155, 99, 39, 197, 68, 207, 208, 191, 195, 89, 157, 232, 16, 144, 176, 0, 8, 155, 119, 138, 192, 141, 27, 51, 119, 99, 127, 116, 216, 142, 206, 164, 158, 8, 238, 105, 12, 92, 34, 13, 117, 98, 103, 241, 220, 213, 55, 145, 124, 237, 117, 45, 142, 220, 88, 101, 61, 160, 56, 70, 191, 17, 31, 26, 224, 5, 150, 149, 141, 36, 133, 135, 157, 253, 59, 167, 195, 226, 78, 179, 38, 2, 37, 214, 237, 244, 61, 151, 81, 91, 83, 240, 189, 31, 199, 142, 110, 205, 254, 130, 106, 237, 190, 188, 63, 42, 121, 202, 252, 235, 25, 151, 46, 109, 3, 164, 190, 198, 32, 244, 189, 160, 113, 67, 77, 232, 220, 108, 238, 105, 59, 56, 250, 14, 225, 153, 47, 198, 150, 111, 135, 236, 74, 191, 86, 227, 234, 206, 13, 72, 40, 133, 167, 129, 29, 130, 70, 197, 174, 164, 238, 233, 127, 186, 187, 10, 45, 236, 113, 84, 164, 12, 38, 90, 226, 86, 30, 92, 75, 152, 75, 167, 193, 251, 205, 39, 246, 41, 234, 252, 31, 141, 38, 207, 208, 61, 212, 93, 170, 13, 47, 146, 124, 234, 143, 145, 170, 121, 128, 188, 160, 0, 1, 4, 6, 0, 1, 9, 128, 229, 0, 7, 11, 1, 0, 2, 33, 33, 1, 8, 4, 3, 3, 1, 3, 1, 0, 12, 130, 38, 130, 38, 0, 0, 0];

    #[test]
    fn the_filter_for_programs_is_undone() {
        let mut data = X86.to_vec();
        assert!(data != program());
        undo_x86(&mut data);
        assert!(data == program());
    }

    #[test]
    fn lzma_and_lzma2_unpack() {
        let size = program().len();
        assert!(lzma(LZMA, &[0x5d], size).unwrap() == program());
        assert!(lzma2(LZMA2, size).unwrap() == program());
        // Plain bytes, as LZMA2 keeps what doesn't pack.
        assert_eq!(lzma2(b"\x01\x00\x02abc\x00", 3).unwrap(), b"abc");
        assert!(lzma2(b"\x01\x00\x02abc\x00", 2).is_err());
    }

    #[test]
    fn a_7z_gives_its_files() {
        for archive in [ARCHIVE, ARCHIVE_FILTER] {
            let folders = folders(archive, 1 << 20).unwrap();
            assert!(folders.iter().any(|folder| folder.ends_with(&program())));
        }
    }

    #[test]
    fn a_7z_too_large_or_of_an_unknown_kind_is_said_so() {
        assert!(folders(ARCHIVE, 100).unwrap_err().contains("more than the patch"));
        assert!(folders(ARCHIVE_PPMD, 1 << 20).unwrap_err().contains("can't read"));
        assert!(folders(b"PK\x03\x04", 100).is_err());
        assert!(folders(MAGIC, 100).is_err());
    }

    #[test]
    fn a_damaged_7z_never_crashes() {
        for archive in [ARCHIVE, ARCHIVE_FILTER] {
            for at in 0..archive.len() {
                let _ = folders(&archive[..at], 1 << 16);
                for change in [0x01, 0x80, 0xff] {
                    let mut damaged = archive.to_vec();
                    damaged[at] ^= change;
                    let _ = folders(&damaged, 1 << 16);
                }
            }
        }
    }
}
