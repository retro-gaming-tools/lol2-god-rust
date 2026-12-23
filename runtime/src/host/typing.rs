//! Letters typed into the game, such as a save's name, by the player's own keyboard layout.
//!
//! The game reads the places of the keys and turns them into letters with a table of its
//! own. It has four (English, Japanese, French and German) and takes the one of its
//! language, so the English version gave a German keyboard's Z for Y (user, 2026-12-22).
//! `mods/typing.rs` asks here for the letter instead: what the key gives in the layout the
//! system uses. A key whose letter the game's font hasn't got keeps the game's own.
//!
//! Only typed letters go this way. The keys that play the game stay where they are.

use std::sync::Mutex;

/// What the game's key codes carry above the key's number. Shift is already turned round
/// for a letter while Caps Lock is on, and Alt is either Alt key.
const SHIFT: u32 = 0x100;
const CTRL: u32 = 0x200;
const ALT: u32 = 0x400;
const RELEASED: u32 = 0x800;
/// Not a key: the game gives no letter for it.
const NO_KEY: u32 = 0x8000;

/// SDL's modifiers (`SDL_KMOD_LSHIFT`, `SDL_KMOD_MODE`, which is AltGr).
const MOD_SHIFT: u16 = 0x0001;
const MOD_ALT_GR: u16 = 0x4000;

/// The key at each of the game's key numbers, by its letter on an American keyboard (the
/// game's English table, linked 0x199165). 0x2d is the key right of the left Shift.
const PLACES: &[u8; 62] = b"\0`1234567890-=\0\x08\tqwertyuiop[]\\\0asdfghjkl;'\0\r\0<zxcvbnm,./\0\0\0\0\0 ";

/// The letters beyond ASCII that the game's French and German tables have, with the codes
/// its font shows them by: code page 437, and some places of the game's own.
const ACCENTED: [(char, u8); 20] = [
    ('ü', 0x81), ('é', 0x82), ('ä', 0x84), ('à', 0x85), ('ç', 0x80), ('è', 0x8a), ('Ä', 0x8e), ('ö', 0x94), ('ù', 0x97), ('Ö', 0x99),
    ('Ü', 0x9a), ('£', 0x9c), ('ß', 0xb1), ('µ', 0xb2), ('´', 0xb3), ('§', 0xb4), ('°', 0xb5), ('¨', 0xb6), ('²', 0xb8), ('μ', 0xb2),
];

/// The SDL scancode of the key with this number, when it gives a letter.
fn scancode(number: u32) -> Option<u32> {
    Some(match *PLACES.get(number as usize)? {
        letter @ b'a'..=b'z' => (letter - b'a') as u32 + 4,
        digit @ b'1'..=b'9' => (digit - b'1') as u32 + 30,
        b'0' => 39,
        b'-' => 45,
        b'=' => 46,
        b'[' => 47,
        b']' => 48,
        b'\\' => 49,
        b';' => 51,
        b'\'' => 52,
        b'`' => 53,
        b',' => 54,
        b'.' => 55,
        b'/' => 56,
        b'<' => 100,
        _ => return None,
    })
}

fn game_letter(letter: char) -> Option<u8> {
    match letter {
        '!'..='~' => Some(letter as u8),
        _ => ACCENTED.iter().find(|(known, _)| *known == letter).map(|(_, code)| *code),
    }
}

/// The letter of a key code of the game's, where `layout` tells the character of an SDL
/// scancode with SDL's modifiers. None leaves it to the game.
fn letter_in(key: u32, layout: impl Fn(u32, u16) -> Option<char>) -> Option<u8> {
    if key & (RELEASED | NO_KEY) != 0 || key & (CTRL | ALT) == CTRL {
        return None;
    }
    let shift = if key & SHIFT != 0 { MOD_SHIFT } else { 0 };
    let alt_gr = if key & ALT != 0 { MOD_ALT_GR } else { 0 };
    game_letter(layout(scancode(key & 0xff)?, shift | alt_gr)?)
}

/// The letter the player's keyboard gives for a key code of the game's.
pub fn letter(key: u32) -> Option<u8> {
    let scripted = *SCRIPTED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(table) = scripted {
        return letter_in(key, |scancode, modifiers| from_table(table, scancode, modifiers));
    }
    letter_in(key, system_layout)
}

fn system_layout(scancode: u32, modifiers: u16) -> Option<char> {
    let library = crate::sys::open_sdl();
    if library.is_null() {
        return None;
    }
    let key: unsafe extern "C" fn(u32, u16, bool) -> u32 = unsafe { crate::host::video::symbol(library, "SDL_GetKeyFromScancode") };
    char::from_u32(unsafe { key(scancode, modifiers, false) })
}

/// A layout for test runs, whose window has no keyboard: the letters at `PLACES`, plain and
/// with Shift.
type Table = [&'static str; 2];
const GERMAN: Table = [
    "\0^1234567890ß´\0\0\0qwertzuiopü+#\0asdfghjklöä\0\0\0<yxcvbnm,.-\0\0\0\0\0 ",
    "\0°!\"§$%&/()=?`\0\0\0QWERTZUIOPÜ*'\0ASDFGHJKLÖÄ\0\0\0>YXCVBNM;:_\0\0\0\0\0 ",
];
static SCRIPTED: Mutex<Option<&'static Table>> = Mutex::new(None);

fn from_table(table: &Table, wanted: u32, modifiers: u16) -> Option<char> {
    let number = (0..PLACES.len() as u32).find(|number| scancode(*number) == Some(wanted))?;
    match modifiers {
        0 => table[0].chars().nth(number as usize),
        MOD_SHIFT => table[1].chars().nth(number as usize),
        _ => None,
    }
}

/// The script step `layout:german`: the keys that follow are those of a German keyboard.
pub fn script_layout(name: &str) {
    let table = (name == "german").then_some(&GERMAN);
    println!("keyboard layout: {}", if table.is_some() { "German" } else { "the system's" });
    *SCRIPTED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = table;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's number of the key with this letter on an American keyboard.
    fn number(place: u8) -> u32 {
        PLACES.iter().position(|known| *known == place).unwrap() as u32
    }

    fn german(key: u32) -> Option<u8> {
        letter_in(key, |scancode, modifiers| from_table(&GERMAN, scancode, modifiers))
    }

    #[test]
    fn a_german_keyboard_types_its_own_letters_into_a_name() {
        assert_eq!(german(number(b'y')), Some(b'z'));
        assert_eq!(german(number(b'z')), Some(b'y'));
        assert_eq!(german(number(b'y') | SHIFT), Some(b'Z'));
        assert_eq!(german(number(b'/')), Some(b'-'));
        assert_eq!(german(number(b'/') | SHIFT), Some(b'_'));
        assert_eq!(german(number(b'7') | SHIFT), Some(b'/'));
        assert_eq!(german(number(b'q')), Some(b'q'));
        // As in the game's own German table.
        assert_eq!([b';', b'\'', b'[', b'-'].map(|place| german(number(place))), [Some(0x94), Some(0x84), Some(0x81), Some(0xb1)]);
        assert_eq!([b';', b'\'', b'['].map(|place| german(number(place) | SHIFT)), [Some(0x99), Some(0x8e), Some(0x9a)]);
    }

    #[test]
    fn keys_without_a_letter_are_left_to_the_game() {
        // Enter, Backspace, Space, a key let go, Ctrl with a letter, no key at all, and numbers past the
        // letters (the arrows, the keypad and the function keys).
        for key in [0x2b, 0x0f, 0x3d, number(b'a') | RELEASED, number(b'a') | CTRL, number(b'a') | NO_KEY, 0x41, 0x53, 0x6e, 0x70] {
            assert_eq!(german(key), None, "{key:#x}");
        }
    }

    #[test]
    fn a_letter_the_game_has_not_got_keeps_the_games_own() {
        assert_eq!(letter_in(number(b'q'), |_, _| Some('й')), None);
        assert_eq!(letter_in(number(b'q'), |_, _| Some('\0')), None);
        assert_eq!(letter_in(number(b'q'), |_, _| None), None);
    }

    #[test]
    fn alt_gr_reaches_the_layout_also_when_it_comes_as_ctrl_and_alt() {
        let layout = |_: u32, modifiers: u16| (modifiers == MOD_ALT_GR).then_some('@');
        assert_eq!(letter_in(number(b'q') | ALT, layout), Some(b'@'));
        assert_eq!(letter_in(number(b'q') | ALT | CTRL, layout), Some(b'@'));
    }

    #[test]
    fn every_letter_key_has_its_own_scancode() {
        let mut all: Vec<u32> = (0..PLACES.len() as u32).filter_map(scancode).collect();
        assert_eq!(all.len(), 48);
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 48);
        for table in GERMAN {
            assert_eq!(table.chars().count(), PLACES.len());
        }
    }
}
