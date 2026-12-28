//! Westwood's file formats, for the port's own menu in the look of the game's (`controls_menu`):
//! the MIX archive, SHP shapes, FNT fonts and a PCX file's palette. The files are the player's.
//! `docs/formats.md` has what each field means.

use std::io::{Read, Seek, SeekFrom};

fn u16_at(data: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(data.get(at..at.checked_add(2)?)?.try_into().ok()?) as usize)
}

fn u32_at(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize)
}

/// A file's name as an archive keeps it: upper case, four letters at a time.
fn name_hash(name: &str) -> u32 {
    name.to_ascii_uppercase().as_bytes().chunks(4).fold(0u32, |hash, letters| {
        let mut part = [0; 4];
        part[..letters.len()].copy_from_slice(letters);
        hash.rotate_left(1).wrapping_add(u32::from_le_bytes(part))
    })
}

/// The largest file taken from an archive: the menus' are a tenth of that.
const LARGEST: usize = 1 << 20;

/// A file of an archive.
pub fn from_mix(archive: &mut (impl Read + Seek), name: &str) -> Option<Vec<u8>> {
    let mut head = [0; 6];
    archive.seek(SeekFrom::Start(0)).ok()?;
    archive.read_exact(&mut head).ok()?;
    let mut table = vec![0; u16_at(&head, 0)? * 12];
    archive.read_exact(&mut table).ok()?;
    let wanted = name_hash(name) as usize;
    let entry = table.chunks(12).find(|entry| u32_at(entry, 0) == Some(wanted))?;
    let (offset, size) = (u32_at(entry, 4)?, u32_at(entry, 8)?);
    if size > LARGEST {
        return None;
    }
    let mut data = vec![0; size];
    archive.seek(SeekFrom::Start((head.len() + table.len() + offset) as u64)).ok()?;
    archive.read_exact(&mut data).ok()?;
    Some(data)
}

/// Unpacks Westwood's LCW ("format 80") to exactly `size` bytes.
fn unpack(data: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(size);
    let mut at = 0;
    while out.len() < size {
        let code = *data.get(at)? as usize;
        at += 1;
        // Where in what is unpacked already a piece is copied from, and how much.
        let (from, count) = match code {
            0x00..=0x7f => {
                let back = (code & 15) << 8 | *data.get(at)? as usize;
                at += 1;
                (out.len().checked_sub(back)?, (code >> 4) + 3)
            }
            0x80 => return None,
            0x81..=0xbf => {
                let count = code & 0x3f;
                out.extend_from_slice(data.get(at..at + count)?);
                at += count;
                continue;
            }
            0xfe => {
                let (count, value) = (u16_at(data, at)?, *data.get(at + 2)?);
                at += 3;
                if out.len() + count > size {
                    return None;
                }
                out.resize(out.len() + count, value);
                continue;
            }
            0xff => {
                at += 4;
                (u16_at(data, at - 2)?, u16_at(data, at - 4)?)
            }
            _ => {
                at += 2;
                (u16_at(data, at - 2)?, (code & 0x3f) + 3)
            }
        };
        if from >= out.len() || out.len() + count > size {
            return None;
        }
        // The piece can reach into what it's writing.
        for place in from..from + count {
            out.push(out[place]);
        }
    }
    (out.len() == size).then_some(out)
}

/// A shape: colours of the palette by rows, 0 for nothing.
#[derive(Clone, PartialEq, Debug)]
pub struct Shape {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

pub fn shapes(file: &[u8]) -> Option<Vec<Shape>> {
    (0..u16_at(file, 0)?).map(|number| shape(file, 2 + u32_at(file, 2 + 4 * number)?)).collect()
}

fn shape(file: &[u8], at: usize) -> Option<Shape> {
    const HAS_COLOURS: usize = 1;
    const NOT_PACKED: usize = 2;
    let flags = u16_at(file, at)?;
    let (width, size, unpacked) = (u16_at(file, at + 3)?, u16_at(file, at + 6)?, u16_at(file, at + 8)?);
    let height = *file.get(at + 2)? as usize;
    let body = file.get(at + 10..at + size)?;
    if flags & HAS_COLOURS != 0 {
        return None;
    }
    let body = if flags & NOT_PACKED != 0 { body.get(..unpacked)?.to_vec() } else { unpack(body, unpacked)? };
    // A 0 is followed by how many there are.
    let (wanted, mut pixels, mut at) = (width * height, Vec::new(), 0);
    while let Some(&value) = body.get(at) {
        if value != 0 {
            pixels.push(value);
            at += 1;
        } else {
            pixels.resize(pixels.len() + *body.get(at + 1)? as usize, 0);
            at += 2;
        }
        if pixels.len() > wanted {
            return None;
        }
    }
    (pixels.len() == wanted).then_some(Shape { width, height, pixels })
}

/// A letter: its shades by rows, 0 for nothing and 15 at most.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Letter {
    pub width: usize,
    /// The first row that has something.
    pub top: usize,
    pub shades: Vec<u8>,
}

pub struct Font {
    pub letters: Vec<Letter>,
}

impl Font {
    pub fn read(file: &[u8]) -> Option<Font> {
        const VERSION: u8 = 5;
        if *file.get(2)? != 0 || *file.get(3)? != VERSION {
            return None;
        }
        let place = |field: usize| u16_at(file, 4 + 2 * field);
        let (info, offsets, widths, heights) = (place(0)?, place(1)?, place(2)?, place(4)?);
        let last = *file.get(info + 3)? as usize;
        let letter = |number: usize| {
            let width = *file.get(widths + number)? as usize;
            let (top, rows) = (*file.get(heights + 2 * number)? as usize, *file.get(heights + 2 * number + 1)? as usize);
            // Two shades a byte, the left one in the low half; a row begins with a byte.
            let line = width.div_ceil(2);
            let start = u16_at(file, offsets + 2 * number)?;
            let data = file.get(start..start + rows * line)?;
            let shade = |place: usize| data[place / width * line + place % width / 2] >> (4 * (place % width % 2)) & 15;
            Some(Letter { width, top, shades: (0..rows * width).map(shade).collect() })
        };
        Some(Font { letters: (0..=last).map(letter).collect::<Option<_>>()? })
    }

    /// The number of a character: the font has the PC's own table of them.
    pub fn number(character: char) -> Option<usize> {
        const FROM_80: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ";
        if character.is_ascii_graphic() || character == ' ' {
            return Some(character as usize);
        }
        FROM_80.chars().position(|known| known == character).map(|place| 0x80 + place)
    }

    fn letter(&self, character: char) -> Option<&Letter> {
        self.letters.get(Font::number(character)?)
    }

    pub fn has(&self, text: &str) -> bool {
        text.chars().all(|character| self.letter(character).is_some())
    }

    /// Each letter of a text and where it begins. Letters overlap by a pixel, as in the game.
    pub fn line<'a>(&'a self, text: &'a str) -> impl Iterator<Item = (usize, &'a Letter)> {
        text.chars().filter_map(move |character| self.letter(character)).scan(0, |x, letter| {
            let left = *x;
            *x += letter.width.saturating_sub(1);
            Some((left, letter))
        })
    }

    pub fn width(&self, text: &str) -> usize {
        self.line(text).map(|(left, letter)| left + letter.width).max().unwrap_or(0)
    }
}

/// The 256 colours at the end of a PCX file, as 0xRRGGBB.
pub fn pcx_palette(file: &[u8]) -> Option<Vec<u32>> {
    const PALETTE_FOLLOWS: u8 = 12;
    let start = file.len().checked_sub(768)?;
    if *file.get(start.checked_sub(1)?)? != PALETTE_FOLLOWS {
        return None;
    }
    Some(file[start..].chunks(3).map(|colour| (colour[0] as u32) << 16 | (colour[1] as u32) << 8 | colour[2] as u32).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let size: usize = files.iter().map(|(_, data)| data.len()).sum();
        let mut out = (files.len() as u16).to_le_bytes().to_vec();
        out.extend((size as u32).to_le_bytes());
        let mut offset = 0u32;
        for (name, data) in files {
            for value in [name_hash(name), offset, data.len() as u32] {
                out.extend(value.to_le_bytes());
            }
            offset += data.len() as u32;
        }
        files.iter().for_each(|(_, data)| out.extend(*data));
        out
    }

    #[test]
    fn a_file_is_found_in_an_archive_by_its_name() {
        let archive = archive(&[("ONE.TXT", b"first"), ("two.shp", b"second")]);
        assert_eq!(from_mix(&mut Cursor::new(&archive), "one.txt").as_deref(), Some(&b"first"[..]));
        assert_eq!(from_mix(&mut Cursor::new(&archive), "TWO.SHP").as_deref(), Some(&b"second"[..]));
        assert_eq!(from_mix(&mut Cursor::new(&archive), "three.shp"), None);
        // Cut short anywhere, it gives nothing or the whole file, never a part.
        for length in 0..archive.len() {
            assert_eq!(from_mix(&mut Cursor::new(&archive[..length]), "TWO.SHP"), None, "{length}");
        }
    }

    #[test]
    fn a_huge_size_in_an_archive_is_refused() {
        let mut archive = archive(&[("A", b"x")]);
        archive[14..18].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(from_mix(&mut Cursor::new(&archive), "A"), None);
    }

    #[test]
    fn each_way_of_packing_unpacks() {
        // As it is, from a little back, from a place, a run, a long piece from a place.
        assert_eq!(unpack(&[0x83, 1, 2, 3], 3).unwrap(), [1, 2, 3]);
        assert_eq!(unpack(&[0x82, 1, 2, 0x00, 2], 5).unwrap(), [1, 2, 1, 2, 1]);
        assert_eq!(unpack(&[0x82, 1, 2, 0xc0, 1, 0], 5).unwrap(), [1, 2, 2, 2, 2]);
        assert_eq!(unpack(&[0xfe, 4, 0, 9], 4).unwrap(), [9; 4]);
        assert_eq!(unpack(&[0x82, 1, 2, 0xff, 4, 0, 0, 0], 6).unwrap(), [1, 2, 1, 2, 1, 2]);
        // Too much, too little, from before the start, and from where nothing is yet.
        for wrong in [&[0x83, 1, 2, 3][..], &[0x81, 1, 0x80], &[0x00, 1], &[0x81, 1, 0xc0, 5, 0], &[0xfe, 0xff, 0xff, 1], &[]] {
            assert_eq!(unpack(wrong, 2), None, "{wrong:x?}");
        }
    }

    fn shape_file(flags: u16, width: u16, height: u8, unpacked: u16, body: &[u8]) -> Vec<u8> {
        let mut file = 1u16.to_le_bytes().to_vec();
        file.extend(4u32.to_le_bytes());
        file.extend(flags.to_le_bytes());
        file.push(height);
        file.extend(width.to_le_bytes());
        file.push(height);
        file.extend((10 + body.len() as u16).to_le_bytes());
        file.extend(unpacked.to_le_bytes());
        file.extend(body);
        file
    }

    #[test]
    fn shapes_are_read_packed_and_plain() {
        let packed = shapes(&shape_file(0, 3, 2, 4, &[0x84, 5, 0, 4, 6])).unwrap();
        assert_eq!(packed, [Shape { width: 3, height: 2, pixels: vec![5, 0, 0, 0, 0, 6] }]);
        // Not packed, and there too a 0 is followed by how many there are.
        let plain = shapes(&shape_file(2, 2, 2, 4, &[1, 0, 2, 4])).unwrap();
        assert_eq!(plain[0].pixels, [1, 0, 0, 4]);
    }

    #[test]
    fn a_broken_shape_is_refused() {
        assert_eq!(shapes(&shape_file(0, 3, 2, 4, &[0x84, 5, 0, 9, 6])), None, "more than its size");
        assert_eq!(shapes(&shape_file(0, 3, 2, 2, &[0x82, 5, 5])), None, "less than its size");
        let whole = shape_file(0, 3, 2, 4, &[0x84, 5, 0, 4, 6]);
        for length in 0..whole.len() {
            assert_eq!(shapes(&whole[..length]), None, "{length}");
        }
    }

    /// Letters up to "B": a space 4 wide, "A" of 3x2 from row 1, "B" of 2x1.
    fn font_file() -> Vec<u8> {
        let count = b'B' as usize + 1;
        let (info, offsets) = (14, 20);
        let widths = offsets + 2 * count;
        let heights = widths + count;
        let data = heights + 2 * count;
        let mut file = vec![0; data];
        file[3] = 5;
        for (field, place) in [info, offsets, widths, data, heights].into_iter().enumerate() {
            file[4 + 2 * field..6 + 2 * field].copy_from_slice(&(place as u16).to_le_bytes());
        }
        file[info + 3] = b'B';
        file[widths + 32] = 4;
        for (letter, width, top, rows, start) in [(b'A', 3, 1, 2, data), (b'B', 2, 0, 1, data + 4)] {
            let letter = letter as usize;
            file[widths + letter] = width;
            (file[heights + 2 * letter], file[heights + 2 * letter + 1]) = (top, rows);
            file[offsets + 2 * letter..offsets + 2 * letter + 2].copy_from_slice(&(start as u16).to_le_bytes());
        }
        file.extend([0x21, 0x03, 0x54, 0x06, 0x87]);
        file
    }

    #[test]
    fn letters_and_lines_of_a_font() {
        let font = Font::read(&font_file()).unwrap();
        assert_eq!(font.letters[b'A' as usize], Letter { width: 3, top: 1, shades: vec![1, 2, 3, 4, 5, 6] });
        assert_eq!(font.letters[b'B' as usize].shades, [7, 8]);
        let places: Vec<usize> = font.line("A B").map(|(left, _)| left).collect();
        assert_eq!((places, font.width("A B")), (vec![0, 2, 5], 7));
        assert!(font.has("AB") && !font.has("ABC") && !font.has("Ä"));
        assert_eq!((Font::number('Ä'), Font::number('Ü'), Font::number('€')), (Some(0x8e), Some(0x9a), None));
    }

    #[test]
    fn a_font_cut_short_is_refused() {
        let whole = font_file();
        for length in 0..whole.len() {
            assert!(Font::read(&whole[..length]).is_none(), "{length}");
        }
    }

    #[test]
    fn the_palette_is_the_pictures_end() {
        let mut picture = vec![10, 5, 1, 8, 12];
        picture.extend((0..768).map(|value| value as u8));
        let palette = pcx_palette(&picture).unwrap();
        assert_eq!((palette.len(), palette[0], palette[1]), (256, 0x00_01_02, 0x03_04_05));
        picture[4] = 0;
        assert!(pcx_palette(&picture).is_none() && pcx_palette(&[12; 10]).is_none());
    }
}
