//! The launcher's tabs (user, 2026-12-11): which there are, how a key, a controller button or a
//! click moves between them, and where the tab bar's tabs and the LB and RB marks sit. Nothing
//! here draws or knows a game: a runtime lays its rows out on the tabs, draws the bar at the
//! places given here, and calls these for what the player pressed. The bar's top is the
//! runtime's to give, since its header takes more room in some looks than in others.

use crate::font;
use crate::screen::{MARGIN, WIDTH};

/// A tab, in the order of the bar. A tab with no rows isn't shown (`Sound` only in ports with
/// sound rows).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Main,
    Graphics,
    Sound,
    Hotkeys,
    Advanced,
}

impl Tab {
    /// Every tab, in the bar's order.
    pub const ALL: [Tab; 5] = [Tab::Main, Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Main => "Main",
            Tab::Graphics => "Graphics",
            Tab::Sound => "Sound",
            Tab::Hotkeys => "Hotkeys",
            Tab::Advanced => "Advanced",
        }
    }

    /// A row's label and its tab. A label that starts `advanced:`, `graphics:` or `sound:`
    /// (a switch in `recompSwitches`, or a mod's `//! launcher:` line) sits on that tab;
    /// any other is on the main one.
    pub fn split_label(label: &str) -> (&str, Tab) {
        for (prefix, tab) in [("advanced:", Tab::Advanced), ("graphics:", Tab::Graphics), ("sound:", Tab::Sound)] {
            if let Some(rest) = label.strip_prefix(prefix) {
                return (rest.trim(), tab);
            }
        }
        (label, Tab::Main)
    }
}

const KEY_TAB: u32 = 9;
const KEY_E: u32 = 'e' as u32;
const KEY_Q: u32 = 'q' as u32;
const KEY_PAGE_UP: u32 = 0x4000_004b;
const KEY_PAGE_DOWN: u32 = 0x4000_004e;
/// The low byte of SDL's key modifiers: left and right shift, left and right control.
const SHIFT: u8 = 0x01 | 0x02;
const CONTROL: u8 = 0x40 | 0x80;
const BUTTON_LEFT_SHOULDER: u8 = 9;
const BUTTON_RIGHT_SHOULDER: u8 = 10;

/// The tab step a key means: Q or Page Up one back, E or Page Down one on, and Ctrl+Tab on
/// (with Shift back). `modifiers` is the low byte of SDL's key modifiers.
pub fn key_step(key: u32, modifiers: u8) -> Option<i32> {
    match key {
        KEY_Q | KEY_PAGE_UP => Some(-1),
        KEY_E | KEY_PAGE_DOWN => Some(1),
        KEY_TAB if modifiers & CONTROL != 0 => Some(if modifiers & SHIFT != 0 { -1 } else { 1 }),
        _ => None,
    }
}

/// The tab step a controller button means: LB back, RB on.
pub fn button_step(button: u8) -> Option<i32> {
    match button {
        BUTTON_LEFT_SHOULDER => Some(-1),
        BUTTON_RIGHT_SHOULDER => Some(1),
        _ => None,
    }
}

/// The tab `step` places from `current`, wrapping round.
pub fn stepped(tabs: &[Tab], current: Tab, step: i32) -> Tab {
    let at = tabs.iter().position(|tab| *tab == current).unwrap_or(0) as i32;
    tabs[(at + step).rem_euclid(tabs.len() as i32) as usize]
}

/// How tall the bar is.
pub const BAR_HEIGHT: f32 = 13.0;
/// The LB and RB marks at the bar's ends.
pub const BADGE_WIDTH: f32 = 18.0;
const GAP: f32 = 2.0;
const PADDING: f32 = 5.0;

/// A tab's width: its label in the small font, with some room each side.
fn width(tab: Tab) -> f32 {
    font::SMALL.text_width(tab.label()) + 2.0 * PADDING
}

/// The tabs' rectangles for a bar whose top is `top`, in a row centred between the two marks.
pub fn areas(tabs: &[Tab], top: f32) -> Vec<[f32; 4]> {
    let total: f32 = tabs.iter().map(|tab| width(*tab)).sum::<f32>() + GAP * tabs.len().saturating_sub(1) as f32;
    let mut x = (WIDTH - total) / 2.0;
    tabs.iter()
        .map(|tab| {
            let area = [x, top, width(*tab), BAR_HEIGHT];
            x += width(*tab) + GAP;
            area
        })
        .collect()
}

/// The marks for LB (left) and RB (right).
pub fn badges(top: f32) -> [[f32; 4]; 2] {
    [[MARGIN, top, BADGE_WIDTH, BAR_HEIGHT], [WIDTH - MARGIN - BADGE_WIDTH, top, BADGE_WIDTH, BAR_HEIGHT]]
}

/// The tab under a point, if any.
pub fn at(tabs: &[Tab], top: f32, x: f32, y: f32) -> Option<usize> {
    areas(tabs, top).iter().position(|[left, top, width, height]| (*left..left + width).contains(&x) && (*top..top + height).contains(&y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOP: f32 = 25.0;

    #[test]
    fn keys_move_between_tabs() {
        assert_eq!(key_step('q' as u32, 0), Some(-1));
        assert_eq!(key_step(0x4000_004b, 0), Some(-1));
        assert_eq!(key_step('e' as u32, 0), Some(1));
        assert_eq!(key_step(0x4000_004e, 0), Some(1));
        // Tab alone belongs to nothing here; with Control it goes on, with Shift too back.
        assert_eq!(key_step(9, 0), None);
        assert_eq!(key_step(9, 0x40), Some(1));
        assert_eq!(key_step(9, 0x80), Some(1));
        assert_eq!(key_step(9, 0x40 | 0x01), Some(-1));
        assert_eq!(key_step(9, 0x80 | 0x02), Some(-1));
        assert_eq!(key_step(13, 0), None);
    }

    #[test]
    fn shoulder_buttons_move_between_tabs() {
        assert_eq!(button_step(9), Some(-1));
        assert_eq!(button_step(10), Some(1));
        // A and B, the d-pad and Start are the rows'.
        for other in [0, 1, 2, 3, 6, 11, 12, 13, 14] {
            assert_eq!(button_step(other), None);
        }
    }

    #[test]
    fn stepping_wraps_round() {
        let tabs = [Tab::Main, Tab::Graphics, Tab::Hotkeys];
        assert_eq!(stepped(&tabs, Tab::Main, 1), Tab::Graphics);
        assert_eq!(stepped(&tabs, Tab::Hotkeys, 1), Tab::Main);
        assert_eq!(stepped(&tabs, Tab::Main, -1), Tab::Hotkeys);
        assert_eq!(stepped(&tabs, Tab::Graphics, -1), Tab::Main);
        // A tab that isn't shown steps from the first.
        assert_eq!(stepped(&tabs, Tab::Advanced, 1), Tab::Graphics);
    }

    #[test]
    fn labels_name_their_tab() {
        assert_eq!(Tab::split_label("Fixed texture memory"), ("Fixed texture memory", Tab::Main));
        assert_eq!(Tab::split_label("graphics: Only low resolutions"), ("Only low resolutions", Tab::Graphics));
        assert_eq!(Tab::split_label("advanced:Files"), ("Files", Tab::Advanced));
        assert_eq!(Tab::split_label("sound: Speaker test"), ("Speaker test", Tab::Sound));
    }

    #[test]
    fn every_tab_fits_between_the_marks() {
        // With all five shown, which no port has yet.
        let areas = areas(&Tab::ALL, TOP);
        let [left_mark, right_mark] = badges(TOP);
        let first = areas.first().unwrap();
        let last = areas.last().unwrap();
        assert!(first[0] >= left_mark[0] + left_mark[2] + GAP, "{first:?}");
        assert!(last[0] + last[2] <= right_mark[0] - GAP, "{last:?}");
        for pair in areas.windows(2) {
            assert!(pair[0][0] + pair[0][2] <= pair[1][0]);
        }
    }

    #[test]
    fn a_click_finds_its_tab() {
        let tabs = [Tab::Main, Tab::Graphics, Tab::Hotkeys, Tab::Advanced];
        for top in [TOP, 30.0] {
            for (index, [x, y, width, height]) in areas(&tabs, top).into_iter().enumerate() {
                assert_eq!(at(&tabs, top, x + width / 2.0, y + height / 2.0), Some(index));
            }
            assert_eq!(at(&tabs, top, 100.0, top + BAR_HEIGHT + 3.0), None);
            assert_eq!(at(&tabs, top, 2.0, top + 2.0), None);
        }
    }
}
