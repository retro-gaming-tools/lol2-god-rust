//! The launcher's text: two bitmap fonts, Unscii-16 for the usual size and Spleen 6x12 for the
//! small one, drawn as one rectangle for each run of lit pixels in a row. SDL's built-in font
//! has 8 by 8 pixels and no accents; these have 16 and 12 rows, which read better, and all of
//! Latin-1. A pixel is a unit of the launcher's 320 by 240 screen (`screen`). Nothing here draws
//! or knows a game: a runtime fills the rectangles with its own renderer.
//!
//! The fonts' licences are in `assets/`; a port's README names them (the recompiler's README
//! text).

use crate::font_data::{SPLEEN_6X12, UNSCII_16};

/// The first code the tables hold; each glyph is `rows` bytes, one a row.
const FIRST: u32 = 0x20;
const LAST: u32 = 0xFF;

pub struct Font {
    pub width: f32,
    pub height: f32,
    rows: usize,
    data: &'static [u8],
}

/// The usual size: 8 by 16, for the title and the buttons.
pub const NORMAL: Font = Font { width: 8.0, height: 16.0, rows: 16, data: UNSCII_16 };
/// The small size, for what is long or less important: 6 by 12.
pub const SMALL: Font = Font { width: 6.0, height: 12.0, rows: 12, data: SPLEEN_6X12 };
/// The text of the launcher's rows: the small size (user, 2026-12-11: the usual one was too
/// big there).
pub const ROW: Font = SMALL;

impl Font {
    /// A glyph's rows: the one for `c`, or a question mark for what the font hasn't got.
    fn glyph(&self, c: char) -> &'static [u8] {
        let code = if (FIRST..=LAST).contains(&(c as u32)) { c as u32 } else { '?' as u32 };
        let start = (code - FIRST) as usize * self.rows;
        &self.data[start..start + self.rows]
    }

    /// How wide a text is.
    pub fn text_width(&self, text: &str) -> f32 {
        text.chars().count() as f32 * self.width
    }

    /// How many characters fit in `width`.
    pub fn characters_in(&self, width: f32) -> usize {
        (width / self.width) as usize
    }

    /// The rectangles that draw `text` with its top left at (`x`, `y`): one for each run of
    /// lit pixels in a row. The place is rounded to whole pixels, so every pixel is the same size.
    pub fn rectangles(&self, x: f32, y: f32, text: &str) -> Vec<[f32; 4]> {
        let (x, y) = (x.round(), y.round());
        let mut rectangles = Vec::new();
        for (index, c) in text.chars().enumerate() {
            let left = x + index as f32 * self.width;
            for (row, bits) in self.glyph(c).iter().enumerate() {
                let mut column = 0;
                while column < 8 {
                    if bits & (0x80 >> column) == 0 {
                        column += 1;
                        continue;
                    }
                    let start = column;
                    while column < 8 && bits & (0x80 >> column) != 0 {
                        column += 1;
                    }
                    rectangles.push([left + start as f32, y + row as f32, (column - start) as f32, 1.0]);
                }
            }
        }
        rectangles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pixels of a text, as (column, row) pairs.
    fn pixels(font: &Font, text: &str) -> Vec<(i32, i32)> {
        let mut lit = Vec::new();
        for [x, y, width, _] in font.rectangles(0.0, 0.0, text) {
            for pixel in 0..width as i32 {
                lit.push((x as i32 + pixel, y as i32));
            }
        }
        lit
    }

    #[test]
    fn every_printable_character_has_a_glyph_in_its_cell() {
        for font in [&NORMAL, &SMALL] {
            for code in (0x21..=0x7e).chain(0xa1..=0xff) {
                let c = char::from_u32(code).unwrap();
                // A no-break space and a soft hyphen are the Latin-1 ones that show nothing.
                if matches!(code, 0xa0 | 0xad) {
                    continue;
                }
                let lit = pixels(font, &c.to_string());
                assert!(!lit.is_empty(), "{c:?} is blank");
                assert!(lit.iter().all(|(x, y)| (0..font.width as i32).contains(x) && (0..font.height as i32).contains(y)), "{c:?} leaves its cell");
            }
        }
    }

    #[test]
    fn a_space_is_blank_and_what_is_missing_is_a_question_mark() {
        assert!(pixels(&NORMAL, " ").is_empty());
        assert_eq!(pixels(&NORMAL, "\u{20ac}"), pixels(&NORMAL, "?"));
        assert_eq!(pixels(&SMALL, "\u{1f600}"), pixels(&SMALL, "?"));
        // An accent changes the letter.
        assert_ne!(pixels(&NORMAL, "\u{e4}"), pixels(&NORMAL, "a"));
    }

    #[test]
    fn characters_follow_each_other_one_cell_apart() {
        let two = pixels(&NORMAL, "AA");
        let one = pixels(&NORMAL, "A");
        let moved: Vec<(i32, i32)> = one.iter().map(|(x, y)| (x + 8, *y)).collect();
        assert!(moved.iter().all(|pixel| two.contains(pixel)));
        assert_eq!(two.len(), 2 * one.len());
        assert_eq!(NORMAL.text_width("AA"), 16.0);
        assert_eq!(SMALL.text_width("\u{e4}\u{f6}\u{fc}"), 18.0);
    }

    #[test]
    fn a_run_of_pixels_is_one_rectangle() {
        // A capital I has bars across its top, so one rectangle there is wider than a pixel.
        let rectangles = NORMAL.rectangles(0.0, 0.0, "I");
        assert!(rectangles.iter().any(|rectangle| rectangle[2] > 1.0));
        assert!(rectangles.iter().all(|rectangle| rectangle[3] == 1.0));
    }

    #[test]
    fn a_place_between_pixels_is_rounded() {
        let at = NORMAL.rectangles(10.4, 20.6, "I");
        let whole = NORMAL.rectangles(10.0, 21.0, "I");
        assert_eq!(at, whole);
    }

    #[test]
    fn characters_in_a_width() {
        assert_eq!(SMALL.characters_in(296.0), 49);
        assert_eq!(NORMAL.characters_in(296.0), 37);
    }
}
