//! The port's own menu in the game (F12, `hotkeys::MENU`): the launcher's rows for the controls,
//! and the keys and mouse buttons of the *Modern* layout, instead of a tab in the launcher (user,
//! 2026-12-28). Changes count at once and are kept for the next start.
//!
//! It looks like the game's *Keyboard Settings*: the same stone, frame, beast, letters and
//! pointer, read from the player's `LOCAL.MIX`, at the same places (measured 2026-12-28). What a
//! press does is in `options_menu`, and the window's part in `video::options`.

use super::bindings::{Input, PLACES};
use super::options_menu::{Image, Kind, Menu, Row, State, Wish};
use super::westwood::{self, Font, Shape};
use super::{controller, game_keys, modern};
use crate::cpu::Cpu;

/// The size the game draws its menus at. They fill its picture, 640x480.
const WIDTH: usize = 640;
const HEIGHT: usize = 400;

/// Shapes of `options.shp`.
const STONE: usize = 0;
const LINE_ACROSS: usize = 1;
const LINE_DOWN: usize = 2;
/// The corners: top left, top right, bottom left, bottom right.
const CORNERS: usize = 11;
const BEAST: usize = 15;
/// A figure that turns beside what is chosen.
const FIGURE: usize = 24;
const FIGURES: usize = 15;
/// The arrow in `mouseh.shp`.
const ARROW: usize = 18;

const BEAST_PLACE: (usize, usize) = (335, 46);
const LABELS: usize = 52;
const VALUES: [usize; PLACES] = [361, 512];
/// Left of what is chosen.
const FIGURE_LEFT: usize = 21;
const TITLE_TOP: usize = 20;
const HEADING_TOP: usize = 97;
const HINT_TOP: usize = 374;
/// The warning that commands of the game have no key left, beside the title.
const WARNING_LEFT: usize = 172;
const WARNING_WIDTH: usize = 438;
const ROW: usize = 17;

const CONTROLS: usize = 0;
const TILT: usize = 1;
const CROUCH: usize = 2;
const FIRST_KEY: usize = 3;

/// The colours of the font's shades 5 to 15, as the game's menus have them.
type Ink = [u32; 11];
const SHADOW: [u32; 2] = [0x9c4c39, 0x391410];
const GOLD: Ink = [SHADOW[0], SHADOW[1], 0xffe26a, 0xeece4a, 0xd5ba39, 0xbd9d31, 0xa48531, 0x8b6d29, 0x735920, 0x624418, 0x4a3010];
const BRIGHT: Ink = [SHADOW[0], SHADOW[1], 0xffeeac, 0xffeeac, 0xffe26a, 0xeece4a, 0xd5ba39, 0xbd9d31, 0xa48531, 0x8b6d29, 0x735920];
const GREEN: Ink = [SHADOW[0], SHADOW[1], 0xd5ffb4, 0x9cfa83, 0x41da41, 0x29b229, 0x108910, 0x086108, 0x003800, 0x002400, 0x001400];
const GREY: Ink = [SHADOW[0], SHADOW[1], 0xb0a8a4, 0xa09894, 0x908884, 0x807874, 0x706864, 0x605854, 0x504844, 0x403834, 0x302824];
/// Nothing else in the menu is red or stands on a dark plate.
const RED: Ink = [0x3c1008, 0x140402, 0xffe0c8, 0xffb898, 0xff8460, 0xff6040, 0xe84830, 0xc03824, 0x902818, 0x601a10, 0x401008];
const PLATE: u32 = 0x180604;
const PLATE_EDGE: u32 = 0xc03824;
const FIRST_SHADE: usize = 5;

struct Art {
    palette: Vec<u32>,
    shapes: Vec<Shape>,
    font: Font,
    pointer: Image,
}

impl Art {
    /// `file` gives a file of the game's archive.
    fn read(mut file: impl FnMut(&str) -> Option<Vec<u8>>) -> Option<Art> {
        let palette = westwood::pcx_palette(&file("backtile.pcx")?)?;
        let shapes = westwood::shapes(&file("options.shp")?)?;
        let arrow = westwood::shapes(&file("mouseh.shp")?)?.into_iter().nth(ARROW)?;
        let font = Font::read(&file("option_h.fnt")?)?;
        let pixels = arrow.pixels.iter().map(|&value| if value == 0 { 0 } else { 0xff00_0000 | palette[value as usize] }).collect();
        let pointer = Image { width: arrow.width, height: arrow.height, pixels };
        (shapes.len() >= FIGURE + FIGURES).then_some(Art { palette, shapes, font, pointer })
    }

    /// Draws a shape, `times` as large.
    fn put(&self, image: &mut Image, shape: usize, (left, top): (usize, usize), times: usize) {
        let shape = &self.shapes[shape];
        for (place, &value) in shape.pixels.iter().enumerate().filter(|(_, value)| **value != 0) {
            for part in 0..times * times {
                let (x, y) = (left + place % shape.width * times + part % times, top + place / shape.width * times + part / times);
                if x < image.width && y < image.height {
                    image.pixels[y * image.width + x] = 0xff00_0000 | self.palette[value as usize];
                }
            }
        }
    }

    fn width(&self, text: &str) -> usize {
        self.font.line(text).into_iter().last().map_or(0, |(across, letter)| across + letter.width)
    }

    fn write(&self, image: &mut Image, text: &str, (left, top): (usize, usize), ink: &Ink) {
        for (across, letter) in self.font.line(text) {
            for (place, &shade) in letter.shades.iter().enumerate() {
                let Some(colour) = (shade as usize).checked_sub(FIRST_SHADE).map(|shade| ink[shade]) else { continue };
                let (x, y) = (left + across + place % letter.width, top + letter.top + place / letter.width);
                if x < image.width && y < image.height {
                    image.pixels[y * image.width + x] = 0xff00_0000 | colour;
                }
            }
        }
    }

    /// A text that warns: red on a dark plate with an edge.
    fn warn(&self, image: &mut Image, text: &str, (left, top): (usize, usize)) {
        let (from, to) = ((left.saturating_sub(5), top.saturating_sub(1)), (left + self.width(text) + 4, top + ROW - 2));
        for y in from.1..=to.1.min(image.height - 1) {
            for x in from.0..=to.0.min(image.width - 1) {
                let edge = x == from.0 || x == to.0 || y == from.1 || y == to.1;
                image.pixels[y * image.width + x] = 0xff00_0000 | if edge { PLATE_EDGE } else { PLATE };
            }
        }
        self.write(image, text, (left, top), &RED);
    }

    /// The empty menu.
    fn background(&self) -> Image {
        let mut image = Image { width: WIDTH, height: HEIGHT, pixels: vec![0xff00_0000; WIDTH * HEIGHT] };
        let size = |shape: usize| (self.shapes[shape].width.max(1), self.shapes[shape].height.max(1));
        let (wide, high) = size(STONE);
        for top in (0..HEIGHT).step_by(high) {
            for left in (0..WIDTH).step_by(wide) {
                self.put(&mut image, STONE, (left, top), 1);
            }
        }
        self.put(&mut image, BEAST, BEAST_PLACE, 2);
        let (wide, high) = size(LINE_ACROSS);
        for left in (0..WIDTH).step_by(wide) {
            self.put(&mut image, LINE_ACROSS, (left, 0), 1);
            self.put(&mut image, LINE_ACROSS, (left, HEIGHT.saturating_sub(high)), 1);
        }
        let (wide, high) = size(LINE_DOWN);
        for top in (0..HEIGHT).step_by(high) {
            self.put(&mut image, LINE_DOWN, (0, top), 1);
            self.put(&mut image, LINE_DOWN, (WIDTH.saturating_sub(wide), top), 1);
        }
        for corner in 0..4 {
            let (wide, high) = size(CORNERS + corner);
            let left = if corner % 2 == 0 { 0 } else { WIDTH.saturating_sub(wide) };
            let top = if corner < 2 { 0 } else { HEIGHT.saturating_sub(high) };
            // A corner's empty middle shows the stone, not the lines under it.
            for y in top..(top + high).min(HEIGHT) {
                for x in left..(left + wide).min(WIDTH) {
                    let stone = &self.shapes[STONE];
                    let value = stone.pixels.get(y % stone.height.max(1) * stone.width + x % stone.width.max(1)).copied().unwrap_or(0);
                    image.pixels[y * WIDTH + x] = 0xff00_0000 | self.palette[value as usize];
                }
            }
            self.put(&mut image, CORNERS + corner, (left, top), 1);
        }
        image
    }
}

/// The menu's rows, for what is chosen now. `font` has the letters of a text.
fn rows(modern: bool, tilts: bool, crouch_toggles: bool, font: impl Fn(&str) -> bool) -> Vec<Row> {
    let on = |on: bool| Kind::Choice(if on { "On" } else { "Off" }.to_string());
    let shown = |input: Option<Input>| match input {
        None => "...".to_string(),
        Some(input) => Some(input.shown()).filter(|text| font(text)).unwrap_or_else(|| input.name()),
    };
    let mut rows = vec![
        Row { label: "Mouse and keyboard", kind: Kind::Choice(if modern { "Modern" } else { "Classic" }.to_string()), active: true },
        Row { label: "Mouse look up/down", kind: on(tilts), active: modern },
        Row { label: "Crouch toggle", kind: on(crouch_toggles), active: true },
    ];
    let keys = modern::LAYOUT.actions().iter().zip(modern::LAYOUT.all());
    rows.extend(keys.map(|(action, inputs)| Row { label: action.label, kind: Kind::Keys(inputs.map(shown)), active: modern }));
    rows.push(Row { label: "Reset the Modern keys", kind: Kind::Button, active: modern });
    rows.push(Row { label: "Back", kind: Kind::Button, active: true });
    rows
}

/// Where a row of so many begins.
fn row_top(row: usize, count: usize) -> usize {
    match count - row {
        _ if row < FIRST_KEY => 42 + ROW * row,
        1 => 355,
        2 => 338,
        _ => 115 + ROW * (row - FIRST_KEY),
    }
}

fn row_at(rows: &[Row], x: f32, y: f32) -> Option<(usize, usize)> {
    if !(LABELS as f32 - 10.0..WIDTH as f32 - 10.0).contains(&x) {
        return None;
    }
    let row = (0..rows.len()).filter(|row| rows[*row].active).find(|row| {
        let top = row_top(*row, rows.len()) as f32;
        (top - 1.0..top - 1.0 + ROW as f32).contains(&y)
    })?;
    let second = matches!(rows[row].kind, Kind::Keys(_)) && x >= (VALUES[1] - FIGURE_LEFT) as f32;
    Some((row, usize::from(second)))
}

struct ControlsMenu {
    art: Art,
    background: Image,
    /// What `modern::covered` says, as it's shown.
    warning: String,
    /// `modern::taken`: the keys that cause the warning.
    taken: Vec<(usize, usize, &'static str)>,
}

impl ControlsMenu {
    /// Looks again which of the game's commands the layout takes the keys of.
    fn look_for_covered(&mut self, cpu: &Cpu) {
        let keys = game_keys::read(cpu).filter(|_| modern::on());
        let names = keys.as_ref().map_or(Vec::new(), modern::covered);
        self.warning = covered_line(&names, |text| self.art.width(text) <= WARNING_WIDTH);
        self.taken = keys.as_ref().map_or(Vec::new(), modern::taken);
    }

    /// The game's command that has no key left because of the key at this place.
    fn taken_from(&self, row: usize, place: usize) -> Option<&'static str> {
        let action = row.checked_sub(FIRST_KEY)?;
        self.taken.iter().find(|taken| (taken.0, taken.1) == (action, place)).map(|taken| taken.2)
    }

    fn change(&mut self, cpu: &mut Cpu, wish: Wish) -> Option<String> {
        let count = self.rows(cpu).len();
        match wish {
            Wish::Close => return None,
            Wish::Button(row) if row + 1 == count => return None,
            Wish::Button(_) => {
                change_keys(cpu, || modern::LAYOUT.reset());
                return Some("The keys are as installed again.".to_string());
            }
            Wish::Bind(row, place, input) => {
                let action = row.checked_sub(FIRST_KEY)?;
                let mut other = None;
                change_keys(cpu, || other = modern::LAYOUT.set(action, place, input));
                return Some(said(cpu, input, other));
            }
            // Each row has two values, so a step either way is the other one.
            Wish::Step(CONTROLS, _) => {
                modern::choose(!modern::on(), modern::tilts());
                save(cpu, "controls", if modern::on() { "modern" } else { "classic" });
            }
            Wish::Step(TILT, _) => {
                modern::choose(modern::on(), !modern::tilts());
                save(cpu, "mouse_look_up_down", if modern::tilts() { "1" } else { "0" });
            }
            Wish::Step(CROUCH, _) => {
                controller::change_crouch(cpu, !controller::crouch_toggles());
                save(cpu, "crouch_toggle", if controller::crouch_toggles() { "1" } else { "0" });
            }
            Wish::Step(..) => {}
        }
        Some(String::new())
    }
}

impl Menu for ControlsMenu {
    fn rows(&self, _: &Cpu) -> Vec<Row> {
        rows(modern::on(), modern::tilts(), controller::crouch_toggles(), |text| self.art.font.has(text))
    }

    fn act(&mut self, cpu: &mut Cpu, wish: Wish) -> Option<String> {
        let said = self.change(cpu, wish);
        self.look_for_covered(cpu);
        said
    }

    fn draw(&self, rows: &[Row], state: &State, beat: usize) -> Image {
        let (art, mut image) = (&self.art, self.background.clone());
        art.write(&mut image, "Controls", (LABELS, TITLE_TOP), &GREEN);
        art.write(&mut image, "Modern Mouse and Keyboard", (LABELS, HEADING_TOP), &GREEN);
        for (index, row) in rows.iter().enumerate() {
            let top = row_top(index, rows.len());
            let chosen = index == state.row;
            let plain = if row.active { &GOLD } else { &GREY };
            let ink = |lit: bool| if lit && row.active { &BRIGHT } else { plain };
            let label = row.label.to_uppercase();
            match &row.kind {
                Kind::Button => art.write(&mut image, &label, (LABELS, top), ink(chosen)),
                Kind::Choice(value) => {
                    art.write(&mut image, &format!("{label}:"), (LABELS, top), plain);
                    art.write(&mut image, &value.to_uppercase(), (VALUES[0], top), ink(chosen));
                }
                Kind::Keys(names) => {
                    art.write(&mut image, &format!("{label}:"), (LABELS, top), plain);
                    for (place, name) in names.iter().enumerate() {
                        let lit = chosen && place == state.place;
                        let at = (VALUES[place], top);
                        match self.taken_from(index, place) {
                            _ if lit && state.waiting => art.write(&mut image, "?", at, ink(lit)),
                            Some(_) => art.warn(&mut image, name, at),
                            None => art.write(&mut image, name, at, ink(lit)),
                        }
                    }
                }
            }
            if chosen {
                let left = match row.kind {
                    Kind::Button => LABELS,
                    Kind::Choice(_) => VALUES[0],
                    Kind::Keys(_) => VALUES[state.place],
                };
                art.put(&mut image, FIGURE + beat % FIGURES, (left - FIGURE_LEFT, top), 1);
            }
        }
        if !self.warning.is_empty() {
            art.warn(&mut image, &self.warning, (WARNING_LEFT, TITLE_TOP));
        }
        art.write(&mut image, &hint(state, self.taken_from(state.row, state.place)), (LABELS, HINT_TOP), &GREEN);
        image
    }

    fn at(&self, rows: &[Row], x: f32, y: f32) -> Option<(usize, usize)> {
        row_at(rows, x, y)
    }

    fn pointer(&self) -> &Image {
        &self.art.pointer
    }
}

/// `taken`: the game's command that has no key left because of the chosen one.
fn hint(state: &State, taken: Option<&str>) -> String {
    match (state, taken) {
        (State { note, .. }, _) if !note.is_empty() => note.clone(),
        (State { waiting: true, .. }, _) => "Press a key or mouse button. ESC: cancel.".to_string(),
        (_, Some(command)) => format!("Takes the key of: {command}."),
        _ => "ENTER: change, DEL: erase, ESC: exit.".to_string(),
    }
}

/// What there is to say about a new key.
fn said(cpu: &Cpu, input: Option<Input>, other: Option<usize>) -> String {
    if let Some(other) = other {
        return format!("Exchanged with: {}.", modern::LAYOUT.actions()[other].label);
    }
    let Some(Input::Key(key)) = input else { return String::new() };
    let used = game_keys::read(cpu).and_then(|keys| keys.used_for(Input::Key(key)));
    used.map_or(String::new(), used_line)
}

fn used_line(command: &str) -> String {
    format!("The game used it for: {command}.")
}

/// The line for the game's commands that have no key left: as many of their names as fit.
fn covered_line(names: &[&str], fits: impl Fn(&str) -> bool) -> String {
    let line = |shown: usize| match (shown, names.len() - shown) {
        (_, 0) => format!("No key left for: {}", names.join(", ")),
        (0, 1) => "No key left for: 1 command".to_string(),
        (0, rest) => format!("No key left for: {rest} commands"),
        (_, rest) => format!("No key left for: {}, {rest} more", names[..shown].join(", ")),
    };
    if names.is_empty() {
        return String::new();
    }
    (0..=names.len()).rev().map(line).find(|line| fits(line)).unwrap_or_else(|| line(0))
}

/// Changes the keys and keeps what is new.
fn change_keys(cpu: &Cpu, change: impl FnOnce()) {
    let before = modern::LAYOUT.settings();
    change();
    for (now, before) in modern::LAYOUT.settings().iter().zip(before) {
        if *now != before {
            save(cpu, &now.0, &now.1);
        }
    }
}

/// Keeps a choice for the next start. Scripted runs don't, so one can't change the next.
fn save(cpu: &Cpu, key: &str, value: &str) {
    crate::runlog::line(&format!("controls menu: {key}={value}"));
    if !cpu.host.script.scripted {
        super::launcher::save_setting(cpu.host.title, key, value);
    }
}

/// Stops the game and shows the menu until the player leaves it. `script`: what is pressed in a
/// run with nobody there (`video::options`).
pub fn open(cpu: &mut Cpu, script: Option<&str>) {
    if script.is_none() && (cpu.host.script.scripted || cpu.host.video.is_none()) {
        println!("the controls menu needs somebody to leave it, or the step controls-menu:PRESSES");
        return;
    }
    let archive = super::game_path(cpu, "LOCAL.MIX");
    let art = std::fs::File::open(&archive).ok().and_then(|mut file| Art::read(|name| westwood::from_mix(&mut file, name)));
    let Some(art) = art else {
        crate::runlog::line(&format!("controls menu: can't read the menus' art from {}", archive.display()));
        super::show_note(cpu, "The controls menu can't read the game's LOCAL.MIX");
        return;
    };
    // What is held now would have to be let go by the old keys.
    modern::let_go(cpu);
    let background = art.background();
    let mut menu = ControlsMenu { art, background, warning: String::new(), taken: Vec::new() };
    menu.look_for_covered(cpu);
    super::video::options::run(cpu, &mut menu, script);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_rows(modern: bool) -> Vec<Row> {
        rows(modern, true, false, |_| true)
    }

    #[test]
    fn the_rows_stand_one_under_the_other_between_the_headings() {
        let rows = all_rows(true);
        let tops: Vec<usize> = (0..rows.len()).map(|row| row_top(row, rows.len())).collect();
        assert!(tops.windows(2).all(|pair| pair[1] >= pair[0] + ROW), "{tops:?}");
        assert!(tops[0] >= TITLE_TOP + ROW && tops[FIRST_KEY - 1] + ROW <= HEADING_TOP && HEADING_TOP + ROW <= tops[FIRST_KEY]);
        assert!(tops[rows.len() - 1] + ROW <= HINT_TOP && HINT_TOP + ROW <= HEIGHT);
    }

    #[test]
    fn no_label_reaches_the_values() {
        // The game's letters are up to about 13 pixels wide: 26 of them covered the key (2026-12-28).
        const WIDEST: i32 = 13;
        for row in all_rows(true).iter().filter(|row| !matches!(row.kind, Kind::Button)) {
            let end = LABELS as i32 + WIDEST * (row.label.len() as i32 + 1);
            assert!(end <= VALUES[0] as i32, "{} ends at {end}", row.label);
        }
    }

    #[test]
    fn the_pointer_finds_what_is_drawn_under_it() {
        let rows = all_rows(true);
        for row in 0..rows.len() {
            let middle = row_top(row, rows.len()) as f32 + 7.0;
            assert_eq!(row_at(&rows, 60.0, middle), Some((row, 0)));
            let second = usize::from(matches!(rows[row].kind, Kind::Keys(_)));
            assert_eq!(row_at(&rows, VALUES[1] as f32, middle), Some((row, second)));
        }
        for (x, y) in [(5.0, 50.0), (60.0, 5.0), (60.0, HEADING_TOP as f32 + 7.0), (60.0, 399.0)] {
            assert_eq!(row_at(&rows, x, y), None, "{x},{y}");
        }
    }

    #[test]
    fn with_classic_only_what_counts_there_can_be_chosen() {
        let rows = all_rows(false);
        let active: Vec<&str> = rows.iter().filter(|row| row.active).map(|row| row.label).collect();
        assert_eq!(active, ["Mouse and keyboard", "Crouch toggle", "Back"]);
        assert_eq!(row_at(&rows, 60.0, row_top(FIRST_KEY, rows.len()) as f32 + 7.0), None);
        assert!(all_rows(true).iter().all(|row| row.active));
    }

    #[test]
    fn a_key_the_font_cannot_write_is_shown_by_its_name() {
        let Kind::Keys(names) = &rows(true, true, false, |_| false)[FIRST_KEY + 4].kind else { panic!() };
        assert_eq!(names, &["W", "..."]);
    }

    #[test]
    fn the_hint_says_what_can_be_done_now() {
        let state = |waiting, note: &str| State { waiting, note: note.to_string(), ..State::default() };
        assert!(hint(&state(false, ""), None).starts_with("ENTER"));
        assert!(hint(&state(true, ""), Some("Jump")).starts_with("Press"));
        assert_eq!(hint(&state(true, "F10 is taken"), Some("Jump")), "F10 is taken");
        assert_eq!(hint(&state(false, ""), Some("Jump")), "Takes the key of: Jump.");
    }

    #[test]
    fn the_bottom_line_has_room_for_every_command() {
        // Measured in the game's letters: the longest command makes the longer of the two lines
        // 46 letters, which end at 607 of the menu's 640. With 51 the end was cut off.
        const MOST: usize = 46;
        let keys = game_keys::tests::chosen(&[]);
        for (name, _) in keys.all() {
            for line in [hint(&State::default(), Some(name)), used_line(name)] {
                assert!(line.len() <= MOST, "{line}");
            }
        }
    }

    #[test]
    fn commands_without_a_key_are_named_as_far_as_they_fit() {
        let names = ["Jump", "Target Weapon", "Switch Might/Exp Gauges"];
        let line = |count: usize, most: usize| covered_line(&names[..count], |text| text.len() <= most);
        assert_eq!(line(0, 40), "");
        assert_eq!(line(2, 40), "No key left for: Jump, Target Weapon");
        assert_eq!(line(3, 50), "No key left for: Jump, Target Weapon, 1 more");
        assert_eq!(line(3, 34), "No key left for: Jump, 2 more");
        assert_eq!(covered_line(&names[2..], |text| text.len() <= 30), "No key left for: 1 command");
        assert_eq!(line(3, 5), "No key left for: 3 commands");
    }

    #[test]
    fn a_menu_of_made_up_art_is_drawn_whole() {
        let shape = |width: usize, height: usize, value: u8| Shape { width, height, pixels: vec![value; width * height] };
        let mut shapes = vec![shape(2, 2, 3); FIGURE + FIGURES];
        shapes[STONE] = shape(16, 16, 1);
        shapes[BEAST] = shape(147, 155, 2);
        // A letter wider and taller than any reaches past the picture's edges.
        let letter = westwood::Letter { width: 40, top: 5, shades: (0..40 * 30).map(|place| (place % 16) as u8).collect() };
        let art = Art {
            palette: (0..256).collect(),
            shapes,
            font: Font { letters: vec![letter; 128] },
            pointer: Image { width: 1, height: 1, pixels: vec![0xff00_0001] },
        };
        let background = art.background();
        assert_eq!(background.pixels[200 * WIDTH + 100], 0xff00_0001);
        assert_eq!(background.pixels[(BEAST_PLACE.1 + 300) * WIDTH + BEAST_PLACE.0 + 290], 0xff00_0002);
        let menu = ControlsMenu { art, background, warning: "No key left for: Jump".to_string(), taken: vec![(4, 0, "Jump")] };
        let rows = all_rows(true);
        // Only the key that jump had stands on a plate, and the warning.
        let picture = menu.draw(&rows, &State::default(), 0);
        let plate = |left: usize, top: usize| picture.pixels[(top - 1) * WIDTH + left - 5] == 0xff00_0000 | PLATE_EDGE;
        assert!(plate(VALUES[0], row_top(FIRST_KEY + 4, rows.len())) && plate(WARNING_LEFT, TITLE_TOP));
        assert!(!plate(VALUES[1], row_top(FIRST_KEY + 4, rows.len())) && !plate(VALUES[0], row_top(FIRST_KEY + 5, rows.len())));
        for row in 0..rows.len() {
            let picture = menu.draw(&rows, &State { row, place: 1, ..State::default() }, 100);
            assert_eq!(picture.pixels.len(), WIDTH * HEIGHT);
            assert!(picture.pixels.iter().all(|pixel| pixel >> 24 == 0xff));
        }
    }
}
