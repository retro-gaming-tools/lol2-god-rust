//! Looking around with the controller's right stick, and with the mouse when the launcher's
//! *Mouse and keyboard* is *Modern*, `LOLG.DAT` 1.30.
//!
//! The option *Mouse Movement Mode* decides how the game's mouse look reads the pointer.
//! Linear: its distance from the middle is a turning speed, which suits a stick, and a
//! yellow dot shows where it is. Non-linear: the pointer is put back in the middle at
//! every reading, so the view follows the mouse's movement, and a held stick turned the
//! view in small steps (user, 2026-12-22).
//!
//! Up and down Linear has no speed: the pointer's distance is the angle itself, so a held
//! stick tilted the view a little and then stopped, far from where the game's keys get
//! (user, 2026-12-22), and turning sideways levelled it again. Non-linear and the keys add
//! to the angle, up to a limit. So does the stick: the angle is put back after the game's
//! own look, plus what the stick was pushed (`controller::tilt`).
//!
//! While the stick looks around, the function that turns the view sees Linear, and the
//! ones that choose and draw the pointer's picture see Non-linear, which has no dot. The
//! option itself is back as it was when they return, so the mouse keeps the player's mode.
//!
//! With *Modern* the game's mouse look is on whenever the view has the mouse (`host::modern`),
//! so that the pointer is in the middle and the buttons aren't clicks. Its own reading of the
//! pointer is passed over, and the view turns by the mouse's movement itself.
//!
//! Names are the linked address plus 0xff0000, where the program is loaded.

use crate::code::*;
use crate::mods::player_view as view;
use crate::mods::widescreen::call;
use recomp_runtime::host::{closing, controller, item_cells, modern, player, pointers};
use recomp_runtime::Cpu;

/// *Mouse Movement Mode* in memory (linked 0x1a239e): a byte.
const MOUSE_MODE: u32 = 0x0119_239e;
const LINEAR: u8 = 0;
const NON_LINEAR: u8 = 1;
/// *Mouse Y Axis* reversed (linked 0x1a239d): a byte.
const MOUSE_REVERSED: u32 = 0x0119_239d;

/// *Mouse Movement Speed*, 0 to 10 (linked 0x18b86b): a byte.
const MOUSE_SPEED: u32 = 0x0117_b86b;
/// For each speed the middle of the curve that the mouse's movement follows (linked 0x1ab4c4).
const SPEED_CURVES: u32 = 0x0119_b4c4;
/// Mouse look on or off, for the player and 1 or 0: linked 0x9e3e0.
const SET_MOUSE_LOOKS: u32 = 0x0108_e3e0;
/// The same for walking with the mouse: linked 0x9e298.
const SET_MOUSE_WALKS: u32 = 0x0108_e298;
/// Chooses the pointer's picture, for its record: linked 0x737c4.
const CHOOSE_PICTURE: u32 = 0x0106_37c4;

fn with_mode(cpu: &mut Cpu, mode: u8, original: fn(&mut Cpu)) {
    if !controller::stick_looks(cpu) && !modern::looks(cpu) {
        return original(cpu);
    }
    let chosen = cpu.r8(MOUSE_MODE);
    cpu.w8(MOUSE_MODE, mode);
    original(cpu);
    cpu.w8(MOUSE_MODE, chosen);
}

/// Moves and turns an actor, the player too: linked 0x9968c, reads the mode at 0x9b0ef.
pub fn f_0108968c(cpu: &mut Cpu) {
    if modern::on() {
        // Its first argument is the actor.
        return if cpu.r32(cpu.esp + 4) == player::PLAYER { modern_player(cpu) } else { o_0108968c(cpu) };
    }
    if modern::gives_look_back(cpu) {
        call(cpu, SET_MOUSE_LOOKS, &[player::PLAYER, 0]);
    }
    let tilt = cpu.r32(view::TILT) as i32;
    with_mode(cpu, LINEAR, o_0108968c);
    if controller::stick_looks(cpu) {
        let (limit, reversed) = (cpu.r32(view::TILT_LIMIT) as i32 >> 16, cpu.r8(MOUSE_REVERSED) != 0);
        let tilt = controller::tilt(cpu, tilt, limit, reversed);
        cpu.w32(view::TILT, tilt as u32);
    }
}

/// Moves the player with *Modern* controls.
fn modern_player(cpu: &mut Cpu) {
    let looks = modern::looks(cpu);
    // While something is held the game puts off both switches, and needs neither.
    if !player::holds_object(cpu) {
        if player::mouse_flags(cpu) & player::MOUSE_WALKS != 0 {
            call(cpu, SET_MOUSE_WALKS, &[player::PLAYER, 0]);
        }
        if (player::mouse_flags(cpu) & player::MOUSE_LOOKS != 0) != looks {
            call(cpu, SET_MOUSE_LOOKS, &[player::PLAYER, looks as u32]);
        }
    }
    if !looks {
        modern::forget_look(cpu);
        return o_0108968c(cpu);
    }
    modern::keeps_look_on(cpu);
    // Without the flag the original passes over the pointer.
    let flags = player::mouse_flags(cpu);
    player::set_mouse_flags(cpu, flags & !player::MOUSE_LOOKS);
    o_0108968c(cpu);
    let flags = player::mouse_flags(cpu);
    player::set_mouse_flags(cpu, flags | player::MOUSE_LOOKS);
    if !player::in_control(cpu) {
        // Movement during a scene must not turn the view after it.
        modern::forget_look(cpu);
    }
}

/// Writes a save, for the save screen, the quick save and the autosave: linked 0xae6c4. With
/// *Modern* the game's mouse look is on, and the save would keep it, in the player's flags and in
/// the pointer's record: loaded with *Classic*, the pointer stayed frozen, and V and the right
/// button couldn't give it back (user, 2026-12-28). So the save gets both as if the mouse had
/// been given back.
pub fn f_0109e6c4(cpu: &mut Cpu) {
    item_cells::empty_unused(cpu);
    let (flags, taken) = (player::mouse_flags(cpu), pointers::Taken::read(cpu).repaired());
    let has_mouse = flags & (player::MOUSE_LOOKS | player::MOUSE_WALKS);
    if !modern::on() || has_mouse == 0 {
        return o_0109e6c4(cpu);
    }
    player::set_mouse_flags(cpu, flags & !has_mouse);
    taken.given_back().write(cpu);
    o_0109e6c4(cpu);
    let result = cpu.eax;
    let flags = player::mouse_flags(cpu);
    player::set_mouse_flags(cpu, flags | has_mouse);
    taken.write(cpu);
    // The game chose the pointer's picture while the mouse was given back.
    call(cpu, CHOOSE_PICTURE, &[pointers::RECORD]);
    cpu.eax = result;
}

/// Converts the addresses in one part of a save, when it's loaded and when it's written: linked
/// 0xb01cc. Its arguments are the areas in memory now, the part's number, where the part is, its
/// length, the size of one record, the save's table of areas (0 while writing) and where the
/// result goes; it returns 0 for a save the game must refuse. Old addresses in item cells that
/// aren't in use are no reason to refuse one (`host::item_cells`).
pub fn f_010a01cc(cpu: &mut Cpu) {
    let argument = |cpu: &Cpu, number: u32| cpu.r32(cpu.esp + 4 * number);
    let (part, length, table) = (cpu.r8(cpu.esp + 8), argument(cpu, 4), argument(cpu, 6));
    let (from, to) = (argument(cpu, 3), argument(cpu, 7));
    if table != 0 && from != 0 && part == item_cells::CELLS_PART {
        item_cells::take_strays(cpu, from, length, table);
    }
    o_010a01cc(cpu);
    if table != 0 && to != 0 && part == item_cells::MARKS_PART && item_cells::strays_are_used(cpu, to, length) {
        cpu.eax = 0;
    }
}

/// Adds an actor's turn to its heading: linked 0x9b93c. The function above calls it, for the
/// player only while the player is in control, after clearing the turn: so this is where the
/// movement of the *Modern* mouse goes in.
pub fn f_0108b93c(cpu: &mut Cpu) {
    if cpu.r32(cpu.esp + 4) == player::PLAYER && modern::looks(cpu) {
        turn_view(cpu);
    }
    o_0108b93c(cpu);
}

/// Turns and tilts the player's view by what the mouse and the stick moved.
fn turn_view(cpu: &mut Cpu) {
    let (speed, reversed) = (cpu.r8(MOUSE_SPEED).min(10) as u32, cpu.r8(MOUSE_REVERSED) != 0);
    let middle = cpu.r32(SPEED_CURVES + 4 * speed);
    let (turn, tilt) = modern::take_look(cpu, middle, reversed);
    player::set_turn(cpu, turn);
    let limit = cpu.r32(view::TILT_LIMIT) as i32 >> 16;
    let tilt = (cpu.r32(view::TILT) as i32 + tilt).clamp(-limit, limit.max(-limit));
    let tilt = controller::tilt(cpu, tilt, limit, reversed);
    cpu.w32(view::TILT, tilt as u32);
}

/// The next key waiting, or 0: linked 0x121c9d. The loops of the menus, the map and the rooms
/// ask for it all the time, which tells them from a level's long frame. It's also where a
/// closed window ends the game, as nothing is half done here.
pub fn f_01111c9d(cpu: &mut Cpu) {
    closing::at_rest(cpu);
    o_01111c9d(cpu);
    if cpu.eax == 0 {
        controller::no_key(cpu);
    }
}

/// The pointer's picture as it is now: linked 0x7374c.
pub fn f_0106374c(cpu: &mut Cpu) {
    with_mode(cpu, NON_LINEAR, o_0106374c);
}

/// Chooses the pointer's picture: linked 0x737c4.
pub fn f_010637c4(cpu: &mut Cpu) {
    with_mode(cpu, NON_LINEAR, o_010637c4);
}

/// Draws the pointer over the level: linked 0x73ce0.
pub fn f_01063ce0(cpu: &mut Cpu) {
    with_mode(cpu, NON_LINEAR, o_01063ce0);
}
