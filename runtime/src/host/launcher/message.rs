//! The launcher's message page: an error told in full, wrapped in the small font and
//! scrolled, with "Copy to clipboard". The folder row's one line only sums it up.
//!
//! The same file in every runtime with a launcher. What differs between their looks comes
//! from the launcher itself: `message_backdrop`, `message_panel`, `message_colours`, and
//! `take_drop` for a file dropped on the page.

use super::*;

/// The folder row's line for a problem that takes this page to tell.
pub(super) const IMAGE_PROBLEM: &str = "Disc image can't be used";
pub(super) const UNPACK_FAILED: &str = "Unpacking the disc failed";
pub(super) const COPY_FAILED: &str = "Copying from the disc failed";
/// The folder page's hint while the game files can't be used.
pub(super) const PROBLEM_HINT: &str = "Start game shows the full message";

const EVENT_MOUSE_WHEEL: u32 = 0x403;
const KEY_C: u32 = 'c' as u32;

/// The page's panel, and its text in the small font.
const PANEL_AREA: [f32; 4] = [MARGIN, 30.0, WIDTH - 2.0 * MARGIN, 174.0];
const TOP: f32 = 52.0;
/// The small font has 12 rows, and its letters leave room above and below, so lines can be
/// closer than that.
const PITCH: f32 = 10.0;
const LINES: usize = 15;
/// The hint's top, under the buttons: a line of the small font ends at the frame.
const HINT_TOP: f32 = HEIGHT - 17.0;
/// The page's two buttons, under the panel, and their places in `BUTTONS`.
const BUTTONS: [[f32; 4]; 2] = [[54.0, 205.0, 144.0, 16.0], [206.0, 205.0, 60.0, 16.0]];
const COPY: usize = 0;
pub(super) const BACK: usize = 1;
const COPY_LABEL: &str = "Copy to clipboard";
const COPIED_LABEL: &str = "Copied";
const COPY_FAILED_LABEL: &str = "Copy failed";

/// A message broken into lines of at most `width` characters: at spaces, and a longer word,
/// such as a path, after its last separator that fits.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line: Vec<char> = Vec::new();
        for word in paragraph.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            if !line.is_empty() && line.len() + 1 + word.len() > width {
                lines.push(line.iter().collect());
                line.clear();
            }
            while word.len() > width {
                let cut = word[..width].iter().rposition(|c| matches!(c, '/' | '\\')).map_or(width, |at| at + 1);
                lines.push(word[..cut].iter().collect());
                word.drain(..cut);
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.extend(word);
        }
        lines.push(line.iter().collect());
    }
    lines
}

pub(super) fn lines(message: &str) -> Vec<String> {
    wrap(&format!("{}\n\nThis is also in {}.log.", message.trim_end(), program_name()), SMALL_LONGEST)
}

/// The page's button at a place on the screen.
fn button_at(x: f32, y: f32) -> Option<usize> {
    BUTTONS.iter().position(|[left, top, width, height]| (*left..left + width).contains(&x) && (*top..top + height).contains(&y))
}

/// What *Copy to clipboard* puts there: the message with the game and version it's from,
/// to be pasted into a report.
fn report(game: &Game, title: &str, message: &str) -> String {
    format!("{} {}: {title}\n\n{}\n", game.title, game.version, message.trim_end())
}

fn copy(game: &Game, title: &str, message: &str) -> bool {
    let Ok(text) = CString::new(report(game, title, message).replace('\0', "")) else { return false };
    let failure = unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            Some("SDL3 couldn't be loaded".to_string())
        } else {
            let set: unsafe extern "C" fn(*const c_char) -> bool = symbol(library, "SDL_SetClipboardText");
            let error: unsafe extern "C" fn() -> *const c_char = symbol(library, "SDL_GetError");
            (!set(text.as_ptr())).then(|| CStr::from_ptr(error()).to_string_lossy().into_owned())
        }
    };
    match &failure {
        None => note("message copied to the clipboard"),
        Some(why) => note(&format!("the message couldn't be copied: {why}")),
    }
    failure.is_none()
}

/// `copied` is how the last copy went, shown on its button.
pub(super) fn draw(sdl: &Sdl, game: &Game, title: &str, lines: &[String], first: usize, selected: usize, copied: Option<bool>) {
    let (bad, text, dim) = message_colours();
    message_backdrop(sdl, game);
    message_panel(sdl, PANEL_AREA, false);
    let left = MARGIN + 4.0;
    sdl.write(left, PANEL_AREA[1] + 2.0, title, bad);
    for (index, line) in lines.iter().skip(first).take(LINES).enumerate() {
        sdl.write_small(left, TOP + index as f32 * PITCH, line, text);
    }
    let copy = match copied {
        None => COPY_LABEL,
        Some(true) => COPIED_LABEL,
        Some(false) => COPY_FAILED_LABEL,
    };
    for (index, label) in [copy, "Back"].into_iter().enumerate() {
        let [x, y, width, height] = BUTTONS[index];
        message_panel(sdl, BUTTONS[index], index == selected);
        sdl.write(x + (width - font::NORMAL.text_width(label)) / 2.0, y + (height - font::NORMAL.height) / 2.0, label, text);
    }
    let hint = if lines.len() > LINES { "C or X: copy   Up/Down: more   Esc/B: back" } else { "C or X: copy   Esc/B: back" };
    sdl.write_small((WIDTH - font::SMALL.text_width(hint)) / 2.0, HINT_TOP, hint, dim);
    if !TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed) {
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// Shows a whole message until the player leaves it. True when the window was closed
/// instead.
pub(super) fn show(sdl: &Sdl, game: &Game, title: &str, message: &str) -> bool {
    note(&format!("showing {title:?}: {message}"));
    let lines = lines(message);
    let last = lines.len().saturating_sub(LINES) as i32;
    let mut first = 0;
    // Back is chosen, so that Enter or A leaves the page at once.
    let mut selected = BACK;
    let mut copied = None;
    let mut event = Event([0; 128]);
    loop {
        while unsafe { (sdl.poll)(&mut event) } {
            unsafe { (sdl.convert)(sdl.renderer, &mut event) };
            let mut press = None;
            let step = match event.u32_at(0) {
                EVENT_QUIT => return true,
                EVENT_KEY_DOWN => match event.u32_at(28) {
                    KEY_UP => -1,
                    KEY_DOWN => 1,
                    KEY_LEFT => {
                        selected = COPY;
                        0
                    }
                    KEY_RIGHT => {
                        selected = BACK;
                        0
                    }
                    KEY_RETURN | KEY_SPACE => {
                        press = Some(selected);
                        0
                    }
                    KEY_C => {
                        press = Some(COPY);
                        0
                    }
                    KEY_ESCAPE => return false,
                    _ => 0,
                },
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                    0
                }
                EVENT_GAMEPAD_BUTTON_DOWN => match event.0[20] {
                    BUTTON_UP => -1,
                    BUTTON_DOWN => 1,
                    BUTTON_LEFT => {
                        selected = COPY;
                        0
                    }
                    BUTTON_RIGHT => {
                        selected = BACK;
                        0
                    }
                    BUTTON_SOUTH => {
                        press = Some(selected);
                        0
                    }
                    BUTTON_WEST => {
                        press = Some(COPY);
                        0
                    }
                    BUTTON_EAST | BUTTON_START => return false,
                    _ => 0,
                },
                kind @ (EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN) => {
                    if let Some(button) = button_at(event.f32_at(28), event.f32_at(32)) {
                        selected = button;
                        press = (kind == EVENT_MOUSE_BUTTON_DOWN).then_some(button);
                    }
                    0
                }
                // The wheel's y is at 28: up is positive.
                EVENT_MOUSE_WHEEL if event.f32_at(28) > 0.0 => -3,
                EVENT_MOUSE_WHEEL if event.f32_at(28) < 0.0 => 3,
                // A file dropped here is taken as on the folder page.
                EVENT_DROP_FILE => {
                    take_drop(&event);
                    return false;
                }
                _ => 0,
            };
            match press {
                Some(BACK) => return false,
                Some(_) => copied = Some(copy(game, title, message)),
                None => {}
            }
            first = (first + step).clamp(0, last);
        }
        draw(sdl, game, title, &lines, first as usize, selected, copied);
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_wrap_without_losing_text() {
        let message = "The disc can't be used:\nno file /home/someone/games/some game/INSTALL/DATA1.HDR\n\nTry another.";
        let lines = wrap(message, 20);
        assert!(lines.iter().all(|line| line.chars().count() <= 20), "{lines:?}");
        let without_space = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert_eq!(without_space(&lines.concat()), without_space(message));
        // A long path breaks after a separator, and the empty line stays.
        assert!(lines.contains(&"/home/someone/games/".to_string()), "{lines:?}");
        assert!(lines.contains(&String::new()));
        assert_eq!(wrap(&"x".repeat(45), 20).len(), 3);
    }

    #[test]
    fn the_page_fits_the_screen() {
        for line in [IMAGE_PROBLEM, UNPACK_FAILED, COPY_FAILED, PROBLEM_HINT] {
            assert!(line.len() <= LONGEST_TEXT, "{line:?}");
        }
        // The text stays inside its panel, and the buttons under it hold their labels
        // and don't overlap.
        assert!(TOP + LINES as f32 * PITCH <= PANEL_AREA[1] + PANEL_AREA[3]);
        for (button, labels) in [(COPY, [COPY_LABEL, COPIED_LABEL, COPY_FAILED_LABEL]), (BACK, ["Back"; 3])] {
            let [x, y, width, height] = BUTTONS[button];
            assert!(y >= PANEL_AREA[1] + PANEL_AREA[3] && y + height <= HINT_TOP);
            assert!(labels.iter().all(|label| font::NORMAL.text_width(label) <= width));
            assert_eq!(button_at(x + width / 2.0, y + height / 2.0), Some(button));
        }
        assert_eq!(button_at(WIDTH / 2.0, TOP), None);
    }
}
