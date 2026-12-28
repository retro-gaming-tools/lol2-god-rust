//! The launcher's *Mouse and keyboard: Modern*: the mouse always turns the view, its buttons
//! attack and cast, the wheel changes the spell, and W, A, S, D walk (GitHub lol2-god-rust #2,
//! `docs/modern-controls-plan.md`; layout chosen by the user, 2026-12-27).
//!
//! `LAYOUT` says what each input does, and the player changes it in the port's menu in the game
//! (`controls_menu`). The game gets the player's own key for it, as from `controller`, so
//! nothing of the game's settings changes; a command left without one gets a key no keyboard
//! has (`game_keys::reach`). Casting has to be a key anyway: the game drops a spell cast with a
//! mouse button unless the pointer is on the spell button (listing 0x40cd2).
//!
//! With an item in the hand, the key that took it puts it away, as A does on a controller, and
//! putting it down has a key of its own (user, 2026-12-28): `with_item`.
//!
//! The view has the mouse unless the pointer is free: `Controller::pointer`, the same as for
//! the controller's right stick. A panel frees it, the middle button and V switch it. Then the
//! buttons click as in the original. Outside a level nothing here applies.
//!
//! The game's own mouse look turns in steps of 64 units (0.35 degrees) and loses slow
//! movements, so `mods/stick_look.rs` turns the view by what `take_look` says instead.

use super::bindings::{Action, Bindings, Input};
use super::controller::{self, Command};
use super::game_keys::GameKeys;
use super::gamepad::{self, MK_LBUTTON};
use super::player;
use crate::cpu::Cpu;
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);
/// Whether the mouse also looks up and down.
static TILTS: AtomicBool = AtomicBool::new(true);

/// Takes the launcher's *Mouse and keyboard* and *Mouse look up and down* rows for this run.
pub fn choose(modern: bool, tilts: bool) {
    ON.store(modern, Ordering::Relaxed);
    TILTS.store(tilts, Ordering::Relaxed);
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

pub fn tilts() -> bool {
    TILTS.load(Ordering::Relaxed)
}

pub const LEFT: u8 = 1;
pub const MIDDLE: u8 = 2;
pub const RIGHT: u8 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Does {
    Command(Command),
    /// The spell this many further on.
    Spell(i32),
    /// Puts the item in the hand down, or gives it to somebody: a left click, as the game's
    /// touch command does neither. Nothing without an item.
    PutDown,
    /// Frees the pointer, or gives the mouse back to the view.
    Pointer,
    Nothing,
}

const fn action(name: &'static str, label: &'static str, usual: Input) -> Action {
    Action { name, label, usual: [Some(usual), None] }
}

/// What the player can put on other keys and buttons, and where it is as installed.
const ACTIONS: [Action; 13] = [
    action("attack", "Attack", Input::Button(LEFT)),
    action("cast", "Cast spell", Input::Button(RIGHT)),
    action("previous_spell", "Previous spell", Input::WheelUp),
    action("next_spell", "Next spell", Input::WheelDown),
    action("forward", "Forward", Input::Key(0x11)),     // W
    action("backward", "Backward", Input::Key(0x1f)),   // S
    action("left", "Left", Input::Key(0x1e)),           // A
    action("right", "Right", Input::Key(0x20)),         // D
    action("use", "Use, take, put away", Input::Key(0x12)), // E
    action("use_item", "Use item in hand", Input::Key(0x21)), // F
    action("put_down", "Put item down, give", Input::Key(0x13)), // R
    action("look_ahead", "Look ahead", Input::Key(0x2d)), // X
    Action { name: "pointer", label: "Free the pointer", usual: [Some(Input::Button(MIDDLE)), Some(Input::Key(0x2f))] }, // V
];

/// What each of `ACTIONS` does.
const DOES: [Does; ACTIONS.len()] = [
    Does::Command(Command::Weapon),
    Does::Command(Command::Cast),
    Does::Spell(-1),
    Does::Spell(1),
    Does::Command(Command::Forward),
    Does::Command(Command::Backward),
    Does::Command(Command::SlideLeft),
    Does::Command(Command::SlideRight),
    Does::Command(Command::Touch),
    Does::Command(Command::UseItem),
    Does::PutDown,
    Does::Command(Command::LevelView),
    Does::Pointer,
];

/// What an action comes to with an item in the hand or without.
fn with_item(does: Does, item: bool) -> Does {
    match does {
        Does::Command(Command::Touch) if item => Does::Command(Command::PutAway),
        Does::PutDown if !item => Does::Nothing,
        _ => does,
    }
}

pub static LAYOUT: Bindings = Bindings::new("modern", &ACTIONS);

/// The game's own ways to give the mouse to the view or to walking: here the port decides that,
/// so their keys do nothing.
const MOUSE_COMMANDS: [&str; 4] = ["Mouse Look", "Mouse Look Toggle", "Mouse Move", "Mouse Toggle"];

/// Every key the player has for those.
pub(super) fn mouse_keys(keys: &GameKeys) -> Vec<usize> {
    MOUSE_COMMANDS.iter().flat_map(|name| keys.keys_of(name)).collect()
}

/// The game's commands the player can't reach in a level: every key and button they have in the
/// game's own menu does something else here.
pub fn covered(keys: &GameKeys) -> Vec<&'static str> {
    covered_by(&LAYOUT, keys)
}

fn covered_by(layout: &Bindings, keys: &GameKeys) -> Vec<&'static str> {
    // What the layout itself has a key for isn't missed, whatever the game has for it.
    let gives = |does: Does, name: &str| [false, true].iter().any(|item| matches!(with_item(does, *item), Does::Command(command) if controller::name_of(command) == name));
    let given = |name: &str| layout.all().iter().zip(DOES).any(|(inputs, does)| gives(does, name) && inputs.iter().any(Option::is_some));
    let missed = |name: &str, inputs: &[Input]| !inputs.is_empty() && inputs.iter().all(|input| layout.find(*input).is_some()) && !MOUSE_COMMANDS.contains(&name) && !given(name);
    keys.all().filter(|(name, inputs)| missed(name, inputs)).map(|(name, _)| name).collect()
}

/// The places of the layout, as action and place, that have a key or button of a command in
/// `covered`, with that command's name.
pub fn taken(keys: &GameKeys) -> Vec<(usize, usize, &'static str)> {
    taken_by(&LAYOUT, keys)
}

fn taken_by(layout: &Bindings, keys: &GameKeys) -> Vec<(usize, usize, &'static str)> {
    let covered = covered_by(layout, keys);
    let command = |input: Input| keys.all().find(|(name, inputs)| covered.contains(name) && inputs.contains(&input)).map(|(name, _)| name);
    let mut taken = Vec::new();
    for (action, inputs) in layout.all().iter().enumerate() {
        for (place, input) in inputs.iter().enumerate() {
            taken.extend(input.and_then(command).map(|name| (action, place, name)));
        }
    }
    taken
}

/// What an input does in a level, or `None` for what it does in the original. `looks`: the view
/// has the mouse. `holds`: the player drags something, which the pointer moves and the left
/// button lets go of, as in the original.
fn meaning(layout: &Bindings, input: Input, looks: bool, holds: bool, mouse_keys: &[usize]) -> Option<Does> {
    match input {
        Input::Button(RIGHT) if holds => Some(Does::Nothing),
        Input::Button(LEFT | RIGHT) if !looks => None,
        _ => match layout.find(input) {
            Some(action) => Some(DOES[action]),
            None => matches!(input, Input::Key(key) if mouse_keys.contains(&key)).then_some(Does::Nothing),
        },
    }
}

/// What the game got for an input that is down.
#[derive(Clone, Copy)]
enum Sent {
    Key(usize),
    Click,
}

impl Sent {
    fn press(self, cpu: &mut Cpu, down: bool) {
        match self {
            Sent::Key(key) => super::pc::key(cpu, key, down),
            Sent::Click => gamepad::click(cpu, MK_LBUTTON, down),
        }
    }
}

#[derive(Default)]
pub struct Modern {
    /// What is down, and what the game got for it.
    held: Vec<(Input, Option<Sent>)>,
    pub(super) mouse_keys: Vec<usize>,
    /// How far the mouse moved since the view last turned, in game pixels.
    moved: [f32; 2],
    /// The controller's right stick turned the view this far, in the heading's units.
    pub(super) stick_turned: f32,
    /// What was too little for a whole step of the heading and of the tilt.
    rest: [f32; 2],
    /// The wheel's part of a notch, from a mouse that reports less than one.
    wheel: f32,
    /// The game's own mouse look was switched on for this, and *Classic* has to switch it off.
    look_is_on: bool,
}

/// The heading's units, 0x10000 to a full turn, that the original's mouse look turns for a
/// pixel at *Mouse Movement Speed* 5 (measured 2026-12-27).
const TURN_PER_PIXEL: f32 = 26.0;
/// The same for the tilt: 256 steps for the 240 rows from the middle to the edge.
const TILT_PER_PIXEL: f32 = 1.07;
/// The most a frame turns: a quarter turn, far more than a hand does.
const MOST_TURN: f32 = 16384.0;

/// How much more or less than at speed 5 the mouse turns: the original bends the movement along
/// a curve through 0 and 255 whose middle is set by the speed (listing 0x292c8). This is that
/// curve's height a quarter of the way along. `middle` is from the game's table, 16.16.
fn speed(middle: u32) -> f32 {
    let height = 0.75 * (middle as f32 / 65536.0) - 0.125 * 255.0;
    (height / 63.75).clamp(0.1, 8.0)
}

/// Adds a movement to what was left over: the whole steps, and the new rest.
fn whole_steps(rest: &mut f32, moved: f32, most: f32) -> i32 {
    let total = (*rest + moved).clamp(-most, most);
    *rest = total.fract();
    total.trunc() as i32
}

/// The spell `by` further on from `chosen` of `count`: round at the ends for the wheel, or
/// stopping there for the controller's shoulder buttons.
pub(super) fn next_spell(chosen: i32, count: i32, by: i32, round: bool) -> Option<usize> {
    let count = count.min(6);
    if count <= 0 {
        return None;
    }
    let wanted = chosen + by;
    Some(if round { wanted.rem_euclid(count) } else { wanted.clamp(0, count - 1) } as usize)
}

/// Whether the mouse turns the view now.
pub fn looks(cpu: &Cpu) -> bool {
    on() && cpu.host.pad.controller.view_has_mouse() && !player::holds_object(cpu)
}

/// The game's own mouse look is on now because the view has the mouse.
pub fn keeps_look_on(cpu: &mut Cpu) {
    cpu.host.pad.controller.modern.look_is_on = true;
}

/// With *Classic*: whether to switch the game's mouse look off, which is still on from before
/// the player changed the mode. V and the right button only switch walking, so without this
/// they never gave the pointer back (user, 2026-12-28).
pub fn gives_look_back(cpu: &mut Cpu) -> bool {
    let (looks, holds) = (player::mouse_flags(cpu) & player::MOUSE_LOOKS != 0, player::holds_object(cpu));
    let on = &mut cpu.host.pad.controller.modern.look_is_on;
    let (still, now) = given_back(*on, looks, holds);
    *on = still;
    now
}

/// Whether that is still to be done after this frame, and whether to do it now. `looks`: the
/// game's switch. While something is held (`holds`) the game would only note the wish.
fn given_back(ours: bool, looks: bool, holds: bool) -> (bool, bool) {
    (ours && (looks || holds), ours && looks && !holds)
}

/// Something goes down or up. Whether that is dealt with: the game gets it as it is otherwise.
fn used(cpu: &mut Cpu, input: Input, down: bool) -> bool {
    let modern = &mut cpu.host.pad.controller.modern;
    if let Some(at) = modern.held.iter().position(|(held, _)| *held == input) {
        if !down {
            if let Some(sent) = modern.held.remove(at).1 {
                sent.press(cpu, false);
            }
        }
        return true;
    }
    if !down || !on() || !cpu.host.pad.controller.in_level() {
        return false;
    }
    let (looks, holds) = (looks(cpu), player::holds_object(cpu));
    let Some(does) = meaning(&LAYOUT, input, looks, holds, &cpu.host.pad.controller.modern.mouse_keys) else { return false };
    let sent = match with_item(does, player::has_item_in_hand(cpu)) {
        Does::Command(command) => Some(Sent::Key(cpu.host.pad.controller.key(command))),
        Does::PutDown => Some(Sent::Click),
        Does::Spell(by) => {
            controller::step_spell(cpu, by);
            None
        }
        Does::Pointer => {
            cpu.host.pad.controller.switch_pointer();
            None
        }
        Does::Nothing => None,
    };
    if matches!(input, Input::WheelUp | Input::WheelDown) {
        // The wheel is never let go, so a key for it is only tapped.
        match sent {
            Some(Sent::Key(key)) => controller::tap(cpu, key),
            Some(click) => {
                click.press(cpu, true);
                click.press(cpu, false);
            }
            None => {}
        }
        return true;
    }
    cpu.host.pad.controller.modern.held.push((input, sent));
    if let Some(sent) = sent {
        sent.press(cpu, true);
    }
    true
}

pub fn key(cpu: &mut Cpu, key: usize, down: bool) -> bool {
    used(cpu, Input::Key(key), down)
}

/// Also in *Classic*, where only a click that skips a sentence is dealt with here.
pub fn mouse_button(cpu: &mut Cpu, button: u8, down: bool) -> bool {
    let input = Input::Button(button);
    if down && button == LEFT && super::talk::waits(cpu) {
        // Nothing hears the button being let go either.
        let held = &mut cpu.host.pad.controller.modern.held;
        if !held.iter().any(|(held, _)| *held == input) {
            held.push((input, None));
        }
        controller::skip_talk(cpu);
        return true;
    }
    used(cpu, input, down)
}

/// The wheel turned, up being more than 0.
pub fn wheel(cpu: &mut Cpu, turned: f32) {
    let wheel = &mut cpu.host.pad.controller.modern.wheel;
    let notches = whole_steps(wheel, turned, 6.0);
    for _ in 0..notches.abs() {
        used(cpu, if notches > 0 { Input::WheelUp } else { Input::WheelDown }, true);
    }
}

/// The mouse moved this far, in game pixels. Whether the view takes it, not the pointer.
pub fn mouse_moved(cpu: &mut Cpu, x: f32, y: f32) -> bool {
    if !looks(cpu) {
        return false;
    }
    let moved = &mut cpu.host.pad.controller.modern.moved;
    *moved = [moved[0] + x, moved[1] + y];
    true
}

/// How far to turn and to tilt the view since the last call, by the mouse and the controller's
/// stick. For `mods/stick_look.rs`, with the game's options.
pub fn take_look(cpu: &mut Cpu, middle: u32, reversed: bool) -> (i16, i32) {
    let speed = speed(middle);
    let modern = &mut cpu.host.pad.controller.modern;
    let [x, y] = std::mem::take(&mut modern.moved);
    let turn = whole_steps(&mut modern.rest[0], x * speed * TURN_PER_PIXEL + std::mem::take(&mut modern.stick_turned), MOST_TURN);
    let y = if !tilts() { 0.0 } else if reversed { -y } else { y };
    let tilt = whole_steps(&mut modern.rest[1], y * speed * TILT_PER_PIXEL, MOST_TURN);
    (turn as i16, tilt)
}

/// Forgets movement the view didn't take: the pointer is free, or something else is on the screen.
pub fn forget_look(cpu: &mut Cpu) {
    let modern = &mut cpu.host.pad.controller.modern;
    (modern.moved, modern.rest, modern.stick_turned) = ([0.0; 2], [0.0; 2], 0.0);
}

/// A level begins or ends: nothing stays held, and what is let go later does nothing more.
pub(super) fn let_go(cpu: &mut Cpu) {
    let held: Vec<Sent> = cpu.host.pad.controller.modern.held.iter_mut().filter_map(|(_, sent)| sent.take()).collect();
    for sent in held {
        sent.press(cpu, false);
    }
    forget_look(cpu);
}

#[cfg(test)]
mod tests {
    use super::super::game_keys::tests::chosen;
    use super::*;

    const W: usize = 0x11;
    const E: usize = 0x12;
    const R: usize = 0x13;
    const L: usize = 0x26;

    #[test]
    fn the_layout_is_the_one_the_user_chose() {
        let layout = Bindings::new("modern", &ACTIONS);
        let does = |input| meaning(&layout, input, true, false, &[L]);
        assert_eq!(does(Input::Button(LEFT)), Some(Does::Command(Command::Weapon)));
        assert_eq!(does(Input::Button(RIGHT)), Some(Does::Command(Command::Cast)));
        assert_eq!([Input::Button(MIDDLE), Input::Key(0x2f)].map(does), [Some(Does::Pointer); 2]);
        assert_eq!([Input::WheelUp, Input::WheelDown].map(does), [Some(Does::Spell(-1)), Some(Does::Spell(1))]);
        let keys = [0x11, 0x1f, 0x1e, 0x20, 0x12, 0x21, 0x2d].map(|key| does(Input::Key(key)));
        let wanted = [Command::Forward, Command::Backward, Command::SlideLeft, Command::SlideRight, Command::Touch, Command::UseItem, Command::LevelView];
        assert_eq!(keys, wanted.map(|command| Some(Does::Command(command))));
        // The game's own mouse look key does nothing; any other key is the game's, as is a side button.
        assert_eq!(does(Input::Key(L)), Some(Does::Nothing));
        assert_eq!([Input::Key(0x39), Input::Button(4)].map(does), [None, None]);
    }

    #[test]
    fn the_key_that_took_an_item_puts_it_away() {
        let layout = Bindings::new("modern", &ACTIONS);
        // Also with the pointer free, as while the inventory is open.
        for looks in [true, false] {
            let does = |key, item| with_item(meaning(&layout, Input::Key(key), looks, false, &[]).unwrap(), item);
            assert_eq!([does(E, false), does(E, true)], [Command::Touch, Command::PutAway].map(Does::Command));
            // The other key puts it down, and does nothing without one.
            assert_eq!([does(R, false), does(R, true)], [Does::Nothing, Does::PutDown]);
            assert_eq!([does(W, true), does(W, false)], [Does::Command(Command::Forward); 2]);
        }
    }

    #[test]
    fn putting_away_has_a_key_though_r_puts_down() {
        let layout = Bindings::new("modern", &ACTIONS);
        // The game's own key for it, as installed.
        let keys = chosen(&[("Equip Mouse Item", [R as i32, -1])]);
        assert_eq!(covered_by(&layout, &keys), [""; 0]);
        let place = ACTIONS.iter().position(|action| action.name == "use").unwrap();
        layout.set(place, 0, None);
        assert_eq!(covered_by(&layout, &keys), ["Equip Mouse Item"]);
    }

    #[test]
    fn a_free_pointer_clicks_and_the_keys_stay() {
        let layout = Bindings::new("modern", &ACTIONS);
        let free = |input| meaning(&layout, input, false, false, &[]);
        assert_eq!([LEFT, RIGHT].map(|button| free(Input::Button(button))), [None, None]);
        assert_eq!(free(Input::Button(MIDDLE)), Some(Does::Pointer));
        assert_eq!(free(Input::Key(W)), Some(Does::Command(Command::Forward)));
        // Something held in the world: left lets go of it, and right doesn't start to walk.
        assert_eq!([LEFT, RIGHT].map(|button| meaning(&layout, Input::Button(button), false, true, &[])), [None, Some(Does::Nothing)]);
    }

    #[test]
    fn classic_gets_the_mouse_back_once() {
        // It's switched off, and in the next frame seen to be off: then it's the player's own.
        assert_eq!(given_back(true, true, false), (true, true));
        assert_eq!(given_back(true, false, false), (false, false));
        assert_eq!(given_back(false, true, false), (false, false));
        // Something is held: later.
        assert_eq!([given_back(true, true, true), given_back(true, false, true)], [(true, false); 2]);
    }

    #[test]
    fn every_input_and_name_is_there_once() {
        let inputs: Vec<Input> = ACTIONS.iter().flat_map(|action| action.usual).flatten().collect();
        for (index, input) in inputs.iter().enumerate() {
            assert!(!inputs[..index].contains(input), "{input:?}");
        }
        for (index, action) in ACTIONS.iter().enumerate() {
            assert!(!ACTIONS[..index].iter().any(|earlier| earlier.name == action.name), "{}", action.name);
        }
    }

    #[test]
    fn the_players_own_layout_counts() {
        let layout = Bindings::new("modern", &ACTIONS);
        let place = |name: &str| ACTIONS.iter().position(|action| action.name == name).unwrap();
        // Attack on a side button, and its old button on walking.
        layout.set(place("attack"), 0, Some(Input::Button(4)));
        layout.set(place("forward"), 0, Some(Input::Button(LEFT)));
        layout.set(place("right"), 0, Some(Input::Key(L)));
        let does = |input, looks| meaning(&layout, input, looks, false, &[L]);
        assert_eq!(does(Input::Button(4), true), Some(Does::Command(Command::Weapon)));
        assert_eq!(does(Input::Button(LEFT), true), Some(Does::Command(Command::Forward)));
        // W is the game's again, and the game's own mouse look key can be used.
        assert_eq!(does(Input::Key(W), true), None);
        assert_eq!(does(Input::Key(L), true), Some(Does::Command(Command::SlideRight)));
        // With the pointer free, the left button clicks whatever it does otherwise.
        assert_eq!(does(Input::Button(LEFT), false), None);
    }

    #[test]
    fn the_games_own_mouse_keys_are_the_players() {
        // Both places of one, a mouse button, and one with nothing: L is free for something else.
        let keys = chosen(&[("Mouse Look Toggle", [0x34, 0x25]), ("Mouse Toggle", [0x42, 0x30]), ("Mouse Look", [-1, -1])]);
        assert_eq!(mouse_keys(&keys), [0x34, 0x25, 0x30]);
    }

    #[test]
    fn a_command_whose_keys_are_all_taken_is_named() {
        let layout = Bindings::new("modern", &ACTIONS);
        // Jump only on W and target only on the right button. The rest can still be reached:
        // another key, a row of its own in the layout, nothing chosen, or not needed here.
        let mut places = vec![
            ("Jump", [W as i32, -1]), ("Target Weapon", [-1, 0x42]), ("Crouch", [0x1f, 0x2e]),
            ("Use Weapon", [0x21, -1]), ("Help Menu", [-1, -1]), ("Mouse Toggle", [0x2f, 0x42]),
        ];
        assert_eq!(covered_by(&layout, &chosen(&places)), ["Jump", "Target Weapon"]);
        // Backward has a key of the game's too, but crouch has another one left.
        assert_eq!(taken_by(&layout, &chosen(&places)), [(1, 0, "Target Weapon"), (4, 0, "Jump")]);
        // Walking moved away from W: jump has it again.
        layout.set(4, 0, Some(Input::Key(0x14)));
        assert_eq!(covered_by(&layout, &chosen(&places)), ["Target Weapon"]);
        // The layout has nothing for attack any more, and another action has the game's key.
        layout.set(0, 0, None);
        places[1].1 = [0x15, -1];
        assert_eq!(covered_by(&layout, &chosen(&places)), ["Use Weapon"]);
    }

    #[test]
    fn slow_movement_adds_up_and_none_is_lost() {
        let mut rest = 0.0;
        let steps: i32 = (0..100).map(|_| whole_steps(&mut rest, 0.25, 100.0)).sum();
        assert_eq!((steps, rest), (25, 0.0));
        let back: i32 = (0..10).map(|_| whole_steps(&mut rest, -0.75, 100.0)).sum();
        assert_eq!((back, rest), (-7, -0.5));
        assert_eq!(whole_steps(&mut rest, 1e9, 100.0), 100);
    }

    #[test]
    fn the_speed_option_counts() {
        // A straight line at half of 255, and faster and slower on either side.
        let at = |middle: f32| speed((middle * 65536.0) as u32);
        assert!((at(127.5) - 1.0).abs() < 0.01);
        assert!(at(180.0) > at(127.5) && at(127.5) > at(80.0));
        // A table not filled in yet still turns.
        assert_eq!(speed(0), 0.1);
    }

    #[test]
    fn the_wheel_goes_round_and_the_buttons_stop() {
        assert_eq!([next_spell(0, 4, -1, true), next_spell(3, 4, 1, true)], [Some(3), Some(0)]);
        assert_eq!([next_spell(0, 4, -1, false), next_spell(3, 4, 1, false)], [Some(0), Some(3)]);
        assert_eq!(next_spell(0, 2, 1, true), Some(1));
        // No spells yet, and one alone.
        assert_eq!([next_spell(0, 0, 1, true), next_spell(0, 1, 1, true)], [None, Some(0)]);
    }
}
