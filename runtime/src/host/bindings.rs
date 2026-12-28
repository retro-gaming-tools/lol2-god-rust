//! Which keys and mouse buttons the player gave to a list of actions: two places for each, as
//! the game's own keyboard menu has. An input stands for one action only. The choices are kept
//! in the settings file as `PREFIX.ACTION.1=W`, by the game's English names of the keys, which
//! mean a place on the keyboard whatever its layout.
//!
//! Nothing here knows what the actions do: this is meant to be shared once another port gets a
//! menu for its controls (user, 2026-12-28).

use super::dinput;
use std::sync::Mutex;

/// What the player uses: a key as its DirectInput code (`pc::key`), or a mouse button in SDL's
/// numbers.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Input {
    Key(usize),
    Button(u8),
    WheelUp,
    WheelDown,
}

const KEY_NAMES: [(&str, usize); 45] = [
    ("UP", 0xc8), ("DOWN", 0xd0), ("LEFT", 0xcb), ("RIGHT", 0xcd), ("HOME", 0xc7), ("END", 0xcf), ("PGUP", 0xc9), ("PGDN", 0xd1), ("INS", 0xd2), ("DEL", 0xd3),
    ("*UP", 0x48), ("*DOWN", 0x50), ("*LEFT", 0x4b), ("*RIGHT", 0x4d), ("*HOME", 0x47), ("*END", 0x4f), ("*PGUP", 0x49), ("*PGDN", 0x51), ("*INS", 0x52), ("*DEL", 0x53),
    ("*5", 0x4c), ("*ENTER", 0x9c), ("L SHFT", 0x2a), ("R SHFT", 0x36), ("L CTRL", 0x1d), ("R CTRL", 0x9d), ("L ALT", 0x38), ("R ALT", 0xb8), ("SPACE", 0x39), ("ENTER", 0x1c),
    ("TAB", 0x0f), ("F11", 0x57), ("F12", 0x58), ("-", 0x0c), ("=", 0x0d), ("[", 0x1a), ("]", 0x1b), (";", 0x27), ("'", 0x28), ("`", 0x29),
    ("\\", 0x2b), (",", 0x33), (".", 0x34), ("/", 0x35), ("F10", 0x44),
];
const BUTTON_NAMES: [(&str, u8); 3] = [("LMOUSE", 1), ("MMOUSE", 2), ("RMOUSE", 3)];

/// The code of a key by the game's English name for it. A star is the numeric keypad.
pub fn key_code(name: &str) -> Option<usize> {
    if let Some((_, code)) = KEY_NAMES.iter().find(|(named, _)| *named == name) {
        return Some(*code);
    }
    if let [letter] = name.as_bytes() {
        return dinput::code_of_virtual_key(*letter as u32).filter(|_| letter.is_ascii_uppercase() || letter.is_ascii_digit());
    }
    let number: usize = name.strip_prefix('F')?.parse().ok()?;
    (1..=9).contains(&number).then_some(0x3a + number)
}

/// The name of a key: the game's, or for a key it has no name for, its code.
fn key_name(code: usize) -> String {
    if let Some((name, _)) = KEY_NAMES.iter().find(|(_, named)| *named == code) {
        return name.to_string();
    }
    if (0x3b..=0x43).contains(&code) {
        return format!("F{}", code - 0x3a);
    }
    let plain = (b'A'..=b'Z').chain(b'0'..=b'9').find(|letter| dinput::code_of_virtual_key(*letter as u32) == Some(code));
    plain.map_or_else(|| format!("KEY {code:02X}"), |letter| (letter as char).to_string())
}

impl Input {
    /// As it's saved.
    pub fn name(self) -> String {
        match self {
            Input::Key(code) => key_name(code),
            Input::Button(button) => BUTTON_NAMES.iter().find(|(_, number)| *number == button).map_or_else(|| format!("MOUSE {button}"), |(name, _)| name.to_string()),
            Input::WheelUp => "WHEEL UP".to_string(),
            Input::WheelDown => "WHEEL DOWN".to_string(),
        }
    }

    fn from_name(name: &str) -> Option<Input> {
        if let Some((_, button)) = BUTTON_NAMES.iter().find(|(named, _)| *named == name) {
            return Some(Input::Button(*button));
        }
        match name {
            "WHEEL UP" => return Some(Input::WheelUp),
            "WHEEL DOWN" => return Some(Input::WheelDown),
            _ => {}
        }
        if let Some(button) = name.strip_prefix("MOUSE ") {
            return button.parse().ok().filter(|button| (1..=31).contains(button)).map(Input::Button);
        }
        if let Some(code) = name.strip_prefix("KEY ") {
            return usize::from_str_radix(code, 16).ok().filter(|code| (1..=0xff).contains(code)).map(Input::Key);
        }
        key_code(name).map(Input::Key)
    }

    /// As it's shown: a key that types a character by what it types on the player's keyboard.
    pub fn shown(self) -> String {
        if let Input::Key(code) = self {
            if let Some(typed) = typed(code) {
                return typed.to_uppercase().collect();
            }
        }
        self.name()
    }
}

/// The character a key types with the player's layout, without Shift.
fn typed(code: usize) -> Option<char> {
    let scancode = (4..=231).find(|scancode| dinput::code_of_scancode(*scancode) == Some(code))?;
    unsafe {
        let library = crate::sys::open_sdl();
        if library.is_null() {
            return None;
        }
        let key_of: unsafe extern "C" fn(u32, u16, bool) -> u32 = super::video::symbol(library, "SDL_GetKeyFromScancode");
        char::from_u32(key_of(scancode, 0, false)).filter(|typed| !typed.is_control() && !typed.is_whitespace())
    }
}

/// How many inputs an action can have.
pub const PLACES: usize = 2;
pub type Inputs = [Option<Input>; PLACES];

pub struct Action {
    /// As it's saved.
    pub name: &'static str,
    /// As it's shown.
    pub label: &'static str,
    pub usual: Inputs,
}

pub struct Bindings {
    prefix: &'static str,
    actions: &'static [Action],
    /// Empty until something is read or chosen.
    chosen: Mutex<Vec<Inputs>>,
}

impl Bindings {
    pub const fn new(prefix: &'static str, actions: &'static [Action]) -> Bindings {
        Bindings { prefix, actions, chosen: Mutex::new(Vec::new()) }
    }

    pub fn actions(&self) -> &'static [Action] {
        self.actions
    }

    pub fn all(&self) -> Vec<Inputs> {
        let chosen = self.chosen.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if chosen.is_empty() { self.actions.iter().map(|action| action.usual).collect() } else { chosen.clone() }
    }

    fn store(&self, all: Vec<Inputs>) {
        *self.chosen.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = all;
    }

    /// The action an input stands for.
    pub fn find(&self, input: Input) -> Option<usize> {
        self.all().iter().position(|inputs| inputs.contains(&Some(input)))
    }

    /// Gives an action's place an input, or none. An input that was at another place leaves
    /// this place's old one there, so nothing gets lost: the action it was exchanged with.
    pub fn set(&self, action: usize, place: usize, input: Option<Input>) -> Option<usize> {
        let mut all = self.all();
        let old = std::mem::replace(&mut all[action][place], None);
        let mut exchanged = None;
        if input.is_some() {
            for (other, inputs) in all.iter_mut().enumerate() {
                for held in inputs.iter_mut().filter(|held| **held == input) {
                    *held = old;
                    exchanged = Some(other);
                }
            }
        }
        all[action][place] = input;
        self.store(all);
        exchanged.filter(|other| *other != action)
    }

    pub fn reset(&self) {
        self.store(Vec::new());
    }

    /// Reads one line of the settings file: true when it was one of these.
    pub fn read_setting(&self, name: &str, value: &str) -> bool {
        let Some(name) = name.strip_prefix(self.prefix).and_then(|name| name.strip_prefix('.')) else { return false };
        let found = name.rsplit_once('.').and_then(|(name, place)| {
            let action = self.actions.iter().position(|action| action.name == name)?;
            let place = place.parse::<usize>().ok().filter(|place| (1..=PLACES).contains(place))? - 1;
            Some((action, place))
        });
        if let Some((action, place)) = found {
            let value = value.trim();
            let input = Input::from_name(value);
            // What can't be read leaves the place as it is.
            if input.is_some() || value.is_empty() {
                let mut all = self.all();
                all[action][place] = input;
                self.store(all);
            }
        }
        true
    }

    /// Every place as the settings file has it: the line's name and value.
    pub fn settings(&self) -> Vec<(String, String)> {
        let lines = self.actions.iter().zip(self.all()).flat_map(|(action, inputs)| {
            inputs.into_iter().enumerate().map(|(place, input)| (format!("{}.{}.{}", self.prefix, action.name, place + 1), input.map_or(String::new(), Input::name)))
        });
        lines.collect()
    }

    pub fn setting_lines(&self) -> String {
        self.settings().iter().map(|(name, value)| format!("{name}={value}\n")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: Input = Input::Key(0x11);
    const E: Input = Input::Key(0x12);
    const ACTIONS: [Action; 3] = [
        Action { name: "forward", label: "Forward", usual: [Some(W), None] },
        Action { name: "attack", label: "Attack", usual: [Some(Input::Button(1)), None] },
        Action { name: "pointer", label: "Pointer", usual: [Some(Input::Button(2)), Some(Input::Key(0x2f))] },
    ];

    #[test]
    fn every_input_is_saved_and_read_back() {
        let keys = (1..=0xffusize).map(Input::Key);
        for input in keys.chain((1..=8).map(Input::Button)).chain([Input::WheelUp, Input::WheelDown]) {
            assert_eq!(Input::from_name(&input.name()), Some(input), "{}", input.name());
        }
        assert_eq!([W.name(), Input::Key(0x39).name(), Input::Key(0x3b).name(), Input::Button(3).name()], ["W", "SPACE", "F1", "RMOUSE"]);
        assert_eq!(["", "w", "MOUSE 0", "MOUSE x", "KEY 0", "KEY 100", "F13"].map(Input::from_name), [None; 7]);
    }

    #[test]
    fn an_input_taken_from_another_action_is_exchanged() {
        let bindings = Bindings::new("test", &ACTIONS);
        assert_eq!(bindings.set(0, 0, Some(E)), None);
        assert_eq!((bindings.find(E), bindings.find(W)), (Some(0), None));
        // Attack's button goes to forward, and attack gets E.
        assert_eq!(bindings.set(0, 0, Some(Input::Button(1))), Some(1));
        assert_eq!((bindings.find(Input::Button(1)), bindings.find(E)), (Some(0), Some(1)));
        // Into an empty place: attack has nothing left.
        assert_eq!(bindings.set(0, 1, Some(E)), Some(1));
        assert_eq!(bindings.all()[1], [None, None]);
        // The same input again, and an action's two places exchanged, are nobody else's.
        assert_eq!(bindings.set(0, 1, Some(E)), None);
        assert_eq!(bindings.set(2, 0, Some(Input::Key(0x2f))), None);
        assert_eq!(bindings.all()[2], [Some(Input::Key(0x2f)), Some(Input::Button(2))]);
        bindings.set(0, 1, None);
        assert_eq!(bindings.find(E), None);
        bindings.reset();
        assert_eq!((bindings.find(W), bindings.find(Input::Button(1))), (Some(0), Some(1)));
    }

    #[test]
    fn the_settings_come_back_with_every_key_in_its_place() {
        let bindings = Bindings::new("test", &ACTIONS);
        bindings.set(0, 0, Some(Input::Button(1)));
        bindings.set(2, 1, None);
        bindings.set(2, 0, Some(Input::Key(0x0d)));
        let lines = bindings.setting_lines();
        assert!(lines.contains("test.forward.1=LMOUSE\ntest.forward.2=\ntest.attack.1=W\n"), "{lines}");
        let read = Bindings::new("test", &ACTIONS);
        for line in lines.lines() {
            // `=` is a key too.
            let (name, value) = line.split_once('=').unwrap();
            assert!(read.read_setting(name, value));
        }
        assert_eq!(read.all(), bindings.all());
    }

    #[test]
    fn a_line_that_is_wrong_changes_nothing() {
        let bindings = Bindings::new("test", &ACTIONS);
        for (name, value) in [("test.forward.1", "NO KEY"), ("test.forward.3", "E"), ("test.forward.0", "E"), ("test.gone.1", "E"), ("test.forward", "E")] {
            assert!(bindings.read_setting(name, value), "{name} is still this list's line");
        }
        assert_eq!(bindings.all(), ACTIONS.iter().map(|action| action.usual).collect::<Vec<_>>());
        assert!(!bindings.read_setting("tester.forward.1", "E") && !bindings.read_setting("height", "480"));
    }
}
