//! The keys the player chose in the game's own *Keyboard Settings*, from the game's memory
//! (`LOLG.DAT` 1.30, `docs/formats.md`, "The game's keys"). The tables' places are written
//! down here only.
//!
//! The port presses these keys for the controller and for the *Modern* layout. A command can be
//! left without one, only on a mouse button or on nothing: then `reach` gives it a key number
//! of the game's that no key has, on a scan code no keyboard sends.
//!
//! Addresses are the linked ones plus 0xff0000, where the program is loaded.

use super::bindings::Input;
use crate::cpu::Cpu;

/// The key number of each place in the menu, two for a command: a dword, -1 for none.
/// Linked 0x1a21dc.
const CHOSEN: u32 = 0x0119_21dc;
/// The places again, with their commands' numbers: a word, and a word that isn't used here.
/// Linked 0x18d8b8.
const PLACES: u32 = 0x0117_d8b8;
/// What each command does: eight bytes. Linked 0x18c08c.
const COMMANDS: u32 = 0x0117_c08c;
/// The same eight bytes for each key number, made anew from the places when the player leaves
/// the menu (listing 0x3c6a4). Linked 0x18bc94.
const PRESSED: u32 = 0x0117_bc94;
/// The pointer to the keyboard's record. Linked 0x19890d.
const KEYBOARD: u32 = 0x0118_890d;
/// In that record: the key number of each scan code, and the scan codes after 0xe0 with their
/// numbers. The game never finds the last of its 19 (listing 0x12280e).
const SCANS: u32 = 0x1c9;
const EXTENDED: u32 = 0x84;
const EXTENDED_NUMBERS: u32 = 0x97;
const EXTENDED_COUNT: usize = 18;

/// The menu's commands in its places' order, by the names `OPTIONS.INI` has for them.
const NAMES: [&str; 54] = [
    "Move Forward", "Move Backward", "Move Left", "Move Right", "Turn Left", "Turn Right", "Pitch Up", "Pitch Down", "Pitch Reset", "Facing Correction",
    "Speed", "Strafe", "Jump", "Crouch", "Use Weapon", "Cast Spell", "Open Inventory", "Open Sack", "Open Body", "Open Spells", "Scroll Bag Up", "Scroll Bag Down",
    "Spell Group 0", "Spell Group 1", "Spell Group 2", "Spell Group 3", "Spell Group 4", "Spell Group 5",
    "Spell Level 0", "Spell Level 1", "Spell Level 2", "Spell Level 3", "Spell Level 4",
    "Mouse Move", "Mouse Toggle", "Speed Toggle", "Mouse Look", "Mouse Look Toggle", "Switch Might/Exp Gauges", "Target Weapon", "Toggle Target Weapon", "Auto Save",
    "Use Bag Slot1", "Use Bag Slot2", "Use Bag Slot3", "Use Bag Slot4", "Use Bag Slot5", "Help Menu", "Skip Conversation", "Expand Viewport", "Shrink Viewport",
    "Touch Objects", "Use Mouse Item", "Equip Mouse Item",
];

/// The mouse buttons' key numbers, with SDL's numbers for them.
const BUTTONS: [(u8, u8); 3] = [(0x41, 1), (0x43, 2), (0x42, 3)];

/// Scan codes and key numbers nothing has. Not 0x60, 0x61 and 0x7a, which would be the
/// keyboard's own messages when let go, nor 0x64 to 0x66, which some keyboards have as F13 to
/// F15; and not number 0x7c, which the game looks for, nor 0x41 to 0x45 and 0x4a,
/// which are mouse events with a place on the screen: as a key, one of them leaves the game's
/// queue out of step, and it hears no key after it.
const SPARES: [(usize, u8); 10] = [
    (0x59, 0x46), (0x5a, 0x47), (0x5b, 0x48), (0x5c, 0x49), (0x5e, 0x4d), (0x5f, 0x4e), (0x62, 0x5e), (0x63, 0x6b), (0x67, 0x6d), (0x68, 0x6f),
];
/// A scan code the game does nothing with, for when even those have run out.
const NO_KEY: usize = 0;
/// Rooms, scenes and films don't ask `PRESSED`, but compare a key with this command's places
/// (listing 0xb533c, 0x965f9, 0xd9d7f), so its spare number has to be in one. The game's menu
/// shows it as an empty place, and `OPTIONS.INI` gets it as one: it has no name.
const COMPARED: &str = "Skip Conversation";
const NOTHING: u32 = u32::MAX;

/// What the game has in its memory, as it is there.
struct Tables {
    chosen: [u32; 2 * NAMES.len()],
    scans: [u8; 128],
    extended: [(u8, u8); EXTENDED_COUNT],
}

impl Tables {
    fn read(cpu: &Cpu) -> Option<Tables> {
        let keyboard = cpu.r32(KEYBOARD);
        if keyboard == 0 {
            return None;
        }
        let extended = |place: usize| (cpu.r8(keyboard + EXTENDED + place as u32), cpu.r8(keyboard + EXTENDED_NUMBERS + place as u32));
        Some(Tables {
            chosen: std::array::from_fn(|place| cpu.r32(CHOSEN + 4 * place as u32)),
            scans: std::array::from_fn(|scan| cpu.r8(keyboard + SCANS + scan as u32)),
            extended: std::array::from_fn(extended),
        })
    }

    /// The key or mouse button with a key number: its code as `pc::key` takes it.
    fn input(&self, number: u8) -> Option<Input> {
        if let Some((_, button)) = BUTTONS.iter().find(|(named, _)| *named == number) {
            return Some(Input::Button(*button));
        }
        // From 0x59 on no keyboard has a key, but the port may have put its own there.
        let plain = (1..0x59).filter(|scan| !SPARES.iter().any(|(spare, _)| spare == scan)).find(|scan| self.scans[*scan] == number);
        let after_e0 = || self.extended.iter().find(|(_, named)| *named == number).map(|(scan, _)| 0x80 | *scan as usize);
        plain.or_else(after_e0).map(Input::Key)
    }

    /// `None` while the game hasn't read its options yet.
    fn keys(&self) -> Option<GameKeys> {
        if self.chosen.iter().all(|number| *number == 0) {
            return None;
        }
        let input = |number: &u32| (*number as i32 > 0).then(|| self.input(*number as u8))?;
        Some(GameKeys { inputs: self.chosen.chunks(2).map(|places| places.iter().filter_map(input).collect()).collect() })
    }
}

/// Every command's keys and mouse buttons, in the order of `NAMES`.
pub struct GameKeys {
    inputs: Vec<Vec<Input>>,
}

impl GameKeys {
    pub fn all(&self) -> impl Iterator<Item = (&'static str, &[Input])> {
        NAMES.into_iter().zip(self.inputs.iter().map(Vec::as_slice))
    }

    /// A command's keys, without its mouse buttons.
    pub fn keys_of(&self, name: &str) -> Vec<usize> {
        let inputs = self.all().find(|(named, _)| *named == name).map_or(&[][..], |(_, inputs)| inputs);
        inputs.iter().filter_map(|input| if let Input::Key(key) = input { Some(*key) } else { None }).collect()
    }

    /// The command an input has in the game.
    pub fn used_for(&self, input: Input) -> Option<&'static str> {
        self.all().find(|(_, inputs)| inputs.contains(&input)).map(|(name, _)| name)
    }

    /// The key to press for each of these commands: the player's own, or else one of `SPARES`,
    /// with its key number.
    fn assign<const COUNT: usize>(&self, names: [&str; COUNT]) -> [(usize, Option<u8>); COUNT] {
        let mut spares = SPARES.iter();
        names.map(|name| match self.keys_of(name).first() {
            Some(key) => (*key, None),
            None => spares.next().map_or((NO_KEY, None), |(code, number)| (*code, Some(*number))),
        })
    }
}

pub fn read(cpu: &Cpu) -> Option<GameKeys> {
    Tables::read(cpu)?.keys()
}

/// The key to press for each of these commands. The game learns the ones it has none for, until
/// the player changes keys in its menu.
pub fn reach<const COUNT: usize>(cpu: &mut Cpu, keys: &GameKeys, names: [&str; COUNT]) -> [usize; COUNT] {
    let assigned = keys.assign(names);
    let keyboard = cpu.r32(KEYBOARD);
    for (name, (code, number)) in names.iter().zip(assigned) {
        let Some(row) = row_of(name) else { continue };
        if *name == COMPARED {
            let place = |place: usize| CHOSEN + 8 * row as u32 + 4 * place as u32;
            let now = [cpu.r32(place(0)), cpu.r32(place(1))];
            for (at, value) in with_spare(now, number).into_iter().enumerate() {
                cpu.w32(place(at), value);
            }
        }
        let Some(number) = number else { continue };
        let command = cpu.r16(PLACES + 8 * row as u32) as u32;
        for part in [0, 4] {
            let does = cpu.r32(COMMANDS + 8 * command + part);
            cpu.w32(PRESSED + 8 * number as u32 + part, does);
        }
        cpu.w8(keyboard + SCANS + code as u32, number);
    }
    assigned.map(|(code, _)| code)
}

/// A command's two places with a spare number in an empty one, or without any if it needs none.
fn with_spare(places: [u32; 2], spare: Option<u8>) -> [u32; 2] {
    let mut places = places.map(|number| if SPARES.iter().any(|(_, spare)| *spare as u32 == number) { NOTHING } else { number });
    if let (Some(spare), Some(empty)) = (spare, places.iter_mut().rev().find(|number| **number == NOTHING)) {
        *empty = spare as u32;
    }
    places
}

fn row_of(name: &str) -> Option<usize> {
    NAMES.iter().position(|named| *named == name)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Key numbers of mouse events, which have a place on the screen after them in the game's
    /// queue: it takes two entries more for 0x41 to 0x45 (listing 0x121d17) and puts two more in
    /// for 0x4a (0x122416). As a key, one of them leaves the queue out of step, and the game
    /// hears no other key after it.
    const WITH_A_PLACE: [u8; 6] = [0x41, 0x42, 0x43, 0x44, 0x45, 0x4a];

    /// Keys as somebody chose them: for each command its two places, in the game's numbers of a
    /// made-up keyboard, whose key numbers are its scan codes and whose arrow up is 0x73.
    pub fn chosen(places: &[(&str, [i32; 2])]) -> GameKeys {
        let mut tables = Tables { chosen: [u32::MAX; 2 * NAMES.len()], scans: std::array::from_fn(|scan| if scan < 0x41 { scan as u8 } else { 0x7f }), extended: [(0, 0); EXTENDED_COUNT] };
        tables.extended[3] = (0x48, 0x73);
        for (name, numbers) in places {
            let row = row_of(name).unwrap_or_else(|| panic!("{name}"));
            tables.chosen[2 * row..2 * row + 2].copy_from_slice(&numbers.map(|number| number as u32));
        }
        tables.keys().unwrap()
    }

    #[test]
    fn keys_and_mouse_buttons_are_told_apart() {
        let keys = chosen(&[("Move Forward", [0x73, 0x11]), ("Use Weapon", [0x41, -1]), ("Cast Spell", [0x42, 0x1f]), ("Crouch", [-1, 0x2e])]);
        assert_eq!(keys.keys_of("Move Forward"), [0xc8, 0x11]);
        assert!(keys.keys_of("Use Weapon").is_empty() && keys.keys_of("Jump").is_empty());
        assert_eq!((keys.keys_of("Cast Spell"), keys.keys_of("Crouch")), (vec![0x1f], vec![0x2e]));
        assert_eq!(keys.used_for(Input::Button(1)), Some("Use Weapon"));
        assert_eq!(keys.used_for(Input::Key(0x1f)), Some("Cast Spell"));
        assert_eq!(keys.used_for(Input::Key(0x20)), None);
    }

    #[test]
    fn a_command_without_a_key_gets_one_no_keyboard_has() {
        // Attack only on the left mouse button, and jump on nothing at all.
        let keys = chosen(&[("Use Weapon", [0x41, -1]), ("Cast Spell", [0x1f, -1])]);
        let assigned = keys.assign(["Use Weapon", "Cast Spell", "Jump"]);
        assert_eq!(assigned, [(SPARES[0].0, Some(SPARES[0].1)), (0x1f, None), (SPARES[1].0, Some(SPARES[1].1))]);
        // More than there are: the rest press nothing.
        let many = keys.assign(["Jump"; SPARES.len() + 1]);
        assert_eq!(many[SPARES.len()], (NO_KEY, None));
    }

    #[test]
    fn a_spare_takes_an_empty_place_and_leaves_it_again() {
        let (first, second) = (SPARES[0].1, SPARES[1].1);
        assert_eq!(with_spare([0x41, NOTHING], Some(first)), [0x41, first as u32]);
        assert_eq!(with_spare([NOTHING, 0x42], Some(first)), [first as u32, 0x42]);
        // Another one than last time, and none any more once the player chose a key.
        assert_eq!(with_spare([0x41, first as u32], Some(second)), [0x41, second as u32]);
        assert_eq!(with_spare([0x25, first as u32], None), [0x25, NOTHING]);
        // Two mouse buttons: the player's own choices stay.
        assert_eq!(with_spare([0x41, 0x42], Some(first)), [0x41, 0x42]);
    }

    #[test]
    fn the_spares_are_nobodys() {
        for (index, (code, number)) in SPARES.iter().enumerate() {
            assert!(!SPARES[..index].iter().any(|(other, named)| other == code || named == number), "{code:x}");
            assert!(!BUTTONS.iter().any(|(button, _)| button == number) && *number < 0x7c, "{number:x}");
            assert!(!WITH_A_PLACE.contains(number), "{number:x}");
            // The keyboard's own messages: 0xe0, 0xe1 and 0xfa, when the key is let go.
            assert!(![0xe0, 0xe1, 0xfa].contains(&(code | 0x80)) && *code < 0x80, "{code:x}");
        }
    }

    #[test]
    fn a_key_the_port_put_in_is_not_taken_for_the_players() {
        let mut tables = Tables { chosen: [u32::MAX; 2 * NAMES.len()], scans: [0x7f; 128], extended: [(0, 0); EXTENDED_COUNT] };
        for (code, number) in SPARES {
            tables.scans[code] = number;
        }
        assert!(SPARES.iter().all(|(_, number)| tables.input(*number).is_none()));
    }

    #[test]
    fn before_the_options_are_read_nothing_is_known() {
        let tables = Tables { chosen: [0; 2 * NAMES.len()], scans: [0; 128], extended: [(0, 0); EXTENDED_COUNT] };
        assert!(tables.keys().is_none());
    }
}
