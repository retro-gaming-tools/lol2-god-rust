//! A controller, working as a mouse. Strategy games like these have too many
//! buttons on screen to map to a controller's, so the left stick moves the
//! pointer, the right stick moves it slowly for small targets, and buttons or
//! triggers click. The game only ever sees mouse messages and keys.
//!
//! In a DOS program, Lands of Lore II, its buttons and sticks have their own
//! meaning: see `controller`. The PC's game port still answers as a centred
//! joystick, for a program that asks it.

use crate::cpu::Cpu;
use std::time::Instant;

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
pub(crate) const MK_LBUTTON: u32 = 1;
pub(crate) const MK_RBUTTON: u32 = 2;

/// The game port's answer, in reads after a write: a centred stick's, and
/// how far a full tilt moves it either way. Reads run far faster than on a
/// PC of the time, so these are a period stick's counts, not its time.
const PORT_CENTRE: f32 = 500.0;
const PORT_SPAN: f32 = 400.0;
pub const AXIS_LEFT_TRIGGER: u8 = 4;
pub const AXIS_RIGHT_TRIGGER: u8 = 5;
const TRIGGER_PRESS: f32 = 0.5;
const TRIGGER_RELEASE: f32 = 0.3;
pub const BUTTON_SOUTH: u8 = 0;
pub const BUTTON_EAST: u8 = 1;
pub const BUTTON_START: u8 = 6;
const BUTTON_BACK: u8 = 4;
/// Whether the game asks in German ("J/N"), from its `LANGUAGE=` setting.
pub static GERMAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const BUTTON_DPAD_UP: u8 = 11;
const BUTTON_DPAD_DOWN: u8 = 12;
const BUTTON_DPAD_LEFT: u8 = 13;
const BUTTON_DPAD_RIGHT: u8 = 14;
const KEY_ESCAPE: u32 = 0x1b;
const KEY_LEFT: u32 = 0x25;
const KEY_UP: u32 = 0x26;
const KEY_RIGHT: u32 = 0x27;
const KEY_DOWN: u32 = 0x28;

const SCREEN_BOTTOM: i32 = 479;
/// Worn sticks don't quite centre, so small readings count as none.
pub(crate) const DEAD_ZONE: f32 = 0.18;
/// Pixels a second at full tilt, for the left stick and the right stick.
const SPEEDS: [f32; 2] = [420.0, 90.0];
/// Longer gaps are a stall, which shouldn't throw the pointer across the screen.
const LONGEST_STEP: f32 = 0.1;

pub struct Pad {
    /// Each stick's x and y, from -1 to 1.
    pub sticks: [[f32; 2]; 2],
    /// Whether the left and right triggers are pressed.
    triggers: [bool; 2],
    last: Instant,
    /// Fractions of a pixel carried over, so slow movement still moves.
    leftover: [f32; 2],
    /// Mouse buttons the controller holds, as `MK_LBUTTON` and `MK_RBUTTON`.
    pub held: u32,
    /// Reads of the game port since the program last wrote to it.
    port_reads: u32,
    /// What it does in Lands of Lore II.
    pub controller: super::controller::Controller,
}

impl Default for Pad {
    fn default() -> Pad {
        Pad { sticks: [[0.0; 2]; 2], triggers: [false; 2], last: Instant::now(), leftover: [0.0; 2], held: 0, port_reads: 0, controller: Default::default() }
    }
}

/// A program's calibration for these counts, as `min@centre@max`.
pub fn port_calibration() -> String {
    format!("{}@{}@{}", (PORT_CENTRE - PORT_SPAN) as u32, PORT_CENTRE as u32, (PORT_CENTRE + PORT_SPAN) as u32)
}

/// A write to the game port starts timing the axes again.
pub fn game_port_write(cpu: &mut Cpu) {
    cpu.host.pad.port_reads = 0;
}

/// A read of the game port: bits 0 to 3 stay set while each axis is still
/// timing, the first stick's x and y and then the second's, and bits 4 to 7
/// are its buttons, clear while held. The sticks stay centred.
pub fn game_port_read(cpu: &mut Cpu) -> u32 {
    let pad = &mut cpu.host.pad;
    let timing = (pad.port_reads as f32) < PORT_CENTRE;
    pad.port_reads = pad.port_reads.saturating_add(1);
    if timing { 0xff } else { 0xf0 }
}

/// Past the dead zone, a squared curve gives fine control near the centre.
pub(crate) fn curve(value: f32) -> f32 {
    let beyond = ((value.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).clamp(0.0, 1.0);
    value.signum() * beyond * beyond
}

/// Records an axis, numbered as SDL does: left x and y, right x and y, then the
/// left and right triggers.
pub fn set_axis(cpu: &mut Cpu, axis: u8, value: f32) {
    match axis {
        0..=3 => cpu.host.pad.sticks[(axis / 2) as usize][(axis % 2) as usize] = value,
        AXIS_LEFT_TRIGGER if cpu.host.timers.dos => set_trigger(cpu, 0, super::controller::LEFT_TRIGGER, value),
        AXIS_RIGHT_TRIGGER if cpu.host.timers.dos => set_trigger(cpu, 1, super::controller::RIGHT_TRIGGER, value),
        AXIS_LEFT_TRIGGER => set_trigger(cpu, 0, BUTTON_EAST, value),
        AXIS_RIGHT_TRIGGER => set_trigger(cpu, 1, BUTTON_SOUTH, value),
        _ => {}
    }
}

/// A trigger is a button with two thresholds, so a finger resting near one
/// doesn't click over and over.
fn set_trigger(cpu: &mut Cpu, index: usize, button: u8, value: f32) {
    let held = cpu.host.pad.triggers[index];
    let down = value >= if held { TRIGGER_RELEASE } else { TRIGGER_PRESS };
    if down != held {
        cpu.host.pad.triggers[index] = down;
        set_button(cpu, button, down);
    }
}

/// How far the sticks move the pointer in `elapsed` seconds, in pixels, x
/// and y: the left stick fast, the right one for fine aiming. Also the
/// port's message box (`video::dialog`) moves its drawn pointer by it.
pub(crate) fn pointer_motion(sticks: [[f32; 2]; 2], elapsed: f32) -> [f32; 2] {
    let elapsed = elapsed.min(LONGEST_STEP);
    [0, 1].map(|axis| (0..2).map(|stick| curve(sticks[stick][axis]) * SPEEDS[stick] * elapsed).sum())
}

/// Moves the pointer for the time since the last call, and what a DOS game's
/// controller does over time.
pub fn advance(cpu: &mut Cpu) {
    let pad = &mut cpu.host.pad;
    let now = Instant::now();
    let elapsed = (now - pad.last).as_secs_f32().min(LONGEST_STEP);
    pad.last = now;
    if cpu.host.timers.dos {
        super::controller::advance(cpu, elapsed);
    } else {
        let sticks = pad.sticks;
        move_pointer(cpu, sticks, elapsed);
    }
}

/// Moves the pointer by two sticks, the first fast and the second slow. Whether it moved.
pub(crate) fn move_pointer(cpu: &mut Cpu, sticks: [[f32; 2]; 2], elapsed: f32) -> bool {
    let pad = &mut cpu.host.pad;
    let mut whole = [0i32; 2];
    let wanted = pointer_motion(sticks, elapsed);
    for axis in 0..2 {
        let total = pad.leftover[axis] + wanted[axis];
        whole[axis] = total.trunc() as i32;
        pad.leftover[axis] = total.fract();
    }
    if whole == [0, 0] {
        return false;
    }
    let held = pad.held;
    let (x, y) = cpu.host.pointer;
    let (wanted_x, wanted_y) = (x as i32 + whole[0], y as i32 + whole[1]);
    let (first, last) = super::glide::pointer_columns(cpu);
    let x = wanted_x.clamp(first, last) as u32;
    let y = wanted_y.clamp(0, SCREEN_BOTTOM) as u32;
    if cpu.host.timers.dos {
        // A DOS program keeps its own pointer, which may have started
        // elsewhere: it gets all the movement, as from a real mouse, and
        // stops at its own edges (as `video::handle_event` does for the mouse).
        super::dos::push_past_edge(cpu, wanted_x - x as i32, wanted_y - y as i32);
    }
    cpu.host.pointer = (x, y);
    cpu.host.post((WM_MOUSEMOVE, held, (x & 0xffff) | (y << 16)));
    true
}

/// A DOS program's mouse button, held by the controller or let go.
pub(crate) fn click(cpu: &mut Cpu, flag: u32, down: bool) {
    let pad = &mut cpu.host.pad;
    pad.held = if down { pad.held | flag } else { pad.held & !flag };
    // With the real mouse's own, as its handler hears them.
    let buttons = super::video::mouse_buttons(cpu);
    super::dos::mouse_button_state(cpu, buttons);
}

/// The controller was unplugged.
pub fn removed(cpu: &mut Cpu) {
    cpu.host.pad.sticks = [[0.0; 2]; 2];
    cpu.host.pad.triggers = [false; 2];
    if cpu.host.timers.dos {
        super::controller::removed(cpu);
    }
}

/// Handles a controller button going down or up.
pub fn set_button(cpu: &mut Cpu, button: u8, down: bool) {
    if cpu.host.timers.dos {
        super::controller::button(cpu, button, down);
        return;
    }
    // Back (Select, View) opens the game's menu, where Windows had a menu bar.
    if button == BUTTON_BACK {
        if !down {
            cpu.host.menu_wanted = true;
        }
        return;
    }
    let (x, y) = cpu.host.pointer;
    let position = x | (y << 16);
    let mouse = |pressed, released, flag| (if down { pressed } else { released }, flag);
    let click = match button {
        BUTTON_SOUTH => Some(mouse(WM_LBUTTONDOWN, WM_LBUTTONUP, MK_LBUTTON)),
        BUTTON_EAST => Some(mouse(WM_RBUTTONDOWN, WM_RBUTTONUP, MK_RBUTTON)),
        _ => None,
    };
    if let Some((message, flag)) = click {
        let pad = &mut cpu.host.pad;
        pad.held = if down { pad.held | flag } else { pad.held & !flag };
        let held = pad.held;
        cpu.host.post((message, held, position));
        return;
    }
    let key = match button {
        BUTTON_START => KEY_ESCAPE,
        BUTTON_DPAD_UP => KEY_UP,
        BUTTON_DPAD_DOWN => KEY_DOWN,
        BUTTON_DPAD_LEFT => KEY_LEFT,
        BUTTON_DPAD_RIGHT => KEY_RIGHT,
        _ => return,
    };
    cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, key, 0));
}
