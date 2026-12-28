//! Shows a port's menu of options (`options_menu`) over the stopped game, and reads the mouse,
//! the keyboard and the controller for it.
//!
//! A press counts when it goes down, as the menu may be waiting for just that key. So that the
//! game sees no half of it, the menu closes once everything pressed in it has been let go.
//! What was held when it opened is let go in the game afterwards, as in `dialog`.
//!
//! A run with nobody there gives its presses in the script's step
//! `controls-menu:down,choose,key-12`:
//! `up`, `down`, `left`, `right`, `choose`, `erase`, `back`, `key-CODE` (DirectInput's, in hex),
//! `button-NUMBER`, `wheel-up`, `wheel-down`, and `shot-NAME` for a picture. That works without
//! a window too.

use super::*;
use crate::host::bindings::Input;
use crate::host::hotkeys;
use crate::host::options_menu::{Image, Menu, Press, Row, State};

const KEY_RETURN: u32 = 13;
const KEY_ESCAPE: u32 = 27;
const KEY_SPACE: u32 = 32;
const KEY_BACKSPACE: u32 = 8;
const KEY_DELETE: u32 = 127;
const KEY_RIGHT: u32 = 0x4000_004f;
const KEY_LEFT: u32 = 0x4000_0050;
const KEY_DOWN: u32 = 0x4000_0051;
const KEY_UP: u32 = 0x4000_0052;
const KEY_KEYPAD_ENTER: u32 = 0x4000_0058;
const MOUSE_LEFT: u8 = 1;
const MOUSE_RIGHT: u8 = 3;
const BUTTON_WEST: u8 = 2;
const BUTTON_DPAD_UP: u8 = 11;
const BUTTON_DPAD_DOWN: u8 = 12;
const BUTTON_DPAD_LEFT: u8 = 13;
const BUTTON_DPAD_RIGHT: u8 = 14;
const AXES: usize = 6;
const PIXELFORMAT_ARGB8888: u32 = 0x1636_2004;
const TEXTUREACCESS_STATIC: c_int = 0;
/// The menu closes at the latest this long after it was left, whatever is still held.
const LET_GO: Duration = Duration::from_millis(500);
const BEAT: u128 = 100;

/// What went down in the menu.
#[derive(Default)]
struct Held {
    keys: Vec<u32>,
    mouse: u32,
    pad: u32,
}

impl Held {
    fn nothing(&self) -> bool {
        self.keys.is_empty() && self.mouse == 0 && self.pad == 0
    }
}

/// A key that goes down: what it means for the menu, or a note why it means nothing.
fn key_press(key: u32, scancode: u32, waiting: bool) -> Result<Option<Press>, String> {
    let hotkey = hotkeys::action(key);
    if waiting {
        if key == KEY_ESCAPE {
            return Ok(Some(Press::Back));
        }
        if let Some(hotkey) = hotkey {
            return Err(format!("Hotkey {}: {}.", hotkeys::display_name(key), hotkeys::HOTKEYS[hotkey].label));
        }
        return Ok(crate::host::dinput::code_of_scancode(scancode).map(|code| Press::Given(Input::Key(code))));
    }
    if hotkey == Some(hotkeys::MENU) {
        return Ok(Some(Press::Back));
    }
    Ok(match key {
        KEY_UP => Some(Press::Up),
        KEY_DOWN => Some(Press::Down),
        KEY_LEFT => Some(Press::Left),
        KEY_RIGHT => Some(Press::Right),
        KEY_RETURN | KEY_KEYPAD_ENTER | KEY_SPACE => Some(Press::Choose),
        KEY_DELETE | KEY_BACKSPACE => Some(Press::Erase),
        KEY_ESCAPE => Some(Press::Back),
        _ => None,
    })
}

fn pad_press(button: u8) -> Option<Press> {
    match button {
        _ if hotkeys::action(hotkeys::pad(button)) == Some(hotkeys::MENU) => Some(Press::Back),
        BUTTON_DPAD_UP => Some(Press::Up),
        BUTTON_DPAD_DOWN => Some(Press::Down),
        BUTTON_DPAD_LEFT => Some(Press::Left),
        BUTTON_DPAD_RIGHT => Some(Press::Right),
        gamepad::BUTTON_SOUTH => Some(Press::Choose),
        BUTTON_WEST => Some(Press::Erase),
        gamepad::BUTTON_EAST | gamepad::BUTTON_START => Some(Press::Back),
        _ => None,
    }
}

/// A press of a script, by its name in the module's notes.
fn scripted_press(name: &str) -> Option<Press> {
    Some(match name {
        "up" => Press::Up,
        "down" => Press::Down,
        "left" => Press::Left,
        "right" => Press::Right,
        "choose" => Press::Choose,
        "erase" => Press::Erase,
        "back" => Press::Back,
        "wheel-up" => Press::Given(Input::WheelUp),
        "wheel-down" => Press::Given(Input::WheelDown),
        _ => match name.split_once('-')? {
            ("key", code) => Press::Given(Input::Key(usize::from_str_radix(code, 16).ok()?)),
            ("button", number) => Press::Given(Input::Button(number.parse().ok()?)),
            _ => return None,
        },
    })
}

/// The menu while it's open.
struct Open<'a> {
    menu: &'a mut dyn Menu,
    state: State,
    held: Held,
    /// The drawn pointer, on the game's 640x480 picture.
    pointer: (f32, f32),
    /// The size of the menu's own picture.
    size: (f32, f32),
    /// Since when the player has left it.
    left: Option<Instant>,
}

impl Open<'_> {
    fn press(&mut self, cpu: &mut Cpu, press: Press) {
        if self.left.is_some() {
            return;
        }
        let rows = self.menu.rows(cpu);
        if let Some(wish) = self.state.press(&rows, press) {
            match self.menu.act(cpu, wish) {
                Some(note) => self.state.note = note,
                None => self.left = Some(Instant::now()),
            }
            self.state.settle(&self.menu.rows(cpu));
        }
    }

    fn move_pointer(&mut self, cpu: &mut Cpu, dx: f32, dy: f32) {
        let (x, y) = self.pointer;
        self.pointer = ((x + dx).clamp(0.0, WIDTH as f32 - 1.0), (y + dy).clamp(0.0, HEIGHT as f32 - 1.0));
        if let Some((row, place)) = self.under_pointer(cpu).filter(|_| !self.state.waiting) {
            self.press(cpu, Press::At(row, place));
        }
    }

    fn under_pointer(&self, cpu: &Cpu) -> Option<(usize, usize)> {
        let (x, y) = (self.pointer.0 * self.size.0 / WIDTH as f32, self.pointer.1 * self.size.1 / HEIGHT as f32);
        self.menu.at(&self.menu.rows(cpu), x, y)
    }

    fn mouse_down(&mut self, cpu: &mut Cpu, button: u8) {
        match button {
            _ if self.state.waiting => self.press(cpu, Press::Given(Input::Button(button))),
            MOUSE_LEFT => {
                if let Some((row, place)) = self.under_pointer(cpu) {
                    self.press(cpu, Press::At(row, place));
                    self.press(cpu, Press::Choose);
                }
            }
            MOUSE_RIGHT => self.press(cpu, Press::Back),
            _ => {}
        }
    }

    fn wheel(&mut self, cpu: &mut Cpu, turned: f32) {
        if turned != 0.0 {
            let up = turned > 0.0;
            self.press(cpu, match (self.state.waiting, up) {
                (true, true) => Press::Given(Input::WheelUp),
                (true, false) => Press::Given(Input::WheelDown),
                (false, true) => Press::Up,
                (false, false) => Press::Down,
            });
        }
    }

    /// Something of the player's. `true` keeps the event for the game: it's the end of what
    /// was held before the menu opened.
    fn event(&mut self, cpu: &mut Cpu, event: &Event) -> bool {
        match event.u32_at(0) {
            EVENT_QUIT => {
                // The menu gives the game back, which then cleans up and ends.
                super::super::closing::window(cpu);
                self.left.get_or_insert_with(Instant::now);
            }
            EVENT_MOUSE_MOTION => self.move_pointer(cpu, event.f32_at(36), event.f32_at(40)),
            EVENT_MOUSE_WHEEL => self.wheel(cpu, event.f32_at(28)),
            EVENT_MOUSE_BUTTON_DOWN => {
                self.held.mouse |= 1 << (event.0[24] & 31);
                self.mouse_down(cpu, event.0[24]);
            }
            EVENT_MOUSE_BUTTON_UP => {
                let bit = 1 << (event.0[24] & 31);
                if self.held.mouse & bit == 0 {
                    return true;
                }
                self.held.mouse &= !bit;
            }
            EVENT_KEY_DOWN if event.0[37] != 0 => {} // A repeat.
            EVENT_KEY_DOWN => {
                let key = event.u32_at(28);
                if !self.state.waiting && hotkeys::is_window_key(key) {
                    handle_event(cpu, event);
                    return false;
                }
                if !self.held.keys.contains(&key) {
                    self.held.keys.push(key);
                }
                match key_press(key, event.u32_at(24), self.state.waiting) {
                    Ok(Some(press)) => self.press(cpu, press),
                    Ok(None) => {}
                    Err(note) => self.state.note = note,
                }
            }
            EVENT_KEY_UP => {
                let key = event.u32_at(28);
                let Some(at) = self.held.keys.iter().position(|held| *held == key) else { return true };
                self.held.keys.swap_remove(at);
            }
            EVENT_GAMEPAD_BUTTON_DOWN => {
                self.held.pad |= 1 << (event.0[20] & 31);
                if let Some(press) = pad_press(event.0[20]) {
                    self.press(cpu, press);
                }
            }
            EVENT_GAMEPAD_BUTTON_UP => {
                let bit = 1 << (event.0[20] & 31);
                if self.held.pad & bit == 0 {
                    return true;
                }
                self.held.pad &= !bit;
            }
            EVENT_GAMEPAD_ADDED => handle_event(cpu, event),
            EVENT_GAMEPAD_REMOVED => return true,
            _ => {}
        }
        false
    }
}

/// What the player did since the last look.
fn events(cpu: &mut Cpu) -> Vec<Event> {
    let mut events = Vec::new();
    let Some(video) = cpu.host.video.as_mut() else { return events };
    let mut event = Event([0; 128]);
    while unsafe { (video.poll_event)(&mut event) } {
        video.convert(&mut event);
        events.push(Event(event.0));
    }
    events
}

/// The menu's picture and pointer as SDL's textures.
struct Textures {
    picture: Pointer,
    pointer: Pointer,
    pointer_size: (f32, f32),
    size: (usize, usize),
}

impl Video {
    fn texture_of(&self, image: &Image) -> Pointer {
        unsafe {
            let texture = (self.create_texture)(self.renderer, PIXELFORMAT_ARGB8888, TEXTUREACCESS_STATIC, image.width as c_int, image.height as c_int);
            if !texture.is_null() {
                (self.update_texture)(texture, std::ptr::null(), image.pixels.as_ptr() as *const c_void, (image.width * 4) as c_int);
                (self.set_texture_blend)(texture, BLEND_ALPHA);
            }
            texture
        }
    }

    fn show_options(&mut self, textures: &Textures, at: (f32, f32)) {
        // With OpenGL this goes to the surface over the last frame, which has the game's own
        // columns. The window's renderer has the whole canvas.
        let (left, height) = if self.gl.is_some() { (0.0, HEIGHT as f32) } else { (((self.canvas - WIDTH) / 2) as f32, self.logical_height as f32) };
        let (across, down) = (WIDTH as f32 / textures.size.0 as f32, height / textures.size.1 as f32);
        let whole = [left, 0.0, WIDTH as f32, height];
        let arrow = [left + at.0, at.1 * height / HEIGHT as f32, textures.pointer_size.0 * across, textures.pointer_size.1 * down];
        unsafe {
            let r = self.renderer;
            if self.gl.is_some() {
                self.clear_overlay();
            } else {
                (self.set_color)(r, 0, 0, 0, 255);
                (self.render_clear)(r);
                (self.render_texture)(r, self.texture, std::ptr::null(), std::ptr::null());
            }
            (self.render_texture)(r, textures.picture, std::ptr::null(), whole.as_ptr() as *const c_void);
            (self.render_texture)(r, textures.pointer, std::ptr::null(), arrow.as_ptr() as *const c_void);
            if self.gl.is_none() {
                (self.render_present)(r);
            }
        }
        self.present_gl(Picture::Last, true);
    }
}

fn save_picture(cpu: &mut Cpu, image: &Image, name: &str) {
    let path = |name: &str| format!("{}/{name}.png", cpu.host.script.output);
    let (menu, window) = (path(name), path(&format!("{name}-window")));
    let pixels: Vec<u8> = image.pixels.iter().flat_map(|pixel| [(pixel >> 16) as u8, (pixel >> 8) as u8, *pixel as u8]).collect();
    crate::host::script::write_png(&menu, image.width as u32, image.height as u32, &pixels);
    if let Some((width, height, pixels)) = cpu.host.video.as_mut().and_then(|video| video.window_picture()) {
        crate::host::script::write_png(&window, width, height, &pixels);
    }
    println!("menu saved as {name}.png");
}

pub fn run(cpu: &mut Cpu, menu: &mut dyn Menu, script: Option<&str>) {
    let mut script: Option<VecDeque<&str>> = script.map(|presses| presses.split(',').filter(|press| !press.is_empty()).collect());
    let opened = Instant::now();
    let (x, y) = cpu.host.pointer;
    let mut open = Open {
        menu,
        state: State::default(),
        held: Held::default(),
        pointer: ((x as i32).clamp(0, WIDTH - 1) as f32, (y as i32).clamp(0, HEIGHT - 1) as f32),
        size: (WIDTH as f32, HEIGHT as f32),
        left: None,
    };
    if let Some(video) = cpu.host.video.as_mut() {
        unsafe { (video.set_relative)(video.window, true) };
        video.relative = true;
    }
    let mut textures: Option<Textures> = None;
    let mut drawn: Option<(Vec<Row>, State, usize)> = None;
    let mut later: Vec<Event> = Vec::new();
    let mut axes: [Option<Event>; AXES] = Default::default();
    let mut sticks = cpu.host.pad.sticks;
    let mut last = opened;
    loop {
        for event in events(cpu) {
            if event.u32_at(0) == EVENT_GAMEPAD_AXIS {
                let axis = event.0[20] as usize;
                if axis < 4 {
                    sticks[axis / 2][axis % 2] = i16::from_le_bytes([event.0[24], event.0[25]]) as f32 / i16::MAX as f32;
                }
                if axis < AXES {
                    axes[axis] = Some(event);
                }
            } else if open.event(cpu, &event) {
                later.push(event);
            }
        }
        let now = Instant::now();
        let [dx, dy] = gamepad::pointer_motion(sticks, (now - last).as_secs_f32());
        last = now;
        if (dx, dy) != (0.0, 0.0) {
            open.move_pointer(cpu, dx, dy);
        }

        let wanted = (open.menu.rows(cpu), open.state.clone(), (opened.elapsed().as_millis() / BEAT) as usize);
        let step = script.as_mut().map(|script| script.pop_front());
        let shot = step.flatten().and_then(|step| step.strip_prefix("shot-"));
        if drawn.as_ref() != Some(&wanted) || shot.is_some() {
            let image = open.menu.draw(&wanted.0, &wanted.1, wanted.2);
            open.size = (image.width as f32, image.height as f32);
            if let Some(video) = cpu.host.video.as_ref() {
                match &textures {
                    Some(textures) if textures.size == (image.width, image.height) => unsafe {
                        (video.update_texture)(textures.picture, std::ptr::null(), image.pixels.as_ptr() as *const c_void, (image.width * 4) as c_int);
                    },
                    _ => {
                        let arrow = open.menu.pointer();
                        textures = Some(Textures {
                            picture: video.texture_of(&image),
                            pointer: video.texture_of(arrow),
                            pointer_size: (arrow.width as f32, arrow.height as f32),
                            size: (image.width, image.height),
                        });
                    }
                }
            }
            if let (Some(video), Some(textures)) = (cpu.host.video.as_mut(), &textures) {
                video.show_options(textures, open.pointer);
            }
            if let Some(name) = shot {
                save_picture(cpu, &image, name);
            }
            drawn = Some(wanted);
        } else if let (Some(video), Some(textures)) = (cpu.host.video.as_mut(), &textures) {
            video.show_options(textures, open.pointer);
        }
        match step {
            Some(Some(step)) if shot.is_none() => match scripted_press(step) {
                Some(press) => open.press(cpu, press),
                None => println!("no press {step} in the menu"),
            },
            Some(None) => break,
            _ => {}
        }
        if open.left.is_some_and(|since| open.held.nothing() || since.elapsed() > LET_GO) {
            break;
        }
        if cpu.host.video.as_ref().is_some_and(|video| !video.vsync) {
            std::thread::sleep(REFRESH);
        }
    }
    if let Some(video) = cpu.host.video.as_mut() {
        if let Some(textures) = textures {
            for texture in [textures.picture, textures.pointer] {
                if !texture.is_null() {
                    unsafe { (video.destroy_texture)(texture) };
                }
            }
        }
        unsafe {
            (video.hide_cursor)();
            (video.set_relative)(video.window, video.captured);
        }
        video.relative = video.captured;
        video.remainder = (0.0, 0.0);
        // The game's frame goes back on screen at its next swap or flip.
        video.shown_frame = None;
        for event in later.iter().chain(axes.iter().flatten()) {
            handle_event(cpu, event);
        }
    }
    crate::host::pc::resume(cpu);
    crate::host::controller::resume(cpu);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCANCODE_W: u32 = 26;
    const KEY_F10: u32 = 0x4000_0043;
    const KEY_F12: u32 = 0x4000_0045;

    #[test]
    fn keys_move_in_the_menu_and_are_taken_while_it_waits() {
        let _list = hotkeys::list_lock();
        hotkeys::reset();
        assert_eq!(key_press(KEY_UP, 82, false), Ok(Some(Press::Up)));
        assert_eq!(key_press('w' as u32, SCANCODE_W, false), Ok(None));
        assert_eq!(key_press('w' as u32, SCANCODE_W, true), Ok(Some(Press::Given(Input::Key(0x11)))));
        // The arrows and Enter can be given too, but not Escape.
        assert_eq!(key_press(KEY_UP, 82, true), Ok(Some(Press::Given(Input::Key(0xc8)))));
        assert_eq!(key_press(KEY_ESCAPE, 41, true), Ok(Some(Press::Back)));
    }

    #[test]
    fn the_ports_own_keys_stay_the_ports() {
        let _list = hotkeys::list_lock();
        hotkeys::reset();
        assert_eq!(key_press(KEY_F12, 69, false), Ok(Some(Press::Back)));
        for key in [KEY_F10, KEY_F12] {
            assert!(key_press(key, 67, true).is_err());
        }
    }

    #[test]
    fn a_script_names_every_press() {
        let names = ["up", "down", "left", "right", "choose", "erase", "back"];
        let presses = [Press::Up, Press::Down, Press::Left, Press::Right, Press::Choose, Press::Erase, Press::Back];
        assert_eq!(names.map(scripted_press), presses.map(Some));
        assert_eq!(scripted_press("key-2f"), Some(Press::Given(Input::Key(0x2f))));
        assert_eq!(scripted_press("button-4"), Some(Press::Given(Input::Button(4))));
        assert_eq!(scripted_press("wheel-up"), Some(Press::Given(Input::WheelUp)));
        assert_eq!(["", "key", "key-x", "jump"].map(scripted_press), [None; 4]);
    }
}
