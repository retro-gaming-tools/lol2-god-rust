//! Hardware ports, for code that was brought over from DOS and still talks to
//! the PC's hardware with `in` and `out`.
//!
//! Only what a game is seen to use is here. A port nobody answers reads as all
//! ones, as an empty bus does, and is named once in the log.

use super::surface::{self, Status};
use crate::cpu::Cpu;
use std::time::Duration;

/// The VGA's status register. Bit 3 is set while the picture's beam travels
/// back to the top, and games wait for it to time their frames.
const VGA_STATUS: u16 = 0x3da;
const VERTICAL_RETRACE: u32 = 8;
const GAME_PORT: u16 = 0x201;
const DISPLAY_ENABLE: u32 = 1;
/// A VGA drew 640x480 sixty times a second, and the way back took about a
/// twentieth of that.
const REFRESH: Duration = Duration::from_micros(16_667);
const RETRACE: Duration = Duration::from_micros(800);
/// The longest one read sleeps. A game waiting for the retrace reads the port
/// in a loop, and would otherwise keep a processor busy doing so.
const LONGEST_SLEEP: Duration = Duration::from_millis(1);

/// The surface list names a port request `0x3da read` or `0x388 written`.
fn reached(port: u16, action: &'static str, status: Status) {
    surface::reached("port", (port as u64) << 1 | (action == "written") as u64, || format!("{port:#x} {action}"), status);
}

fn log_once(port: u16, action: &'static str) {
    reached(port, action, Status::Missing);
}

pub fn read(cpu: &mut Cpu, port: u16, size: u32) -> u32 {
    if let Some(value) = super::pc::read(cpu, port).or_else(|| super::vga::read(cpu, port)).or_else(|| super::soundcard::read(cpu, port)) {
        reached(port, "read", Status::Implemented);
        return value;
    }
    match port {
        VGA_STATUS => {
            reached(port, "read", Status::Implemented);
            let period = REFRESH.as_micros() as u64;
            let phase = Duration::from_micros(cpu.host.started.elapsed().as_micros() as u64 % period);
            let in_retrace = phase >= REFRESH - RETRACE;
            // Sleep towards the next change, so the waiting loop costs nothing.
            let until_change = if in_retrace { REFRESH - phase } else { REFRESH - RETRACE - phase };
            let before = cpu.host.waited;
            super::sleep(cpu, until_change.min(LONGEST_SLEEP));
            cpu.host.retrace.0 += 1;
            cpu.host.retrace.1 += cpu.host.waited - before;
            if in_retrace { VERTICAL_RETRACE | DISPLAY_ENABLE } else { 0 }
        }
        // The game port: the controller, as a joystick (see `gamepad`).
        GAME_PORT => {
            reached(port, "read", Status::Implemented);
            super::gamepad::game_port_read(cpu)
        }
        _ => {
            log_once(port, "read");
            u32::MAX >> (32 - size * 8)
        }
    }
}

pub fn write(cpu: &mut Cpu, port: u16, _size: u32, value: u32) {
    if super::pc::write(cpu, port, value) || super::vga::write(cpu, port, value) || super::soundcard::write(cpu, port, value) {
        reached(port, "written", Status::Implemented);
        return;
    }
    if port == GAME_PORT {
        reached(port, "written", Status::Implemented);
        super::gamepad::game_port_write(cpu);
        return;
    }
    log_once(port, "written");
}
