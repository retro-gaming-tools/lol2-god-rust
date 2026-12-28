//! What a menu of options does with the player's presses: rows to choose from, a value to
//! change, and two places for keys, which wait for the next key or mouse button.
//!
//! Nothing here knows the game. `Menu` is what a port adds: its rows, what a change does and
//! how the menu looks (`controls_menu`). `video::options` shows it and reads the input. Meant to
//! be shared once another port gets such a menu (user, 2026-12-28).

use super::bindings::{Input, PLACES};
use crate::cpu::Cpu;

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    /// One of several values, by its name.
    Choice(String),
    /// The keys of an action, by their names.
    Keys([String; PLACES]),
    Button,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub label: &'static str,
    pub kind: Kind,
    /// Whether it can be chosen.
    pub active: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Up,
    Down,
    Left,
    Right,
    Choose,
    Erase,
    Back,
    /// The pointer is on this row, at this place of its keys.
    At(usize, usize),
    /// What was pressed while the menu waits for a key.
    Given(Input),
}

/// What the port has to do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wish {
    /// The next value of a row, or the one before.
    Step(usize, i32),
    Button(usize),
    /// A row's place gets this input, or none.
    Bind(usize, usize, Option<Input>),
    Close,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct State {
    pub row: usize,
    pub place: usize,
    /// The next key or mouse button goes to the chosen place.
    pub waiting: bool,
    /// What there is to say about the last change.
    pub note: String,
}

impl State {
    fn step(&mut self, rows: &[Row], by: i32) {
        let count = rows.len() as i32;
        let after = (1..=count).map(|far| (self.row as i32 + far * by).rem_euclid(count) as usize);
        if let Some(row) = after.into_iter().find(|row| rows[*row].active) {
            self.row = row;
        }
    }

    /// After a change: a chosen row that can't be chosen any more gives way to the next.
    pub fn settle(&mut self, rows: &[Row]) {
        if !rows.get(self.row).is_some_and(|row| row.active) {
            self.row = self.row.min(rows.len().saturating_sub(1));
            self.step(rows, 1);
        }
    }

    pub fn press(&mut self, rows: &[Row], press: Press) -> Option<Wish> {
        if self.waiting {
            return match press {
                Press::Given(input) => {
                    self.waiting = false;
                    Some(Wish::Bind(self.row, self.place, Some(input)))
                }
                Press::Back => {
                    self.waiting = false;
                    None
                }
                _ => None,
            };
        }
        if !matches!(press, Press::At(..) | Press::Given(_)) {
            self.note.clear();
        }
        let kind = &rows.get(self.row)?.kind;
        match press {
            Press::Up => self.step(rows, -1),
            Press::Down => self.step(rows, 1),
            Press::At(row, place) => {
                if rows.get(row).is_some_and(|row| row.active) {
                    (self.row, self.place) = (row, place);
                }
            }
            Press::Left | Press::Right => {
                let right = press == Press::Right;
                match kind {
                    Kind::Choice(_) => return Some(Wish::Step(self.row, if right { 1 } else { -1 })),
                    Kind::Keys(_) => self.place = usize::from(right),
                    Kind::Button => {}
                }
            }
            Press::Choose => match kind {
                Kind::Choice(_) => return Some(Wish::Step(self.row, 1)),
                Kind::Keys(_) => self.waiting = true,
                Kind::Button => return Some(Wish::Button(self.row)),
            },
            Press::Erase if matches!(kind, Kind::Keys(_)) => return Some(Wish::Bind(self.row, self.place, None)),
            Press::Back => return Some(Wish::Close),
            Press::Erase | Press::Given(_) => {}
        }
        None
    }
}

/// A picture: its pixels are 0xAARRGGBB, by rows.
#[derive(Clone, PartialEq, Debug)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

/// A port's menu.
pub trait Menu {
    fn rows(&self, cpu: &Cpu) -> Vec<Row>;
    /// Does what the player wished, and says something about it if there is something to say.
    /// `None` closes the menu.
    fn act(&mut self, cpu: &mut Cpu, wish: Wish) -> Option<String>;
    /// The whole menu. It's stretched to the game's picture. `beat` counts tenths of a second.
    fn draw(&self, rows: &[Row], state: &State, beat: usize) -> Image;
    /// The row and the place of its keys at a point of the drawn picture.
    fn at(&self, rows: &[Row], x: f32, y: f32) -> Option<(usize, usize)>;
    /// The mouse pointer, its tip in the top left corner.
    fn pointer(&self) -> &Image;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Row> {
        let keys = || Kind::Keys(["W".to_string(), String::new()]);
        vec![
            Row { label: "Controls", kind: Kind::Choice("Modern".to_string()), active: true },
            Row { label: "Tilt", kind: Kind::Choice("On".to_string()), active: false },
            Row { label: "Forward", kind: keys(), active: true },
            Row { label: "Back", kind: Kind::Button, active: true },
        ]
    }

    #[test]
    fn moving_passes_over_greyed_rows_and_goes_round() {
        let (rows, mut state) = (rows(), State::default());
        let mut seen = Vec::new();
        for press in [Press::Down, Press::Down, Press::Down, Press::Up, Press::Up, Press::Up] {
            assert_eq!(state.press(&rows, press), None);
            seen.push(state.row);
        }
        assert_eq!(seen, [2, 3, 0, 3, 2, 0]);
        // The pointer doesn't choose a greyed row either.
        state.press(&rows, Press::At(1, 0));
        assert_eq!(state.row, 0);
        state.press(&rows, Press::At(2, 1));
        assert_eq!((state.row, state.place), (2, 1));
    }

    #[test]
    fn a_place_waits_for_the_next_input() {
        let (rows, mut state) = (rows(), State { row: 2, ..State::default() });
        // A key by itself is no answer to anything.
        assert_eq!(state.press(&rows, Press::Given(Input::Key(3))), None);
        state.press(&rows, Press::Right);
        assert_eq!(state.press(&rows, Press::Choose), None);
        assert!(state.waiting);
        // Neither the pointer nor the arrows move the choice now.
        state.press(&rows, Press::At(0, 0));
        state.press(&rows, Press::Down);
        assert_eq!(state.press(&rows, Press::Given(Input::Button(1))), Some(Wish::Bind(2, 1, Some(Input::Button(1)))));
        assert!(!state.waiting);
        // Leaving it changes nothing and doesn't close the menu.
        state.press(&rows, Press::Choose);
        assert_eq!((state.press(&rows, Press::Back), state.waiting), (None, false));
        assert_eq!(state.press(&rows, Press::Erase), Some(Wish::Bind(2, 1, None)));
        assert_eq!(state.press(&rows, Press::Back), Some(Wish::Close));
    }

    #[test]
    fn values_step_and_buttons_press() {
        let (rows, mut state) = (rows(), State::default());
        assert_eq!([Press::Left, Press::Right, Press::Choose].map(|press| state.press(&rows, press)), [-1, 1, 1].map(|by| Some(Wish::Step(0, by))));
        assert_eq!(state.press(&rows, Press::Erase), None);
        state.row = 3;
        assert_eq!([Press::Left, Press::Choose].map(|press| state.press(&rows, press)), [None, Some(Wish::Button(3))]);
    }

    #[test]
    fn a_row_greyed_by_a_change_is_left() {
        let mut rows = rows();
        rows[2].active = false;
        let mut state = State { row: 2, ..State::default() };
        state.settle(&rows);
        assert_eq!(state.row, 3);
    }

    #[test]
    fn a_note_stays_until_the_next_press() {
        let (rows, mut state) = (rows(), State { note: "Exchanged".to_string(), ..State::default() });
        state.press(&rows, Press::At(2, 0));
        assert_eq!(state.note, "Exchanged");
        state.press(&rows, Press::Down);
        assert_eq!(state.note, "");
    }
}
