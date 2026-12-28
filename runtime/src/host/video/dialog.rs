//! A yes or no question drawn over the game, for mods. It runs its own loop:
//! the last frame shown, dimmed, under a panel with the question and two
//! buttons, until the player answers. The game is stopped meanwhile, since the
//! mod that asks is waiting for the answer.
//!
//! The no button, on the right, is selected when it opens, so a stray press
//! keeps the game as it was. Left and right, Tab, the d-pad or the left stick
//! choose; Enter, Space or A answers with the selected button; Escape, B or
//! Start means no; the mouse selects by hovering and answers with a click.
//!
//! Everything answers on release, and only for a press made in the dialog, so
//! no half of a click or key reaches the game. Releases of keys and buttons
//! held when it opened, such as the Escape that asked, go to the game after
//! it closes, and so do the sticks' and triggers' last positions, so nothing
//! stays held there.

use super::*;

const PANEL_WIDTH: f32 = 460.0;
const PADDING: f32 = 20.0;
/// SDL's debug font is 8 by 8 pixels.
const GLYPH: f32 = 8.0;
const TITLE_SCALE: f32 = 2.0;
const LINE: f32 = 12.0;
const BUTTON_WIDTH: f32 = 160.0;
const BUTTON_HEIGHT: f32 = 32.0;
const BUTTON_GAP: f32 = 40.0;
const STICK_PRESS: f32 = 0.5;
const STICK_RELEASE: f32 = 0.3;
const YES: usize = 0;
const NO: usize = 1;

const KEY_RETURN: u32 = 13;
const KEY_ESCAPE: u32 = 27;
const KEY_TAB: u32 = 9;
const KEY_SPACE: u32 = 32;
const KEY_RIGHT: u32 = 0x4000_004f;
const KEY_LEFT: u32 = 0x4000_0050;
const KEY_DOWN: u32 = 0x4000_0051;
const KEY_UP: u32 = 0x4000_0052;
const KEY_KEYPAD_ENTER: u32 = 0x4000_0058;
const MOUSE_LEFT: u8 = 1;
const BUTTON_SOUTH: u8 = gamepad::BUTTON_SOUTH;
const BUTTON_EAST: u8 = gamepad::BUTTON_EAST;
const BUTTON_START: u8 = gamepad::BUTTON_START;
const BUTTON_DPAD_UP: u8 = 11;
const BUTTON_DPAD_DOWN: u8 = 12;
const BUTTON_DPAD_LEFT: u8 = 13;
const BUTTON_DPAD_RIGHT: u8 = 14;
const AXES: usize = 6;

/// Where the panel's parts go, in game pixels.
struct Layout {
    panel: [f32; 4],
    title: (f32, f32),
    lines: Vec<(f32, f32, CString)>,
    buttons: [[f32; 4]; 2],
}

/// Breaks the text into lines of at most `width` characters, at spaces.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// The debug font has only ASCII.
fn printable(text: &str) -> CString {
    CString::new(text.chars().map(|c| if c.is_ascii_graphic() || c == ' ' { c } else { '?' }).collect::<String>()).unwrap()
}

/// With no second label, the box is a message with one button in the middle.
fn layout(title: &str, text: &str, single: bool) -> Layout {
    let columns = ((PANEL_WIDTH - 2.0 * PADDING) / GLYPH) as usize;
    let wrapped = wrap(text, columns);
    let title_height = GLYPH * TITLE_SCALE;
    let height = PADDING + title_height + PADDING + wrapped.len() as f32 * LINE + PADDING + BUTTON_HEIGHT + PADDING;
    let left = (WIDTH as f32 - PANEL_WIDTH) / 2.0;
    let top = ((HEIGHT as f32 - height) / 2.0).floor();
    let centre = WIDTH as f32 / 2.0;
    let title_width = title.chars().count() as f32 * GLYPH * TITLE_SCALE;
    let text_top = top + PADDING + title_height + PADDING;
    let lines = wrapped
        .iter()
        .enumerate()
        .map(|(row, line)| (left + PADDING, text_top + row as f32 * LINE, printable(line)))
        .collect();
    let button_top = text_top + wrapped.len() as f32 * LINE + PADDING;
    let first = centre - BUTTON_GAP / 2.0 - BUTTON_WIDTH;
    let buttons = if single {
        [[centre - BUTTON_WIDTH / 2.0, button_top, BUTTON_WIDTH, BUTTON_HEIGHT], [0.0; 4]]
    } else {
        [[first, button_top, BUTTON_WIDTH, BUTTON_HEIGHT], [centre + BUTTON_GAP / 2.0, button_top, BUTTON_WIDTH, BUTTON_HEIGHT]]
    };
    Layout { panel: [left, top, PANEL_WIDTH, height], title: ((centre - title_width / 2.0).max(left + PADDING), top + PADDING), lines, buttons }
}

fn inside(rect: &[f32; 4], x: f32, y: f32) -> bool {
    x >= rect[0] && x < rect[0] + rect[2] && y >= rect[1] && y < rect[1] + rect[3]
}

fn button_at(layout: &Layout, x: f32, y: f32) -> Option<usize> {
    layout.buttons.iter().position(|rect| inside(rect, x, y))
}

impl Video {
    fn draw_dialog(&self, layout: &Layout, title: &CString, labels: &[CString; 2], selected: usize) {
        unsafe {
            let r = self.renderer;
            if self.gl.is_some() {
                // With OpenGL this is drawn to the surface that goes over
                // the last frame.
                self.clear_overlay();
            } else {
                (self.set_color)(r, 0, 0, 0, 255);
                (self.render_clear)(r);
                (self.render_texture)(r, self.texture, std::ptr::null(), std::ptr::null());
            }
            (self.set_blend)(r, BLEND_ALPHA);
            (self.set_color)(r, 0, 0, 0, 150);
            let whole = [0.0, 0.0, WIDTH as f32, HEIGHT as f32];
            (self.fill_rect)(r, whole.as_ptr());
            (self.set_color)(r, 20, 24, 32, 235);
            (self.fill_rect)(r, layout.panel.as_ptr());
            let [x, y, w, h] = layout.panel;
            (self.set_color)(r, 150, 160, 180, 255);
            for (x1, y1, x2, y2) in [(x, y, x + w - 1.0, y), (x, y + h - 1.0, x + w - 1.0, y + h - 1.0), (x, y, x, y + h - 1.0), (x + w - 1.0, y, x + w - 1.0, y + h - 1.0)] {
                (self.draw_line)(r, x1, y1, x2, y2);
            }
            (self.set_color)(r, 255, 220, 120, 255);
            (self.set_scale)(r, TITLE_SCALE, TITLE_SCALE);
            (self.debug_text)(r, layout.title.0 / TITLE_SCALE, layout.title.1 / TITLE_SCALE, title.as_ptr());
            (self.set_scale)(r, 1.0, 1.0);
            (self.set_color)(r, 230, 230, 230, 255);
            for (x, y, line) in &layout.lines {
                (self.debug_text)(r, *x, *y, line.as_ptr());
            }
            for (index, rect) in layout.buttons.iter().enumerate() {
                if rect[2] == 0.0 {
                    continue;
                }
                let chosen = index == selected;
                if chosen {
                    (self.set_color)(r, 230, 180, 70, 255);
                } else {
                    (self.set_color)(r, 60, 66, 82, 255);
                }
                (self.fill_rect)(r, rect.as_ptr());
                let label = &labels[index];
                let width = label.as_bytes().len() as f32 * GLYPH;
                let (text_x, text_y) = (rect[0] + (rect[2] - width) / 2.0, rect[1] + (rect[3] - GLYPH) / 2.0);
                if chosen {
                    (self.set_color)(r, 20, 20, 20, 255);
                } else {
                    (self.set_color)(r, 230, 230, 230, 255);
                }
                (self.debug_text)(r, text_x.floor(), text_y.floor(), label.as_ptr());
            }
            (self.set_blend)(r, BLEND_NONE);
            if self.gl.is_none() {
                (self.render_present)(r);
            }
        }
    }
}

/// Where the menus' art is: in the game folder, or on the disc.
const MENU_ART: [&str; 2] = ["DATA\\MENU\\GFX\\", "D:\\EXTREME\\DATA\\MENU\\GFX\\"];

/// The box in the look of the game's menus (`menu_art`), one picture for
/// each answer chosen, or None when the game's art can't be read.
struct ArtBox {
    textures: [Pointer; 2],
    place: [f32; 4],
    buttons: [[f32; 4]; 2],
}

fn read_menu_art(cpu: &Cpu, name: &str) -> Option<Vec<u8>> {
    MENU_ART.iter().find_map(|folder| std::fs::read(crate::host::game_path(cpu, &format!("{folder}{name}"))).ok())
}

impl Video {
    fn art_box(&self, art: &menu_art::MenuArt, title: &str, text: &str, labels: [&str; 2]) -> Option<ArtBox> {
        let mut textures = [std::ptr::null_mut(); 2];
        let mut drawn = None;
        for (selected, slot) in textures.iter_mut().enumerate() {
            let box_drawn = menu_art::draw(art, title, text, labels, selected);
            let image = &box_drawn.image;
            unsafe {
                let texture = (self.create_texture)(self.renderer, PIXELFORMAT_ARGB8888, TEXTUREACCESS_STATIC, image.width as c_int, image.height as c_int);
                if texture.is_null() {
                    return None;
                }
                (self.update_texture)(texture, std::ptr::null(), image.pixels.as_ptr() as *const c_void, (image.width * 4) as c_int);
                (self.set_texture_blend)(texture, BLEND_ALPHA);
                *slot = texture;
            }
            drawn = Some(box_drawn);
        }
        let drawn = drawn?;
        Some(ArtBox { textures, place: drawn.place, buttons: drawn.buttons })
    }

    /// A small white arrow with a dark edge, as the game's own pointer
    /// (drawn here, not taken from the game), its tip at `x`, `y`.
    fn draw_pointer(&self, x: f32, y: f32) {
        const ROWS: usize = 12;
        unsafe {
            let r = self.renderer;
            for (colour, grow) in [((0u8, 0u8, 0u8), 1.0f32), ((255, 255, 255), 0.0)] {
                (self.set_color)(r, colour.0, colour.1, colour.2, 255);
                for row in 0..ROWS {
                    // The arrow widens a pixel a row, to 8, and its last
                    // rows narrow into the tail.
                    let width = if row < 9 { row as f32 + 1.0 } else { 3.0 };
                    let left = if row < 9 { 0.0 } else { (row - 7) as f32 };
                    let rect = [x + left - grow, y + row as f32 - grow, width + 2.0 * grow, 1.0 + 2.0 * grow];
                    (self.fill_rect)(r, rect.as_ptr());
                }
            }
        }
    }

    fn draw_art(&self, art: &ArtBox, selected: usize, pointer: Option<(f32, f32)>) {
        unsafe {
            let r = self.renderer;
            if self.gl.is_some() {
                self.clear_overlay();
            } else {
                (self.set_color)(r, 0, 0, 0, 255);
                (self.render_clear)(r);
                (self.render_texture)(r, self.texture, std::ptr::null(), std::ptr::null());
            }
            (self.set_blend)(r, BLEND_ALPHA);
            (self.set_color)(r, 0, 0, 0, 150);
            let whole = [0.0, 0.0, WIDTH as f32, HEIGHT as f32];
            (self.fill_rect)(r, whole.as_ptr());
            (self.render_texture)(r, art.textures[selected], std::ptr::null(), art.place.as_ptr() as *const c_void);
            if let Some((x, y)) = pointer {
                self.draw_pointer(x, y);
            }
            (self.set_blend)(r, BLEND_NONE);
            if self.gl.is_none() {
                (self.render_present)(r);
            }
        }
    }

    fn drop_art(&self, art: Option<ArtBox>) {
        for texture in art.into_iter().flat_map(|art| art.textures) {
            if !texture.is_null() {
                unsafe { (self.destroy_texture)(texture) };
            }
        }
    }
}

const PIXELFORMAT_ARGB8888: u32 = 0x1636_2004;
const TEXTUREACCESS_STATIC: c_int = 0;

/// What the dialog saw pressed, so it answers only to its own presses and
/// hands the rest to the game.
#[derive(Default)]
struct Held {
    keys: Vec<u32>,
    mouse: u32,
    pad: u32,
    /// The left stick past the threshold, left or right, for one step a push.
    stick: bool,
}

/// The drawn pointer moved by the mouse's movement, in game pixels, kept on
/// the 640x480 picture as the game keeps its own.
fn moved(at: (f32, f32), dx: f32, dy: f32) -> (f32, f32) {
    ((at.0 + dx).clamp(0.0, 639.99), (at.1 + dy).clamp(0.0, 479.99))
}

/// Where a click lands: at the drawn pointer when it follows the mouse's
/// movement, else where the event says.
fn clicked_at(drawn: bool, pointer: Option<(f32, f32)>, event: &Event) -> (f32, f32) {
    match pointer {
        Some(at) if drawn => at,
        _ => (event.f32_at(28), event.f32_at(32)),
    }
}

/// Draws the question over the last frame and leaves it there, for scripted runs.
pub(super) fn show_once(cpu: &mut Cpu, title: &str, text: &str, yes: &str, no: &str) {
    let art = menu_art::MenuArt::load(|name| read_menu_art(cpu, name));
    let (x, y) = (cpu.host.pointer.0 as i32, cpu.host.pointer.1);
    let Some(video) = cpu.host.video.as_mut() else { return };
    let selected = if no.is_empty() { YES } else { NO };
    // As `run` shows it: the drawn pointer where the game's is.
    let pointer = video.captured.then_some((x as f32 + 0.5, y as f32 + 0.5));
    match art.as_ref().and_then(|art| video.art_box(art, title, text, [yes, no])) {
        Some(art_box) => {
            video.draw_art(&art_box, selected, pointer);
            video.drop_art(Some(art_box));
        }
        None => video.draw_dialog(&layout(title, text, no.is_empty()), &printable(title), &[printable(yes), printable(no)], selected),
    }
    video.present_gl(Picture::Last, true);
    video.shown_frame = None;
    // The game draws over it at once, so the picture is taken here.
    if let Some((width, height, pixels)) = video.window_picture() {
        let path = format!("{}/question.png", cpu.host.script.output);
        crate::host::script::write_png(&path, width, height, &pixels);
        println!("question saved as question.png");
    }
}

pub(super) fn run(cpu: &mut Cpu, title: &str, text: &str, yes: &str, no: &str) -> bool {
    let art = menu_art::MenuArt::load(|name| read_menu_art(cpu, name));
    let mut video = cpu.host.video.take().unwrap();
    let single = no.is_empty();
    let mut layout = layout(title, text, single);
    let art_box = art.as_ref().and_then(|art| video.art_box(art, title, text, [yes, no]));
    if let Some(art_box) = &art_box {
        layout.buttons = art_box.buttons;
    }
    let title = printable(title);
    let labels = [printable(yes), printable(no)];
    // The game draws its own pointer and hides the system's. The box in the
    // menus' look draws one like the game's (user, 2026-11-29: "the mouse
    // cursor of the message is different than the games cursor"); the plain
    // box shows the system's. A DOS game holds the mouse in the window and
    // moves its pointer by the mouse's movement: the drawn pointer does the
    // same, from where the game's is, so it shows at once and nothing jumps
    // (user, 2026-12-15: the cursor was gone while the reset message showed).
    let drawn = art_box.is_some() && video.captured;
    // Where the drawn pointer is, in game pixels: from the start when it
    // follows the game's, else once the mouse moves.
    let mut pointer: Option<(f32, f32)> = None;
    if drawn {
        let (x, y) = ((cpu.host.pointer.0 as i32).clamp(0, 639), cpu.host.pointer.1);
        pointer = Some((x as f32 + 0.5, y as f32 + 0.5));
        unsafe { (video.set_relative)(video.window, true) };
        video.relative = true;
    } else {
        unsafe {
            (video.set_relative)(video.window, false);
            if art_box.is_none() {
                (video.show_cursor)();
            }
        }
        video.relative = false;
    }
    let mut selected = NO;
    let mut held = Held::default();
    // Events for the game once the dialog closes, and the axes' last values.
    let mut later: Vec<Event> = Vec::new();
    let mut axes: [Option<Event>; AXES] = Default::default();
    let mut mouse_on: Option<usize> = None;
    // The sticks move the drawn pointer as they move the game's in its menus
    // (user, 2026-12-15: "the controller does not work (as mouse)").
    let mut sticks = cpu.host.pad.sticks;
    let mut last = Instant::now();
    let answer = 'dialog: loop {
        let mut event = Event([0; 128]);
        while unsafe { (video.poll_event)(&mut event) } {
            video.convert(&mut event);
            match event.u32_at(0) {
                EVENT_QUIT => super::super::closing::at_once(),
                EVENT_GAMEPAD_ADDED => unsafe {
                    (video.open_gamepad)(event.u32_at(16));
                },
                EVENT_MOUSE_MOTION => {
                    let (x, y) = match pointer {
                        Some(at) if drawn => moved(at, event.f32_at(36), event.f32_at(40)),
                        _ => (event.f32_at(28), event.f32_at(32)),
                    };
                    pointer = Some((x, y));
                    if let Some(index) = button_at(&layout, x, y) {
                        selected = index;
                    }
                }
                EVENT_MOUSE_BUTTON_DOWN => {
                    let button = event.0[24];
                    held.mouse |= 1 << (button & 31);
                    if button == MOUSE_LEFT {
                        let (x, y) = clicked_at(drawn, pointer, &event);
                        mouse_on = button_at(&layout, x, y);
                        if let Some(index) = mouse_on {
                            selected = index;
                        }
                    }
                }
                EVENT_MOUSE_BUTTON_UP => {
                    let button = event.0[24];
                    let bit = 1 << (button & 31);
                    if held.mouse & bit == 0 {
                        later.push(Event(event.0));
                        continue;
                    }
                    held.mouse &= !bit;
                    if button == MOUSE_LEFT {
                        let (x, y) = clicked_at(drawn, pointer, &event);
                        let on = button_at(&layout, x, y);
                        if on.is_some() && on == mouse_on {
                            break 'dialog on == Some(YES);
                        }
                        mouse_on = None;
                    }
                }
                EVENT_KEY_DOWN => {
                    let key = event.u32_at(28);
                    if event.0[37] != 0 {
                        continue; // A repeat.
                    }
                    if crate::host::hotkeys::is_window_key(key) {
                        cpu.host.video = Some(video);
                        handle_event(cpu, &event);
                        video = cpu.host.video.take().unwrap();
                        continue;
                    }
                    if !held.keys.contains(&key) {
                        held.keys.push(key);
                    }
                    match key {
                        KEY_LEFT => selected = YES,
                        KEY_RIGHT => selected = NO,
                        KEY_TAB | KEY_UP | KEY_DOWN => selected = 1 - selected,
                        _ => {}
                    }
                }
                EVENT_KEY_UP => {
                    let key = event.u32_at(28);
                    let Some(at) = held.keys.iter().position(|k| *k == key) else {
                        later.push(Event(event.0));
                        continue;
                    };
                    held.keys.swap_remove(at);
                    match key {
                        KEY_RETURN | KEY_KEYPAD_ENTER | KEY_SPACE => break 'dialog selected == YES,
                        KEY_ESCAPE => break 'dialog false,
                        _ => {}
                    }
                }
                EVENT_GAMEPAD_BUTTON_DOWN => {
                    let button = event.0[20];
                    held.pad |= 1 << (button & 31);
                    match button {
                        BUTTON_DPAD_LEFT => selected = YES,
                        BUTTON_DPAD_RIGHT => selected = NO,
                        BUTTON_DPAD_UP | BUTTON_DPAD_DOWN => selected = 1 - selected,
                        _ => {}
                    }
                }
                EVENT_GAMEPAD_BUTTON_UP => {
                    let button = event.0[20];
                    let bit = 1 << (button & 31);
                    if held.pad & bit == 0 {
                        later.push(Event(event.0));
                        continue;
                    }
                    held.pad &= !bit;
                    match button {
                        BUTTON_SOUTH => break 'dialog selected == YES,
                        BUTTON_EAST | BUTTON_START => break 'dialog false,
                        _ => {}
                    }
                }
                EVENT_GAMEPAD_AXIS => {
                    let axis = event.0[20] as usize;
                    let value = i16::from_le_bytes([event.0[24], event.0[25]]) as f32 / i16::MAX as f32;
                    if axis < 4 {
                        sticks[axis / 2][axis % 2] = value;
                    }
                    if axis == 0 && !drawn {
                        if !held.stick && value.abs() >= STICK_PRESS {
                            held.stick = true;
                            selected = if value < 0.0 { YES } else { NO };
                        } else if held.stick && value.abs() < STICK_RELEASE {
                            held.stick = false;
                        }
                    }
                    if axis < AXES {
                        axes[axis] = Some(Event(event.0));
                    }
                }
                EVENT_GAMEPAD_REMOVED => later.push(Event(event.0)),
                _ => {}
            }
        }
        let now = Instant::now();
        if let Some(at) = pointer.filter(|_| drawn) {
            let [dx, dy] = gamepad::pointer_motion(sticks, (now - last).as_secs_f32());
            if (dx, dy) != (0.0, 0.0) {
                let (x, y) = moved(at, dx, dy);
                pointer = Some((x, y));
                if let Some(index) = button_at(&layout, x, y) {
                    selected = index;
                }
            }
        }
        last = now;
        if single {
            // A message: its one button is always the chosen one.
            selected = YES;
        }
        match &art_box {
            Some(art_box) => video.draw_art(art_box, selected, pointer),
            None => video.draw_dialog(&layout, &title, &labels, selected),
        }
        video.present_gl(Picture::Last, true);
        if !video.vsync {
            std::thread::sleep(REFRESH);
        }
    };
    unsafe { (video.hide_cursor)() };
    if drawn {
        // The game's pointer follows to where the drawn one was, at the mouse
        // driver's next report, so it doesn't jump back.
        if let Some((x, y)) = pointer {
            cpu.host.pointer = (x as u32, y as u32);
        }
    } else if video.captured {
        // Hold the mouse in the window again, as before the box.
        unsafe { (video.set_relative)(video.window, true) };
        video.relative = true;
        video.remainder = (0.0, 0.0);
    }
    video.drop_art(art_box);
    // The game's frame goes back on screen at its next swap or flip.
    video.shown_frame = None;
    cpu.host.video = Some(video);
    for event in later.iter().chain(axes.iter().flatten()) {
        handle_event(cpu, event);
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_at_spaces_within_the_width() {
        assert_eq!(wrap("one two three four", 9), ["one two", "three", "four"]);
        assert_eq!(wrap("  spaced   out  ", 20), ["spaced out"]);
        assert!(wrap("", 10).is_empty());
    }

    #[test]
    fn keeps_a_word_longer_than_a_line_whole() {
        assert_eq!(wrap("a verylongword b", 5), ["a", "verylongword", "b"]);
    }

    #[test]
    fn buttons_fit_inside_the_panel_and_the_screen() {
        let text = "Do you really want to give up? All your units will be lost, and so will the mission.";
        let layout = layout("Give up the mission?", text, false);
        let [x, y, w, h] = layout.panel;
        assert!(x >= 0.0 && y >= 0.0 && x + w <= WIDTH as f32 && y + h <= HEIGHT as f32);
        for button in &layout.buttons {
            assert!(button[0] >= x && button[0] + button[2] <= x + w);
            assert!(button[1] + button[3] <= y + h);
        }
        assert_eq!(button_at(&layout, layout.buttons[NO][0] + 1.0, layout.buttons[NO][1] + 1.0), Some(NO));
        assert_eq!(button_at(&layout, x + 1.0, y + 1.0), None);
        assert!(layout.lines.iter().all(|(_, _, line)| line.as_bytes().len() as f32 * GLYPH <= w - 2.0 * PADDING));
    }

    #[test]
    fn a_message_has_one_button_in_the_middle() {
        let layout = layout("Controller", "The controls are the disc's again.", true);
        let [x, _, w, _] = layout.panel;
        let ok = layout.buttons[YES];
        assert_eq!(ok[0] + ok[2] / 2.0, x + w / 2.0);
        assert_eq!(button_at(&layout, ok[0] + 1.0, ok[1] + 1.0), Some(YES));
        assert_eq!(layout.buttons[NO][2], 0.0);
    }

    #[test]
    fn the_drawn_pointer_moves_from_the_games_and_stays_on_the_picture() {
        assert_eq!(moved((300.5, 200.5), 10.0, -20.0), (310.5, 180.5));
        assert_eq!(moved((630.5, 5.5), 50.0, -50.0), (639.99, 0.0));
        // A click lands at the drawn pointer, not where the event says.
        let mut event = Event([0; 128]);
        event.set_f32(28, 1.0);
        event.set_f32(32, 2.0);
        assert_eq!(clicked_at(true, Some((320.0, 400.0)), &event), (320.0, 400.0));
        assert_eq!(clicked_at(false, Some((320.0, 400.0)), &event), (1.0, 2.0));
    }

    #[test]
    fn the_sticks_move_the_drawn_pointer_as_the_games() {
        // At rest, or within the dead zone, nothing moves.
        assert_eq!(gamepad::pointer_motion([[0.1, -0.1], [0.0, 0.0]], 0.05), [0.0, 0.0]);
        // The left stick fully right and down for 50 ms: 21 pixels each way.
        let [dx, dy] = gamepad::pointer_motion([[1.0, 1.0], [0.0, 0.0]], 0.05);
        assert!((dx - 21.0).abs() < 0.01 && (dy - 21.0).abs() < 0.01);
        // A stall doesn't throw the pointer across the screen.
        assert_eq!(gamepad::pointer_motion([[-1.0, 0.0], [0.0, 0.0]], 5.0), gamepad::pointer_motion([[-1.0, 0.0], [0.0, 0.0]], 0.1));
        assert!(gamepad::pointer_motion([[-1.0, 0.0], [0.0, 0.0]], 0.1)[0] < 0.0);
    }

    #[test]
    fn replaces_what_the_font_lacks() {
        assert_eq!(printable("Mission aufgeben?").as_bytes(), b"Mission aufgeben?");
        assert_eq!(printable("Größe").as_bytes(), b"Gr??e");
    }
}
