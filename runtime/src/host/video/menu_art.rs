//! The look of the game's menus for the boxes the port draws (user,
//! 2026-11-29: "the warning should look like the art style of extreme assault
//! menus"): the main menu's green screen in its metal frame, cut from
//! `DATA/MENU/GFX/MENU.DAT` and fitted to the box, with the heading in
//! `HEADFONT.DAT`, text and the other answers in `FONTDARK.DAT` and the chosen
//! answer in `FONT.DAT`. Everything is read from the player's game files
//! when a box opens; nothing of the game is in the port.
//!
//! The formats are in the port's `docs/formats.md` (Menu files): `.DAT`
//! images are uncompressed true-colour TGAs with magenta as the transparent
//! key, and a font is one row of 256 equal cells in character order, indexed
//! by the game's 8-bit text (code page 437).

/// An ARGB picture.
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Image {
    fn at(&self, x: usize, y: usize) -> u32 {
        self.pixels[y * self.width + x]
    }
}

const TRANSPARENT: u32 = 0;
const MAGENTA: u32 = 0xffff_00ff;

/// A TGA of type 2, 16 bits (x1R5G5B5) or 24 bits (BGR), as the menus have.
pub fn decode_tga(data: &[u8]) -> Option<Image> {
    if data.len() < 18 || data[2] != 2 {
        return None;
    }
    let width = u16::from_le_bytes([data[12], data[13]]) as usize;
    let height = u16::from_le_bytes([data[14], data[15]]) as usize;
    let (depth, top_first) = (data[16], data[17] & 0x20 != 0);
    let bytes = match depth {
        16 => 2,
        24 => 3,
        _ => return None,
    };
    let start = 18 + data[0] as usize;
    let pixels_in = data.get(start..start + width * height * bytes)?;
    let mut pixels = vec![0u32; width * height];
    for (index, raw) in pixels_in.chunks_exact(bytes).enumerate() {
        let (r, g, b) = if bytes == 2 {
            let value = u16::from_le_bytes([raw[0], raw[1]]) as u32;
            let five = |shift: u32| ((value >> shift) & 31) * 255 / 31;
            (five(10), five(5), five(0))
        } else {
            (raw[2] as u32, raw[1] as u32, raw[0] as u32)
        };
        let colour = 0xff00_0000 | r << 16 | g << 8 | b;
        let (x, row) = (index % width, index / width);
        let y = if top_first { row } else { height - 1 - row };
        pixels[y * width + x] = if colour == MAGENTA { TRANSPARENT } else { colour };
    }
    Some(Image { width, height, pixels })
}

/// One of the menus' fonts.
pub struct Font {
    sheet: Image,
    cell: usize,
    /// Added to the cell width for each character's advance.
    spacing: i32,
}

impl Font {
    pub fn new(sheet: Image, spacing: i32) -> Option<Font> {
        let cell = sheet.width / 256;
        (cell > 0).then_some(Font { sheet, cell, spacing })
    }

    fn advance(&self) -> i32 {
        self.cell as i32 + self.spacing
    }

    pub fn height(&self) -> usize {
        self.sheet.height
    }

    pub fn width(&self, text: &str) -> i32 {
        let count = text.chars().count() as i32;
        if count == 0 { 0 } else { count * self.advance() - self.spacing }
    }

    /// Draws the text with its left edge at `x` and its top at `y`.
    fn draw(&self, target: &mut Image, x: i32, y: i32, text: &str) {
        for (index, character) in text.chars().enumerate() {
            let code = code_page_437(character) as usize;
            let left = x + index as i32 * self.advance();
            for row in 0..self.sheet.height {
                for column in 0..self.cell {
                    let colour = self.sheet.at(code * self.cell + column, row);
                    if colour == TRANSPARENT {
                        continue;
                    }
                    let (tx, ty) = (left + column as i32, y + row as i32);
                    if tx >= 0 && ty >= 0 && (tx as usize) < target.width && (ty as usize) < target.height {
                        target.pixels[ty as usize * target.width + tx as usize] = colour;
                    }
                }
            }
        }
    }
}

/// The game's text is code page 437, as `GFX.CHR` shows (`HAUPTMEN\x9a`).
fn code_page_437(character: char) -> u8 {
    match character {
        'ü' => 0x81,
        'ä' => 0x84,
        'Ä' => 0x8e,
        'ö' => 0x94,
        'Ö' => 0x99,
        'Ü' => 0x9a,
        'ß' => 0xe1,
        ' '..='~' => character as u8,
        _ => b'?',
    }
}

/// What a box is drawn with.
pub struct MenuArt {
    pub screen: Image,
    pub heading: Font,
    pub text: Font,
    pub chosen: Font,
}

/// Where the main menu's screen is in `MENU.DAT`, and its frame's width.
const SCREEN: [usize; 4] = [106, 0, 534, 480];
const FRAME: usize = 26;
/// How far into `SCREEN` the console beside it reaches.
const CONSOLE: usize = 60;

impl MenuArt {
    /// Reads the art through `read`, which gets a name such as `MENU.DAT`
    /// in `DATA/MENU/GFX` and returns its bytes.
    pub fn load(read: impl Fn(&str) -> Option<Vec<u8>>) -> Option<MenuArt> {
        let image = |name: &str| read(name).and_then(|data| decode_tga(&data));
        let screen = image("MENU.DAT")?;
        if screen.width < SCREEN[0] + SCREEN[2] || screen.height < SCREEN[1] + SCREEN[3] {
            return None;
        }
        Some(MenuArt {
            screen,
            heading: Font::new(image("HEADFONT.DAT")?, 0)?,
            text: Font::new(image("FONTDARK.DAT")?, -1)?,
            chosen: Font::new(image("FONT.DAT")?, -1)?,
        })
    }

    /// The main menu's screen and frame, fitted to `width` by `height`: the
    /// frame's corners as they are, its sides and the picture stretched.
    pub fn panel(&self, width: usize, height: usize) -> Image {
        let [sx, sy, sw, sh] = SCREEN;
        let map = |at: usize, size: usize, source: usize| -> usize {
            if at < FRAME {
                at
            } else if at >= size - FRAME {
                source - (size - at)
            } else {
                FRAME + (at - FRAME) * (source - 2 * FRAME) / (size - 2 * FRAME).max(1)
            }
        };
        // The screen's left edge touches the console beside it, which also
        // reaches over the bottom of the frame, so the left side is the right
        // one mirrored and the middle starts right of the console.
        let column = |x: usize| {
            if x < FRAME {
                sw - 1 - x
            } else if x >= width - FRAME {
                sw - (width - x)
            } else {
                CONSOLE + (x - FRAME) * (sw - FRAME - CONSOLE) / (width - 2 * FRAME).max(1)
            }
        };
        let mut pixels = vec![0u32; width * height];
        for y in 0..height {
            for x in 0..width {
                pixels[y * width + x] = self.screen.at(sx + column(x), sy + map(y, height, sh));
            }
        }
        Image { width, height, pixels }
    }
}

/// A box: its picture, where it goes and where its answers are, in the
/// game's 640x480.
pub struct Drawn {
    pub image: Image,
    pub place: [f32; 4],
    pub buttons: [[f32; 4]; 2],
}

const WIDTH: usize = 460;
const PADDING: usize = FRAME + 14;
const GAP: usize = 12;
const BUTTON_PAD: usize = 6;

/// Lays out and draws a box. With an empty `labels[1]` it's a message with
/// one answer. `selected` is the answer drawn as chosen.
pub fn draw(art: &MenuArt, title: &str, text: &str, labels: [&str; 2], selected: usize) -> Drawn {
    let columns = ((WIDTH - 2 * PADDING) as i32 / art.text.advance()).max(1) as usize;
    let lines = super::dialog::wrap(text, columns);
    let line = art.text.height() + 3;
    let height = PADDING + art.heading.height() + GAP * 2 + lines.len() * line + GAP + art.chosen.height() + 2 * BUTTON_PAD + PADDING;
    let mut image = art.panel(WIDTH, height);
    let centre = WIDTH as i32 / 2;
    let title = title.to_uppercase();
    art.heading.draw(&mut image, centre - art.heading.width(&title) / 2, PADDING as i32, &title);
    let mut y = PADDING + art.heading.height() + GAP * 2;
    for text_line in &lines {
        art.text.draw(&mut image, PADDING as i32, y as i32, text_line);
        y += line;
    }
    y += GAP;
    let single = labels[1].is_empty();
    let left = ((640 - WIDTH) / 2) as f32;
    let top = ((480 - height.min(480)) / 2) as f32;
    let mut buttons = [[0.0f32; 4]; 2];
    for (index, label) in labels.iter().enumerate() {
        if label.is_empty() {
            continue;
        }
        let font = if index == selected { &art.chosen } else { &art.text };
        let width = font.width(label);
        let middle = if single { centre } else if index == 0 { WIDTH as i32 / 4 + 20 } else { WIDTH as i32 * 3 / 4 - 20 };
        font.draw(&mut image, middle - width / 2, (y + BUTTON_PAD) as i32, label);
        let box_width = (width + 2 * 3 * BUTTON_PAD as i32).max(120) as f32;
        buttons[index] = [left + middle as f32 - box_width / 2.0, top + y as f32, box_width, (art.chosen.height() + 2 * BUTTON_PAD) as f32];
    }
    Drawn { image, place: [left, top, WIDTH as f32, height as f32], buttons }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up TGA: 16 bits, top row first.
    fn tga(width: usize, height: usize, colour: impl Fn(usize, usize) -> u16) -> Vec<u8> {
        let mut data = vec![0u8; 18];
        data[2] = 2;
        data[12..14].copy_from_slice(&(width as u16).to_le_bytes());
        data[14..16].copy_from_slice(&(height as u16).to_le_bytes());
        data[16] = 16;
        data[17] = 0x20;
        for y in 0..height {
            for x in 0..width {
                data.extend_from_slice(&colour(x, y).to_le_bytes());
            }
        }
        data
    }

    const WHITE: u16 = 0x7fff;
    const MAGENTA_16: u16 = 0x7c1f;

    fn art() -> MenuArt {
        let read = |name: &str| -> Option<Vec<u8>> {
            Some(match name {
                "MENU.DAT" => tga(640, 480, |x, _| if x < 300 { 0x001f } else { 0x03e0 }),
                // Cells 4 wide; each character's first column inked.
                _ => tga(256 * 4, 6, |x, _| if x % 4 == 0 { WHITE } else { MAGENTA_16 }),
            })
        };
        MenuArt::load(read).expect("made-up art loads")
    }

    #[test]
    fn magenta_is_transparent_and_rows_follow_the_descriptor() {
        let mut data = tga(2, 2, |x, y| if (x, y) == (0, 0) { MAGENTA_16 } else { WHITE });
        let image = decode_tga(&data).unwrap();
        assert_eq!(image.at(0, 0), TRANSPARENT);
        assert_eq!(image.at(1, 0), 0xffff_ffff);
        data[17] = 0;
        assert_eq!(decode_tga(&data).unwrap().at(0, 1), TRANSPARENT);
        assert!(decode_tga(&data[..20]).is_none());
    }

    #[test]
    fn the_panel_keeps_the_frame_corners() {
        let art = art();
        let panel = art.panel(200, 100);
        assert_eq!(panel.at(0, 0), art.screen.at(SCREEN[0] + SCREEN[2] - 1, 0));
        assert_eq!(panel.at(199, 99), art.screen.at(SCREEN[0] + SCREEN[2] - 1, SCREEN[3] - 1));
    }

    #[test]
    fn a_message_has_one_answer_in_the_middle_of_the_box() {
        let drawn = draw(&art(), "Controller", "The controls are the disc's again.", ["OK", ""], 0);
        let [x, y, w, h] = drawn.place;
        assert!(x >= 0.0 && y >= 0.0 && x + w <= 640.0 && y + h <= 480.0);
        let ok = drawn.buttons[0];
        assert_eq!(ok[0] + ok[2] / 2.0, x + w / 2.0);
        assert!(ok[1] + ok[3] <= y + h);
        assert_eq!(drawn.buttons[1][2], 0.0);
    }

    #[test]
    fn german_letters_use_the_games_code_page() {
        assert_eq!(code_page_437('Ü'), 0x9a);
        assert_eq!(code_page_437('ß'), 0xe1);
        assert_eq!(code_page_437('A'), b'A');
        assert_eq!(code_page_437('€'), b'?');
    }
}
