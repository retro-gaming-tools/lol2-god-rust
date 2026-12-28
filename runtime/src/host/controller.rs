//! What a controller does in Lands of Lore II, which knows only a mouse and keys.
//!
//! In a level the left stick walks and the right stick looks around. Looking uses the
//! game's own mouse look: while its key (L) is held, the game puts the pointer in the
//! middle and turns at a speed set by how far the pointer is from there (nothing within
//! `LOOK_STILL` pixels, then about 2.8 degrees a second for each, measured 2026-12-22),
//! which is what a stick does. That is its Linear mouse mode; `mods/stick_look.rs` has the
//! stick turn that way whatever the player chose for the mouse. Up and down that mode has
//! an angle for each place of the pointer and no speed, so there the mod adds what `tilt`
//! says to the angle, as the game's keys do. Doors, items and panels are clicked, so the
//! right stick can move the pointer instead (R3, and by itself while the inventory or the
//! spell list is open, which the game itself is asked). In menus, movies and the map both sticks move the pointer and the
//! D-pad is the arrow keys.
//!
//! With the launcher's *Mouse and keyboard* on *Modern* the mouse has the view all the time
//! (`modern`), so there the right stick adds to its turning, and no key is held for it.
//!
//! With an item in the hand, A puts it on the hero or into the bag, X uses it, and Y clicks,
//! which puts it down or gives it to who is there (user, 2026-12-28).
//!
//! The keys are the player's own, from the game's memory (`game_keys`).
//!
//! The game crouches while its key is held, and so does X. With the launcher's *Crouch toggle*
//! on, a press of X or of that key crouches, and the next press of either stands up (user,
//! 2026-12-23). Leaving the level, also for the map or the menu, stands up too.
//!
//! A save's name can be given without a keyboard: in its empty field, A types the next
//! free number, and A again confirms, as in Discworld Noir's port (user, 2026-12-22).

use super::game_keys;
use super::gamepad::{self, curve, DEAD_ZONE, MK_LBUTTON, MK_RBUTTON};
use crate::cpu::Cpu;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// The game's count of the frames its level loop has drawn (listing 0x1a2cb6). It
/// stands still in menus, movies and the map, and runs with a panel open.
const LEVEL_FRAMES: u32 = 0x0119_2cb6;

/// How many frames the level has drawn, with acceleration and without.
pub fn level_frames(cpu: &Cpu) -> u64 {
    cpu.r32(LEVEL_FRAMES).into()
}
/// A panel that slides in, as the game keeps it (`docs/formats.md`, "Panels").
struct PanelRecord(u32);
const INVENTORY: PanelRecord = PanelRecord(0x0119_3348);
const SPELLS: PanelRecord = PanelRecord(0x0119_375d);

impl PanelRecord {
    /// Its state across the screen: the spell list's, and the equipment's in the inventory.
    const ACROSS: u32 = 0x76;
    /// Its state down the screen: the inventory's.
    const DOWN: u32 = 0x77;
    /// The spell list's chosen spell and how many there are.
    const CHOSEN: u32 = 0x98;
    const COUNT: u32 = 0x9c;

    fn is_open(&self, cpu: &Cpu, way: u32) -> bool {
        open_state(cpu.r8(self.0 + way))
    }
}

/// Whether a panel's state is open: 0 opening, 1 closing, 2 open, 3 closed.
fn open_state(state: u8) -> bool {
    matches!(state, 0 | 2)
}

/// The key a panel's button gives. The bag and the equipment are parts of the inventory,
/// and the game passes over their keys while it's closed: then they open it.
fn panel_key(panel: Command, inventory_open: bool) -> Command {
    match panel {
        Command::Sack | Command::Body if !inventory_open => Command::Inventory,
        _ => panel,
    }
}

/// Where the save screen's call of its name field returns to (listing 0x82b44, after the
/// one call of 0x8fdd0). While the field is open this is on the program's stack, with the
/// address of the name next to it.
const NAME_FIELD_RETURN: u32 = 0x0107_2b44;
/// How far up the stack that can be: the field's own frame and what it calls.
const NAME_FIELD_DEPTH: u32 = 0x800;
/// Without a new frame for this long, no level is being played.
const LEVEL_GONE: Duration = Duration::from_millis(400);
/// With the *Modern* mouse and keyboard a frame that takes longer isn't the end of a level: a
/// held key would be let go, and W mean something else. The level's loop takes the waiting keys
/// once a frame, until there is none (listing 0x675a1); a menu, the map and a room look for one
/// again and again. So this many times none without a new frame is another screen.
const NO_KEY_IN_A_FRAME: u32 = 3;
/// What doesn't look for keys, such as a movie, is no level after this long.
const LEVEL_GONE_AT_LAST: Duration = Duration::from_secs(2);
/// A level that has run for this long is loaded. Loading a save can change the count of
/// frames once, which alone looks like a level until `LEVEL_GONE` is over.
const LEVEL_SETTLED: Duration = Duration::from_secs(1);
/// How long a tapped key stays down: the game looks at its keys once a frame.
const TAP: Duration = Duration::from_millis(60);
/// Back held this long saves the game; a tap opens the map.
const SAVE_HOLD: Duration = Duration::from_secs(1);
/// How far a stick is pushed before it walks, and before it runs.
const WALK: f32 = 0.35;
const RUN: f32 = 0.9;
/// Mouse look's dead distance in pixels, and how much further a full push goes.
const LOOK_STILL: f32 = 10.0;
const LOOK_SPAN: f32 = 70.0;
/// How often a full push up or down goes from level to the game's limit in a second.
const LOOK_TILT: f32 = 2.0;
/// How far a full push turns in a second, in the heading's units: as with the game's own mouse
/// look, 508 for each pixel.
const LOOK_TURN: f32 = 508.0 * LOOK_SPAN;
/// A spell chosen this lately may not be in the game's memory yet.
const SPELL_STEP: Duration = Duration::from_millis(250);
/// The game can act on mouse look's key this long after it was let go.
const LOOK_GONE: Duration = Duration::from_millis(100);

/// Whether X and the crouch key switch crouching on and off, instead of crouching while held.
static CROUCH_TOGGLES: AtomicBool = AtomicBool::new(false);

/// Takes the launcher's *Crouch toggle* row for this run.
pub fn choose_crouch(toggles: bool) {
    CROUCH_TOGGLES.store(toggles, Ordering::Relaxed);
}

pub fn crouch_toggles() -> bool {
    CROUCH_TOGGLES.load(Ordering::Relaxed)
}

/// Changes *Crouch toggle* while the game runs. Who crouches by it stands up, as no press would
/// do that any more.
pub fn change_crouch(cpu: &mut Cpu, toggles: bool) {
    stand_up(cpu);
    cpu.host.pad.controller.switching.clear();
    choose_crouch(toggles);
}

/// The port's own menu stopped the game, which goes on now: a level that ran still does.
pub fn resume(cpu: &mut Cpu) {
    let controller = &mut cpu.host.pad.controller;
    if controller.level {
        controller.drawn = Some(Instant::now());
    }
}

/// The triggers as buttons, after SDL's own numbers.
pub const LEFT_TRIGGER: u8 = 32;
pub const RIGHT_TRIGGER: u8 = 33;
const A: u8 = 0;
const B: u8 = 1;
const X: u8 = 2;
const Y: u8 = 3;
const BACK: u8 = 4;
const START: u8 = 6;
const LEFT_STICK: u8 = 7;
const RIGHT_STICK: u8 = 8;
const LEFT_SHOULDER: u8 = 9;
const RIGHT_SHOULDER: u8 = 10;
const UP: u8 = 11;
const DOWN: u8 = 12;
const LEFT: u8 = 13;
const RIGHT: u8 = 14;

/// Keys the game doesn't let the player change, as DirectInput codes (`pc::key`).
const ESCAPE: usize = 0x01;
const TAB: usize = 0x0f;
const ENTER: usize = 0x1c;
const ARROW_UP: usize = 0xc8;
const ARROW_LEFT: usize = 0xcb;
const ARROW_RIGHT: usize = 0xcd;
const ARROW_DOWN: usize = 0xd0;
const PAGE_UP: usize = 0xc9;
const PAGE_DOWN: usize = 0xd1;

/// What the player can put on another key.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Command {
    Forward,
    Backward,
    SlideLeft,
    SlideRight,
    Run,
    AlwaysRun,
    Look,
    Jump,
    Crouch,
    Weapon,
    Cast,
    Target,
    Inventory,
    Sack,
    Body,
    Spells,
    SkipTalk,
    Save,
    /// The first spell group; the others follow.
    Group0,
    Group1,
    Group2,
    Group3,
    Group4,
    Group5,
    /// Uses, opens, talks and picks up at the pointer.
    Touch,
    /// Uses the item on the pointer.
    UseItem,
    /// Looks straight ahead again.
    LevelView,
    /// Puts the item on the pointer on the hero or into the bag.
    PutAway,
}

const GROUPS: [Command; 6] = [Command::Group0, Command::Group1, Command::Group2, Command::Group3, Command::Group4, Command::Group5];

/// Each command's name in `game_keys` and the key it has as installed, which counts until the
/// game has read its options. In the order of `Command`.
const COMMANDS: [(&str, usize); 28] = [
    ("Move Forward", 0xc8),
    ("Move Backward", 0xd0),
    ("Move Left", 0x4b),
    ("Move Right", 0x4d),
    ("Speed", 0x2a),
    ("Speed Toggle", 0xc7),
    ("Mouse Look", 0x26),
    ("Jump", 0x39),
    ("Crouch", 0x2e),
    ("Use Weapon", 0x21),
    ("Cast Spell", 0x1f),
    ("Target Weapon", 0x14),
    ("Open Inventory", 0x17),
    ("Open Sack", 0x30),
    ("Open Body", 0x18),
    ("Open Spells", 0x32),
    ("Skip Conversation", 0x25),
    ("Auto Save", 0x42),
    ("Spell Group 0", 0x3b),
    ("Spell Group 1", 0x3c),
    ("Spell Group 2", 0x3d),
    ("Spell Group 3", 0x3e),
    ("Spell Group 4", 0x3f),
    ("Spell Group 5", 0x40),
    ("Touch Objects", 0x19),
    ("Use Mouse Item", 0x11),
    ("Pitch Reset", 0x1e),
    ("Equip Mouse Item", 0x13),
];

/// The name `game_keys` has for a command.
pub(super) fn name_of(command: Command) -> &'static str {
    COMMANDS[command as usize].0
}

/// What a button does.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Nothing,
    Click(u32),
    Key(usize),
    Command(Command),
    /// Opens or closes a panel, or a part of the inventory.
    Panel(Command),
    /// The spell group this many further on.
    Group(i32),
    Pointer,
    /// The map, or a saved game when held.
    MapOrSave,
}

/// What `button` does: in a level or not, with the right stick on the pointer or not,
/// and outside a level, whether the D-pad was used since the pointer last moved.
fn action(button: u8, level: bool, pointer: bool, arrows: bool) -> Action {
    if level {
        return match button {
            A => Action::Click(MK_LBUTTON),
            B if pointer => Action::Click(MK_RBUTTON),
            B => Action::Command(Command::Jump),
            X => Action::Command(Command::Crouch),
            Y => Action::Command(Command::Target),
            RIGHT_TRIGGER => Action::Command(Command::Weapon),
            LEFT_TRIGGER => Action::Command(Command::Cast),
            LEFT_SHOULDER => Action::Group(-1),
            RIGHT_SHOULDER => Action::Group(1),
            UP => Action::Panel(Command::Spells),
            DOWN => Action::Panel(Command::Inventory),
            LEFT => Action::Panel(Command::Sack),
            RIGHT => Action::Panel(Command::Body),
            LEFT_STICK => Action::Command(Command::AlwaysRun),
            RIGHT_STICK => Action::Pointer,
            START => Action::Key(ESCAPE),
            BACK => Action::MapOrSave,
            _ => Action::Nothing,
        };
    }
    match button {
        A if arrows => Action::Key(ENTER),
        A | RIGHT_TRIGGER => Action::Click(MK_LBUTTON),
        X | LEFT_TRIGGER => Action::Click(MK_RBUTTON),
        B | START => Action::Key(ESCAPE),
        Y => Action::Command(Command::SkipTalk),
        BACK => Action::Key(TAB),
        UP => Action::Key(ARROW_UP),
        DOWN => Action::Key(ARROW_DOWN),
        LEFT => Action::Key(ARROW_LEFT),
        RIGHT => Action::Key(ARROW_RIGHT),
        LEFT_SHOULDER => Action::Key(PAGE_UP),
        RIGHT_SHOULDER => Action::Key(PAGE_DOWN),
        _ => Action::Nothing,
    }
}

/// What a button does instead in a level while an item is in the hand. With the pointer free, A
/// stays a click, so that the item can go into a slot; `ItemClick` is for one beside them.
fn with_item(button: u8, pointer: bool) -> Option<Action> {
    match button {
        A if !pointer => Some(Action::Command(Command::PutAway)),
        X => Some(Action::Command(Command::UseItem)),
        Y => Some(Action::Click(MK_LBUTTON)),
        _ => None,
    }
}

/// A's click with an item in the hand and the pointer free. Where the interface takes it, such as
/// on a slot, it's a click like any other. Anywhere else the game would put the item down, which
/// is Y's: then the item is put away (user, 2026-12-28).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum ItemClick {
    #[default]
    None,
    /// A went down, and the game hasn't seen the click yet.
    Pressed,
    /// The item was put away for it. The game doesn't see the button let go either.
    PutAway,
}

/// What the game's click comes to: what follows, and whether it's kept from the world. `taken`:
/// the interface had a use for it.
fn item_clicked(click: ItemClick, released: bool, taken: bool) -> (ItemClick, bool) {
    match (click, released) {
        (ItemClick::Pressed, false) if !taken => (ItemClick::PutAway, true),
        (ItemClick::PutAway, true) => (ItemClick::None, true),
        // An earlier click's end.
        (ItemClick::Pressed, true) => (ItemClick::Pressed, false),
        _ => (ItemClick::None, false),
    }
}

/// The game has offered a mouse button to its interface, which took it or didn't. Whether to keep
/// it from the world.
pub fn clicked(cpu: &mut Cpu, button: u32, taken: bool) -> bool {
    /// A button as the game's keys give it: the left one, and the flag for letting go.
    const LEFT: u32 = 0x41;
    const RELEASED: u32 = 0x800;
    if button & 0xff != LEFT {
        return false;
    }
    let before = cpu.host.pad.controller.item_click;
    let (after, kept) = item_clicked(before, button & RELEASED != 0, taken);
    cpu.host.pad.controller.item_click = after;
    if kept && after == ItemClick::PutAway {
        let key = cpu.host.pad.controller.key(Command::PutAway);
        tap(cpu, key);
    }
    kept
}

/// Whether a button skips a sentence while `talk::waits`: what clicks or skips elsewhere, and
/// Y in a level's scene too, where it would be *Target*.
fn skips_talk(button: u8, level: bool) -> bool {
    button == Y || action(button, level, false, false) == Action::Click(MK_LBUTTON)
}

/// The commands the left stick holds: x to the right, y down.
fn walking([x, y]: [f32; 2]) -> Vec<Command> {
    let mut held = Vec::new();
    if y.abs() >= WALK {
        held.push(if y < 0.0 { Command::Forward } else { Command::Backward });
    }
    if x.abs() >= WALK {
        held.push(if x < 0.0 { Command::SlideLeft } else { Command::SlideRight });
    }
    if !held.is_empty() && x.hypot(y) >= RUN {
        held.push(Command::Run);
    }
    held
}

/// How far from the middle the pointer goes for the right stick's x, in pixels.
fn looking(across: f32) -> i32 {
    if across.abs() <= DEAD_ZONE {
        return 0;
    }
    (across.signum() * LOOK_STILL + curve(across) * LOOK_SPAN).round() as i32
}

/// The view's angle after the stick's push so far, `pushed` in seconds of a full push
/// down. What is too little for a whole step stays in `pushed`.
fn tilted(angle: i32, pushed: &mut f32, limit: i32) -> i32 {
    let speed = LOOK_TILT * limit as f32;
    if speed <= 0.0 {
        return angle;
    }
    let steps = (*pushed * speed).trunc();
    *pushed -= steps / speed;
    (angle + steps as i32).clamp(-limit, limit)
}

/// The number a save is named with, from its file: `$7______.000` is "7". The game cuts
/// a name to seven characters there. `None` for other names, and the autosave.
fn save_number(file: &str) -> Option<u32> {
    let name = file.strip_prefix('$')?.split('.').next()?.trim_end_matches('_');
    (!name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit())).then(|| name.parse().ok())?
}

/// The name for a new save: one more than the highest number among the others, or 1.
fn next_name<'a>(files: impl Iterator<Item = &'a str>) -> String {
    (files.filter_map(save_number).max().unwrap_or(0) + 1).to_string()
}

/// The address of the save's name, while its field is open.
fn name_field(cpu: &Cpu) -> Option<u32> {
    let near = cpu.esp..cpu.esp.saturating_add(4 * NAME_FIELD_DEPTH);
    let at = near.clone().step_by(4).take(NAME_FIELD_DEPTH as usize / 4).find(|at| cpu.r32(*at) == NAME_FIELD_RETURN)?;
    let name = cpu.r32(at + 4);
    // It's a variable of the save screen, further up the same stack.
    near.contains(&name).then_some(name)
}

fn type_next_name(cpu: &mut Cpu) {
    let folder = super::kernel32::host_path(cpu, "SAVEGAME");
    let files: Vec<String> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|file| file.file_name().to_string_lossy().into_owned()).collect();
    let name = next_name(files.iter().map(String::as_str));
    println!("controller: naming the save {name}");
    for key in name.bytes().filter_map(|digit| super::dinput::code_of_virtual_key(digit as u32)) {
        super::pc::key(cpu, key, true);
        super::pc::key(cpu, key, false);
    }
}

/// What a pressed button holds until it's let go, whatever the screen is by then.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Key(usize),
    Click(u32),
}

#[derive(Default)]
pub struct Controller {
    keys: Option<[usize; COMMANDS.len()]>,
    level: bool,
    /// Since when, if one is played.
    level_since: Option<Instant>,
    /// The level loop's count when last looked at, and when it last went up.
    frames: Option<u32>,
    drawn: Option<Instant>,
    /// How often the game has looked for a key since then and found none (`no_key`).
    pub(super) no_key: u32,
    /// The right stick moves the pointer, not the view.
    pointer: bool,
    /// A panel was open when last looked at.
    panel_open: bool,
    /// The D-pad was used since the pointer last moved.
    arrows: bool,
    /// The spell last chosen here, and when.
    stepped: Option<(i32, Instant)>,
    walked: Vec<usize>,
    buttons: Vec<(u8, Held)>,
    /// The key kept down to crouch until the next press (`CROUCH_TOGGLES`).
    crouched: Option<usize>,
    crouch_keys: Vec<usize>,
    /// Keys whose press switched crouching: the game doesn't see them let go either.
    switching: Vec<usize>,
    tapped: Vec<(usize, Instant)>,
    /// Mouse look's key is held, and where the game put the pointer for it.
    look_key: Option<usize>,
    middle: Option<(u32, u32)>,
    /// When that key was let go.
    looked: Option<Instant>,
    /// How long and far the stick was pushed down since the view last tilted.
    pushed: f32,
    back: Option<Instant>,
    item_click: ItemClick,
    /// The launcher's *Modern* mouse and keyboard.
    pub(super) modern: super::modern::Modern,
}

impl Controller {
    pub(super) fn key(&self, command: Command) -> usize {
        self.keys.as_ref().map_or(COMMANDS[command as usize].1, |keys| keys[command as usize])
    }

    /// Whether a level is being played, from its count of frames.
    /// `patient`: a long frame doesn't end one that has been going on.
    fn sees_level(&mut self, frames: u32, now: Instant, patient: bool) -> bool {
        if self.frames.replace(frames).is_some_and(|before| before != frames) {
            self.drawn = Some(now);
            self.no_key = 0;
        }
        let Some(still) = self.drawn.map(|drawn| now.duration_since(drawn)) else { return false };
        let long_frame = patient && self.level_settled(now) && self.no_key <= NO_KEY_IN_A_FRAME && still < LEVEL_GONE_AT_LAST;
        still < LEVEL_GONE || long_frame
    }

    fn level_settled(&self, now: Instant) -> bool {
        self.level_since.is_some_and(|since| now.duration_since(since) >= LEVEL_SETTLED)
    }

    /// The right stick goes to the pointer when a panel opens and back to the view when the
    /// last one closes, whatever opened or closed it. In between R3 may switch it.
    fn follow_panels(&mut self, open: bool) {
        if std::mem::replace(&mut self.panel_open, open) != open {
            self.pointer = open;
        }
    }

    /// Crouches with this key, or stands up: the key to press or let go, and which.
    fn switch_crouch(&mut self, key: usize) -> (usize, bool) {
        match self.crouched.take() {
            Some(held) => (held, false),
            None => {
                self.crouched = Some(key);
                (key, true)
            }
        }
    }

    /// What the game gets for a key of the player's, with *Crouch toggle* on.
    fn toggled_key(&mut self, key: usize, down: bool) -> Option<(usize, bool)> {
        if let Some(at) = self.switching.iter().position(|switching| *switching == key) {
            if !down {
                self.switching.remove(at);
            }
            return None;
        }
        // In the menus and the map, and for a save's name, it's a key like any other.
        if !down || !self.level || !self.crouch_keys.contains(&key) {
            return Some((key, down));
        }
        self.switching.push(key);
        Some(self.switch_crouch(key))
    }

    /// The spell `by` further on. `chosen` and `count` are the game's, which knows of a spell
    /// chosen with F1 to F6 or in the list, but only a moment later of one chosen here.
    fn next_group(&mut self, chosen: i32, count: i32, by: i32, round: bool, now: Instant) -> Option<Command> {
        let chosen = self.stepped.filter(|(_, since)| now.duration_since(*since) < SPELL_STEP).map_or(chosen, |(spell, _)| spell);
        let spell = super::modern::next_spell(chosen, count, by, round)?;
        self.stepped = Some((spell as i32, now));
        Some(GROUPS[spell])
    }

    pub(super) fn in_level(&self) -> bool {
        self.level
    }

    /// Whether the mouse or the right stick turns the view in a level, not the pointer.
    pub(super) fn view_has_mouse(&self) -> bool {
        self.level && !self.pointer
    }

    pub(super) fn switch_pointer(&mut self) {
        self.pointer = !self.pointer;
    }
}

/// Whether a level is loaded and runs: the state `level` of the script's `until:` step.
pub fn level_runs(cpu: &Cpu) -> bool {
    cpu.host.pad.controller.level_settled(Instant::now())
}

/// The game put the pointer somewhere (`int 33h`, 4): for mouse look, in the middle.
pub fn pointer_placed(cpu: &mut Cpu, place: (u32, u32)) {
    let controller = &mut cpu.host.pad.controller;
    if controller.look_key.is_some() {
        controller.middle = Some(place);
    }
}

/// The game looked for a key and found none.
pub fn no_key(cpu: &mut Cpu) {
    cpu.host.pad.controller.no_key += 1;
}

fn spell_key(cpu: &mut Cpu, by: i32, round: bool) -> Option<usize> {
    let (chosen, count) = (cpu.r32(SPELLS.0 + PanelRecord::CHOSEN) as i32, cpu.r32(SPELLS.0 + PanelRecord::COUNT) as i32);
    let controller = &mut cpu.host.pad.controller;
    controller.next_group(chosen, count, by, round, Instant::now()).map(|group| controller.key(group))
}

/// The mouse wheel chooses another spell.
pub(super) fn step_spell(cpu: &mut Cpu, by: i32) {
    if let Some(key) = spell_key(cpu, by, true) {
        tap(cpu, key);
    }
}

/// The player's *Skip Conversation* key, pressed and let go.
pub(super) fn skip_talk(cpu: &mut Cpu) {
    let key = cpu.host.pad.controller.key(Command::SkipTalk);
    tap(cpu, key);
}

pub(super) fn tap(cpu: &mut Cpu, key: usize) {
    super::pc::key(cpu, key, true);
    cpu.host.pad.controller.tapped.push((key, Instant::now() + TAP));
}

/// Whether the right stick is what looks around now, not the player's mouse.
pub fn stick_looks(cpu: &Cpu) -> bool {
    let controller = &cpu.host.pad.controller;
    controller.look_key.is_some() || controller.looked.is_some_and(|gone| gone.elapsed() < LOOK_GONE)
}

/// The view's angle, moved on by the stick: 0 is level, more looks further down, and
/// `limit` is the most either way. For `mods/stick_look.rs`; a second call at once adds
/// nothing.
pub fn tilt(cpu: &mut Cpu, angle: i32, limit: i32, reversed: bool) -> i32 {
    let pushed = &mut cpu.host.pad.controller.pushed;
    if reversed {
        *pushed = -*pushed;
    }
    let angle = tilted(angle, pushed, limit);
    if reversed {
        *pushed = -*pushed;
    }
    angle
}

fn stop_looking(cpu: &mut Cpu) {
    let controller = &mut cpu.host.pad.controller;
    let (key, middle) = (controller.look_key.take(), controller.middle.take());
    controller.pushed = 0.0;
    if let Some(middle) = middle {
        cpu.host.pointer = middle;
    }
    if let Some(key) = key {
        cpu.host.pad.controller.looked = Some(Instant::now());
        super::pc::key(cpu, key, false);
    }
}

/// A key of the player's keyboard goes down or up.
pub fn player_key(cpu: &mut Cpu, key: usize, down: bool) {
    if super::modern::key(cpu, key, down) {
        return;
    }
    let given = if CROUCH_TOGGLES.load(Ordering::Relaxed) { cpu.host.pad.controller.toggled_key(key, down) } else { Some((key, down)) };
    if let Some((key, down)) = given {
        super::pc::key(cpu, key, down);
    }
}

/// Lets go of the key that is kept down to crouch.
fn stand_up(cpu: &mut Cpu) {
    if let Some(key) = cpu.host.pad.controller.crouched.take() {
        super::pc::key(cpu, key, false);
    }
}

/// Holds the walking keys for these commands and lets go of the others.
fn walk(cpu: &mut Cpu, commands: &[Command]) {
    let controller = &mut cpu.host.pad.controller;
    let wanted: Vec<usize> = commands.iter().map(|command| controller.key(*command)).collect();
    let before = std::mem::replace(&mut controller.walked, wanted.clone());
    for key in before.iter().filter(|key| !wanted.contains(key)) {
        super::pc::key(cpu, *key, false);
    }
    for key in wanted.iter().filter(|key| !before.contains(key)) {
        super::pc::key(cpu, *key, true);
    }
}

fn look(cpu: &mut Cpu, stick: [f32; 2], elapsed: f32) {
    if super::modern::on() {
        // `curve` is 0 in the dead zone.
        let controller = &mut cpu.host.pad.controller;
        controller.modern.stick_turned += curve(stick[0]) * LOOK_TURN * elapsed;
        controller.pushed += curve(stick[1]) * elapsed;
        return;
    }
    if stick.iter().all(|push| push.abs() <= DEAD_ZONE) {
        stop_looking(cpu);
        return;
    }
    let controller = &mut cpu.host.pad.controller;
    if controller.look_key.is_none() {
        let key = controller.key(Command::Look);
        controller.look_key = Some(key);
        super::pc::key(cpu, key, true);
    } else if let Some((x, y)) = controller.middle {
        controller.pushed += curve(stick[1]) * elapsed;
        cpu.host.pointer = ((x as i32 + looking(stick[0])).clamp(0, 639) as u32, y);
    }
}

/// Called about once a millisecond (`pc::service`).
pub fn advance(cpu: &mut Cpu, elapsed: f32) {
    let now = Instant::now();
    let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut cpu.host.pad.controller.tapped).into_iter().partition(|(_, until)| now >= *until);
    cpu.host.pad.controller.tapped = waiting;
    for (key, _) in due {
        super::pc::key(cpu, key, false);
    }

    let frames = level_frames(cpu) as u32;
    let level = cpu.host.pad.controller.sees_level(frames, now, super::modern::on());
    if level != cpu.host.pad.controller.level {
        walk(cpu, &[]);
        stop_looking(cpu);
        stand_up(cpu);
        super::modern::let_go(cpu);
        // The player may have changed keys in the menu just left.
        if let Some(keys) = game_keys::read(cpu) {
            let reached = game_keys::reach(cpu, &keys, COMMANDS.map(|(name, _)| name));
            let controller = &mut cpu.host.pad.controller;
            controller.keys = Some(reached);
            controller.crouch_keys = keys.keys_of(name_of(Command::Crouch));
            controller.modern.mouse_keys = super::modern::mouse_keys(&keys);
        }
        let controller = &mut cpu.host.pad.controller;
        controller.level = level;
        controller.level_since = level.then_some(now);
        controller.pointer = false;
        controller.panel_open = false;
        controller.arrows = false;
        controller.item_click = ItemClick::None;
    }
    if cpu.host.pad.controller.back.is_some_and(|since| now.duration_since(since) >= SAVE_HOLD) {
        cpu.host.pad.controller.back = None;
        println!("controller: Back held, quick save");
        let key = cpu.host.pad.controller.key(Command::Save);
        tap(cpu, key);
    }

    let [left, right] = cpu.host.pad.sticks;
    if !level {
        if gamepad::move_pointer(cpu, [left, right], elapsed) {
            cpu.host.pad.controller.arrows = false;
        }
        return;
    }
    walk(cpu, &walking(left));
    let open = INVENTORY.is_open(cpu, PanelRecord::DOWN) || SPELLS.is_open(cpu, PanelRecord::ACROSS);
    cpu.host.pad.controller.follow_panels(open);
    if cpu.host.pad.controller.pointer {
        stop_looking(cpu);
        gamepad::move_pointer(cpu, [right, [0.0; 2]], elapsed);
    } else {
        look(cpu, right, elapsed);
    }
}

/// A button, or a trigger past its threshold, goes down or up.
pub fn button(cpu: &mut Cpu, button: u8, down: bool) {
    if !down {
        if button == BACK && cpu.host.pad.controller.back.take().is_some() {
            tap(cpu, TAB);
        }
        let held = &mut cpu.host.pad.controller.buttons;
        if let Some(at) = held.iter().position(|(held, _)| *held == button) {
            match held.remove(at).1 {
                Held::Key(key) => super::pc::key(cpu, key, false),
                Held::Click(flag) => gamepad::click(cpu, flag, false),
            }
        }
        return;
    }
    let naming = if button == A && !cpu.host.pad.controller.level { name_field(cpu) } else { None };
    if naming.is_some_and(|name| cpu.r8(name) == 0) {
        type_next_name(cpu);
        return;
    }
    // Nothing is held for it, so letting go does nothing either.
    if skips_talk(button, cpu.host.pad.controller.level) && super::talk::waits(cpu) {
        skip_talk(cpu);
        return;
    }
    let inventory_open = INVENTORY.is_open(cpu, PanelRecord::DOWN);
    let item = super::player::has_item_in_hand(cpu);
    let controller = &mut cpu.host.pad.controller;
    let instead = if controller.level && item { with_item(button, controller.pointer) } else { None };
    // A name that is there, typed or an older save's, is confirmed with Enter.
    let action = instead.unwrap_or_else(|| action(button, controller.level, controller.pointer, controller.arrows || naming.is_some()));
    if !controller.level && (UP..=RIGHT).contains(&button) {
        controller.arrows = true;
    }
    let hold = match action {
        Action::Nothing => return,
        Action::Click(flag) => Held::Click(flag),
        Action::Key(key) => Held::Key(key),
        Action::Command(Command::Crouch) if CROUCH_TOGGLES.load(Ordering::Relaxed) => {
            let key = controller.key(Command::Crouch);
            let (key, down) = controller.switch_crouch(key);
            super::pc::key(cpu, key, down);
            return;
        }
        Action::Command(command) => Held::Key(controller.key(command)),
        Action::Panel(panel) => Held::Key(controller.key(panel_key(panel, inventory_open))),
        Action::Group(by) => {
            let Some(key) = spell_key(cpu, by, false) else { return };
            cpu.host.pad.controller.buttons.push((button, Held::Key(key)));
            super::pc::key(cpu, key, true);
            return;
        }
        Action::Pointer => {
            controller.switch_pointer();
            return;
        }
        Action::MapOrSave => {
            controller.back = Some(Instant::now());
            return;
        }
    };
    controller.buttons.push((button, hold));
    if let Held::Click(MK_LBUTTON) = hold {
        let puts_away = button == A && controller.level && controller.pointer && item;
        controller.item_click = if puts_away { ItemClick::Pressed } else { ItemClick::None };
    }
    match hold {
        Held::Key(key) => super::pc::key(cpu, key, true),
        Held::Click(flag) => gamepad::click(cpu, flag, true),
    }
}

/// The controller is gone: nothing stays held.
pub fn removed(cpu: &mut Cpu) {
    cpu.host.pad.controller.back = None;
    walk(cpu, &[]);
    stop_looking(cpu);
    stand_up(cpu);
    while let Some((held, _)) = cpu.host.pad.controller.buttons.first().copied() {
        button(cpu, held, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_its_name_in_the_game() {
        // `chosen` stops at a name the game doesn't have.
        let places = COMMANDS.map(|(name, _)| (name, [0x10, -1]));
        let keys = game_keys::tests::chosen(&places);
        assert!(COMMANDS.iter().all(|(name, _)| keys.keys_of(name) == [0x10]));
        assert_eq!(name_of(Command::Group5), "Spell Group 5");
        assert_eq!(name_of(Command::LevelView), "Pitch Reset");
        assert_eq!(name_of(Command::PutAway), "Equip Mouse Item");
    }

    #[test]
    fn an_item_in_the_hand_is_put_away_used_or_put_down() {
        assert_eq!(with_item(A, false), Some(Action::Command(Command::PutAway)));
        assert_eq!(with_item(X, false), Some(Action::Command(Command::UseItem)));
        assert_eq!(with_item(Y, false), Some(Action::Click(MK_LBUTTON)));
        // Over the open bag A clicks on a slot, as without an item.
        assert_eq!(with_item(A, true), None);
        // The others keep their meaning.
        let changed = (0..=RIGHT_TRIGGER).filter(|button| with_item(*button, false).is_some()).collect::<Vec<u8>>();
        assert_eq!(changed, [A, X, Y]);
    }

    #[test]
    fn a_beside_the_open_bag_puts_the_item_away() {
        // On a slot: the interface takes the click, and nothing else happens.
        assert_eq!(item_clicked(ItemClick::Pressed, false, true), (ItemClick::None, false));
        // Over the view: put away, and the world sees neither the press nor its end.
        assert_eq!(item_clicked(ItemClick::Pressed, false, false), (ItemClick::PutAway, true));
        assert_eq!(item_clicked(ItemClick::PutAway, true, false), (ItemClick::None, true));
        // The end of an earlier click comes first.
        assert_eq!(item_clicked(ItemClick::Pressed, true, false), (ItemClick::Pressed, false));
        // The mouse's own click, and Y's, puts the item down.
        for released in [false, true] {
            assert_eq!(item_clicked(ItemClick::None, released, false), (ItemClick::None, false));
        }
    }

    #[test]
    fn a_and_y_skip_a_sentence_in_a_level_and_in_a_room() {
        let skips = |level| (0..=RIGHT_TRIGGER).filter(|button| skips_talk(*button, level)).collect::<Vec<u8>>();
        assert_eq!(skips(true), [A, Y]);
        // Outside a level the right trigger clicks as well.
        assert_eq!(skips(false), [A, Y, RIGHT_TRIGGER]);
    }

    #[test]
    fn the_left_stick_walks_and_runs() {
        assert!(walking([0.2, -0.3]).is_empty());
        assert_eq!(walking([0.0, -0.5]), [Command::Forward]);
        assert_eq!(walking([-0.5, 0.5]), [Command::Backward, Command::SlideLeft]);
        assert_eq!(walking([1.0, 0.0]), [Command::SlideRight, Command::Run]);
    }

    #[test]
    fn the_right_stick_looks_as_far_as_it_is_pushed() {
        assert_eq!([0.1, -0.18].map(looking), [0, 0]);
        // Just past the dead zone the game starts to turn, and a full push is the most.
        assert_eq!([0.2, -1.0, 1.0].map(looking), [10, -80, 80]);
        let half = looking(0.6);
        assert!(half > 15 && half < 45, "{half}");
    }

    #[test]
    fn a_held_stick_tilts_the_view_until_the_limit() {
        let (mut angle, mut pushed, mut seen) = (0, 0.0, Vec::new());
        // A tenth of a full push, for two seconds at 60 frames each: slow, but never still.
        for frame in 1..=120 {
            pushed += 0.1 / 60.0;
            angle = tilted(angle, &mut pushed, 100);
            if frame % 30 == 0 {
                seen.push(angle);
            }
        }
        assert!(seen.windows(2).all(|two| (9..=11).contains(&(two[1] - two[0]))), "{seen:?}");
        // Let go, it stays there; a full push up ends at the other limit.
        pushed = 0.0;
        assert_eq!(tilted(angle, &mut pushed, 100), angle);
        pushed = -5.0;
        assert_eq!(tilted(angle, &mut pushed, 100), -100);
        // No limit known yet: nothing moves.
        pushed = 1.0;
        assert_eq!(tilted(7, &mut pushed, 0), 7);
    }

    #[test]
    fn buttons_act_on_the_screen_that_is_shown() {
        assert_eq!(action(B, true, false, false), Action::Command(Command::Jump));
        assert_eq!(action(B, true, true, false), Action::Click(MK_RBUTTON));
        assert_eq!(action(B, false, false, false), Action::Key(ESCAPE));
        // A picks what the D-pad chose, or clicks where the pointer is.
        assert_eq!(action(A, false, false, true), Action::Key(ENTER));
        assert_eq!(action(A, false, false, false), Action::Click(MK_LBUTTON));
    }

    #[test]
    fn a_panel_brings_the_pointer_and_takes_it_away() {
        let mut controller = Controller::default();
        controller.follow_panels(false);
        assert!(!controller.pointer);
        controller.follow_panels(true);
        assert!(controller.pointer);
        // R3 looks around with the panel still open, until the panel closes and one opens again.
        controller.pointer = false;
        controller.follow_panels(true);
        assert!(!controller.pointer);
        controller.follow_panels(false);
        assert!(!controller.pointer);
        controller.follow_panels(true);
        assert!(controller.pointer);
        controller.follow_panels(false);
        assert!(!controller.pointer);
        // R3 with no panel open stays, too.
        controller.pointer = true;
        controller.follow_panels(false);
        assert!(controller.pointer);
    }

    #[test]
    fn bag_and_equipment_open_a_closed_inventory() {
        for part in [Command::Sack, Command::Body] {
            assert_eq!(panel_key(part, false), Command::Inventory);
            assert_eq!(panel_key(part, true), part);
        }
        for panel in [Command::Inventory, Command::Spells] {
            assert_eq!(panel_key(panel, false), panel);
            assert_eq!(panel_key(panel, true), panel);
        }
    }

    #[test]
    fn a_panel_on_its_way_counts_as_where_it_goes() {
        assert_eq!([0, 1, 2, 3].map(open_state), [true, false, true, false]);
    }

    #[test]
    fn a_level_is_one_whose_frames_go_on() {
        let (mut controller, start) = (Controller::default(), Instant::now());
        let at = |ms| start + Duration::from_millis(ms);
        // A count that never changed is a menu's, whatever it is.
        assert!(!controller.sees_level(7, at(0), false));
        assert!(!controller.sees_level(7, at(100), false));
        assert!(controller.sees_level(8, at(133), false));
        assert!(controller.sees_level(8, at(400), false));
        assert!(!controller.sees_level(8, at(600), false));
    }

    /// Seen with the modern controls on a busy computer (2026-12-27): the mouse and E did nothing for seconds.
    #[test]
    fn a_long_frame_is_no_end_of_a_level() {
        let (mut controller, start) = (Controller::default(), Instant::now());
        let at = |ms| start + Duration::from_millis(ms);
        controller.sees_level(7, at(0), true);
        // A count that changed once, as while loading, still ends as before.
        assert!(controller.sees_level(8, at(100), true));
        controller.level_since = Some(at(100));
        assert!(!controller.sees_level(8, at(600), true));
        // A level that has been going on stands still for a second and a half.
        assert!(controller.sees_level(9, at(2000), true));
        controller.no_key = NO_KEY_IN_A_FRAME;
        assert!(controller.sees_level(9, at(3500), true));
        // The classic controls don't wait.
        assert!(!controller.sees_level(9, at(3500), false));
        // A menu looks for a key again and again; a movie doesn't, but goes on.
        controller.no_key += 1;
        assert!(!controller.sees_level(9, at(3500), true));
        controller.no_key = 0;
        assert!(!controller.sees_level(9, at(4100), true));
    }

    #[test]
    fn a_level_is_loaded_once_it_has_run_for_a_second() {
        let (mut controller, start) = (Controller::default(), Instant::now());
        assert!(!controller.level_settled(start));
        controller.level_since = Some(start);
        // One changed count looks like a level for `LEVEL_GONE`, which isn't enough.
        assert!(!controller.level_settled(start + LEVEL_GONE));
        assert!(controller.level_settled(start + Duration::from_millis(1000)));
    }

    #[test]
    fn a_new_save_gets_the_next_free_number() {
        let saves = ["$1______.000", "$2______.001", "$10_____.000", "$TEST___.000", "$AUTOSAV.XXX", "$99a____.000", "$_______.000", "notes.txt"];
        assert_eq!(saves.map(save_number), [Some(1), Some(2), Some(10), None, None, None, None, None]);
        assert_eq!(next_name(saves.into_iter()), "11");
        assert_eq!(next_name(std::iter::empty()), "1");
    }

    /// "add th launcher to toggle crouch", "for both controller and keyboard" (user, 2026-12-23).
    #[test]
    fn a_second_press_of_x_or_the_key_stands_up() {
        const C: usize = 0x2e;
        const J: usize = 0x24;
        let mut controller = Controller { level: true, crouch_keys: vec![0x2e, 0x24], ..Controller::default() };
        // The key: down for the first press, and let go only at the second, whichever it is.
        assert_eq!([true, false].map(|down| controller.toggled_key(C, down)), [Some((C, true)), None]);
        assert_eq!([true, false].map(|down| controller.toggled_key(J, down)), [Some((C, false)), None]);
        // X crouches and the key stands up, and the other way round.
        assert_eq!(controller.switch_crouch(C), (C, true));
        assert_eq!([true, false].map(|down| controller.toggled_key(C, down)), [Some((C, false)), None]);
        assert_eq!([true, false].map(|down| controller.toggled_key(J, down)), [Some((J, true)), None]);
        assert_eq!(controller.switch_crouch(C), (J, false));
        // Other keys, and this one outside a level, are the game's as they are.
        assert_eq!([true, false].map(|down| controller.toggled_key(0x39, down)), [Some((0x39, true)), Some((0x39, false))]);
        controller.level = false;
        assert_eq!(controller.toggled_key(C, true), Some((C, true)));
        // Pressed there and let go in a level: the game sees both.
        controller.level = true;
        assert_eq!(controller.toggled_key(C, false), Some((C, false)));
    }

    #[test]
    fn spell_groups_stop_at_both_ends() {
        let (mut controller, start) = (Controller::default(), Instant::now());
        // The game's own choice stays 0 here, as it does for a moment after a quick press.
        assert_eq!(controller.next_group(0, 6, -1, false, start), Some(Command::Group0));
        assert_eq!((0..9).map(|_| controller.next_group(0, 6, 1, false, start)).last(), Some(Some(Command::Group5)));
        assert_eq!(controller.next_group(0, 6, -1, false, start), Some(Command::Group4));
        // Later the game's counts, such as a spell chosen with F2, and no more than there are.
        let later = start + Duration::from_secs(1);
        assert_eq!(controller.next_group(1, 3, 1, false, later), Some(Command::Group2));
        assert_eq!(controller.next_group(1, 3, 1, false, later), Some(Command::Group2));
        assert_eq!(controller.next_group(0, 0, 1, true, later + Duration::from_secs(1)), None);
    }
}
