//! The PC's hardware, for recompiled DOS programs: the timer chip, the
//! interrupt controller and the keyboard.
//!
//! A DOS game hooks the timer interrupt (8) and the keyboard interrupt (9)
//! and programs the timer's rate itself. Translated code can't be interrupted
//! in the middle, so the runtime runs those handlers at safe points, the
//! backward jumps of the game's loops (see `Cpu::poll`), as often as the
//! hardware would have: the timer at the rate the game set, the keyboard once
//! for each key that went down or up, with its scan code on port 0x60.
//!
//! The same safe points pump the window's input, the sound and the picture,
//! which a Windows program's message loop does for it.

use crate::cpu::Cpu;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// The timer chip's clock.
const PIT_HZ: f64 = 1_193_182.0;
/// The BIOS's tick count, which DOS's clock reads.
const BIOS_TICKS: u32 = 0x46c;
/// The BIOS's rate: the timer's slowest, 65536 counts.
const BIOS_PERIOD: Duration = Duration::from_nanos(54_925_400);
/// How far behind the timer may fall before it skips ahead, after a pause.
const FURTHEST_BEHIND: Duration = Duration::from_millis(250);
const TIMER_VECTOR: u8 = 8;
const KEYBOARD_VECTOR: u8 = 9;
const TIMER_IRQ: u8 = 1;
const KEYBOARD_IRQ: u8 = 2;

pub struct Pc {
    /// The timer's count for channel 0, and the low byte of one being written.
    divisor: u32,
    low_byte: Option<u8>,
    next_tick: Instant,
    next_bios_tick: Instant,
    /// The interrupt controller's mask: a set bit holds that line back.
    mask: u8,
    /// Scan codes waiting for the keyboard interrupt, and the one on port 0x60.
    keys: VecDeque<u8>,
    scancode: u8,
    /// A handler is running; another can't start until it ends.
    in_interrupt: bool,
    /// When the tick whose handler is running was due: earlier than now for a late one.
    tick_due: Option<Instant>,
}

impl Default for Pc {
    fn default() -> Pc {
        Pc {
            divisor: 65536,
            low_byte: None,
            next_tick: Instant::now(),
            next_bios_tick: Instant::now(),
            mask: 0,
            keys: VecDeque::new(),
            scancode: 0,
            in_interrupt: false,
            tick_due: None,
        }
    }
}

impl Pc {
    fn period(&self) -> Duration {
        Duration::from_secs_f64(self.divisor.max(1) as f64 / PIT_HZ)
    }
}

/// A port this module answers, read: `None` for the others.
pub fn read(cpu: &mut Cpu, port: u16) -> Option<u32> {
    let pc = &mut cpu.host.pc;
    Some(match port {
        0x60 => pc.scancode as u32,
        // The keyboard controller's status: a byte waits when one does.
        0x64 => u32::from(!pc.keys.is_empty()),
        0x61 => 0x20,
        0x21 => pc.mask as u32,
        0x20 | 0xa0 | 0xa1 => 0,
        // The timer's count: near enough, from the time since the last tick.
        0x40 => {
            let left = pc.next_tick.saturating_duration_since(Instant::now()).as_secs_f64() * PIT_HZ;
            (left as u32) & 0xff
        }
        _ => return None,
    })
}

/// A port this module answers, written: false for the others.
pub fn write(cpu: &mut Cpu, port: u16, value: u32) -> bool {
    let pc = &mut cpu.host.pc;
    match port {
        // The timer's control word: a new count for channel 0 follows, low
        // byte first.
        0x43 => {
            if value >> 6 == 0 {
                pc.low_byte = None;
            }
        }
        0x40 => match pc.low_byte.take() {
            None => pc.low_byte = Some(value as u8),
            Some(low) => {
                let count = (value & 0xff) << 8 | low as u32;
                pc.divisor = if count == 0 { 65536 } else { count };
                println!("timer: the program set the PIT count to {} ({:.1} ticks a second)", pc.divisor, PIT_HZ / pc.divisor as f64);
                pc.next_tick = Instant::now() + pc.period();
            }
        },
        0x21 => pc.mask = value as u8,
        // End of interrupt, and the second controller: nothing to do.
        0x20 | 0xa0 | 0xa1 | 0x61 | 0x42 => {}
        _ => return false,
    }
    true
}

/// Queues a key for the keyboard interrupt, from its DirectInput code: the
/// scan code, with 0x80 for keys that send 0xE0 first. A release sets the
/// top bit of the code.
pub fn key(cpu: &mut Cpu, code: usize, down: bool) {
    const EXTENDED: usize = 0x80;
    if code & EXTENDED != 0 {
        cpu.host.pc.keys.push_back(0xe0);
    }
    let release = if down { 0 } else { 0x80 };
    cpu.host.pc.keys.push_back((code & 0x7f) as u8 | release);
}

/// Calls the program's handler for an interrupt, as the processor would:
/// the flags, the code selector and a return address on its stack, and the
/// handler's `iretd` takes them off. Registers come back as they were.
fn call_handler(cpu: &mut Cpu, vector: u8) -> bool {
    let Some(&(_, offset)) = cpu.host.dos.vectors.get(&vector) else { return false };
    if offset == 0 {
        return false;
    }
    let saved = super::timers::Registers::of(cpu);
    let flags = cpu.flags();
    cpu.push(flags);
    cpu.push(super::dos::FLAT as u32);
    cpu.push(0);
    cpu.df = false;
    cpu.call(offset);
    saved.restore(cpu);
    true
}

/// The timer's next tick, for a timer that may have fallen behind: it keeps the ticks of
/// the last `FURTHEST_BEHIND` and skips older ones. Skipping them all left one tick for
/// each long wait, and a game that times by its ticks nearly stood still: Lands of Lore
/// II's fade of half a second took minutes while a slow machine drew it (2026-12-26).
fn not_too_late(next: Instant, now: Instant) -> Instant {
    now.checked_sub(FURTHEST_BEHIND).map_or(next, |earliest| next.max(earliest))
}

/// The time by the program's timer, which the sound card's playhead goes by: in the timer's
/// handler when its tick was due, and before late ticks are made up when the next one was.
pub(crate) fn timer_time(cpu: &Cpu) -> Instant {
    let pc = &cpu.host.pc;
    match pc.tick_due {
        Some(due) => due,
        None if timer_runs(cpu) => pc.next_tick.min(Instant::now()),
        None => Instant::now(),
    }
}

fn timer_runs(cpu: &Cpu) -> bool {
    cpu.host.pc.mask & TIMER_IRQ == 0 && cpu.host.dos.vectors.contains_key(&TIMER_VECTOR)
}

/// Gives the program the timer's ticks up to `now`, and no further: a handler slower than the
/// timer's rate would keep a loop to the present going for good. The sound card moves on with
/// each tick. HMI's library looks at the playhead only there, and can't tell a whole turn of
/// its 46 ms ring from none: with the playhead at the present, ticks made up after a longer
/// pause moved the game's clock but not its sounds, and Lands of Lore II took its test sound,
/// late by half a second, for a wrongly set up card (2026-12-28).
fn run_timer(cpu: &mut Cpu, now: Instant) {
    let due = cpu.host.pc.next_tick;
    let next = not_too_late(due, now);
    cpu.host.pc.next_tick = next;
    if next > due {
        super::soundcard::skip(cpu, next - due, next);
    }
    while cpu.host.pc.next_tick <= now {
        let tick = cpu.host.pc.next_tick;
        cpu.host.pc.next_tick += cpu.host.pc.period();
        // What the playhead passed, before the handler mixes over it.
        super::soundcard::service(cpu, tick);
        cpu.host.pc.tick_due = Some(tick);
        call_handler(cpu, TIMER_VECTOR);
        cpu.host.pc.tick_due = None;
    }
    super::soundcard::caught_up(cpu, now.saturating_duration_since(due));
}

/// The port's own menu stopped the game, which goes on now: its timer hears nothing of the
/// time in between, not even `FURTHEST_BEHIND`. The BIOS clock does, as it tells the time.
pub fn resume(cpu: &mut Cpu) {
    let pc = &mut cpu.host.pc;
    pc.next_tick = pc.next_tick.max(Instant::now());
}

/// Runs the hardware's part: called at the program's safe points, about once
/// a millisecond. Interrupts don't nest, as the processor holds them back
/// while one is handled.
pub fn service(cpu: &mut Cpu) {
    super::closing::overdue(cpu);
    if cpu.host.pc.in_interrupt {
        return;
    }
    cpu.host.pc.in_interrupt = true;
    // A DOS program has no message loop, so scripted steps and the
    // controller are served here, as `PeekMessage` serves them for Windows.
    super::script::advance(cpu);
    super::gamepad::advance(cpu);
    super::video::pump(cpu);
    super::audio::pump(cpu);
    let now = Instant::now();

    // The BIOS clock, which DOS's time and some games read.
    while cpu.host.pc.next_bios_tick <= now {
        cpu.host.pc.next_bios_tick += BIOS_PERIOD;
        let ticks = cpu.r32(BIOS_TICKS).wrapping_add(1);
        cpu.w32(BIOS_TICKS, ticks);
    }

    // The keyboard: one scan code per interrupt.
    if cpu.host.pc.mask & KEYBOARD_IRQ == 0 {
        if let Some(code) = cpu.host.pc.keys.pop_front() {
            cpu.host.pc.scancode = code;
            call_handler(cpu, KEYBOARD_VECTOR);
        }
    }

    // The mouse driver's calls to the program's handler.
    super::dos::mouse_events(cpu);

    // The timer, as often as its count says.
    if timer_runs(cpu) {
        run_timer(cpu, now);
    }
    // The sound card's block ends, for a program that drives one.
    super::soundcard::service(cpu, now);
    cpu.host.pc.in_interrupt = false;
}

/// Whether the interrupt controller lets a line through (for the sound card).
pub(crate) fn irq_open(cpu: &Cpu, irq: u8) -> bool {
    irq >= 8 || cpu.host.pc.mask & (1 << irq) == 0
}

/// Calls the program's handler for a hardware line, as the controller would:
/// lines 0 to 7 are vectors 8 to 0Fh, lines 8 to 15 are 70h to 77h.
pub(crate) fn raise(cpu: &mut Cpu, irq: u8) -> bool {
    let vector = if irq < 8 { 8 + irq } else { 0x70 + irq - 8 };
    irq_open(cpu, irq) && call_handler(cpu, vector)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many ticks of `period` the timer gives at `now`, as `service` counts them.
    fn ticks(next: Instant, now: Instant, period: Duration) -> u32 {
        let (mut next, mut count) = (not_too_late(next, now), 0);
        while next <= now {
            next += period;
            count += 1;
        }
        count
    }

    #[test]
    fn a_timer_far_behind_keeps_its_last_quarter_second() {
        let (start, period) = (Instant::now(), Duration::from_millis(2));
        for late in [300, 1000, 60_000] {
            let now = start + Duration::from_millis(late);
            assert_eq!(ticks(start, now, period), 126, "{late} ms late");
        }
    }

    /// Where the test's timer handler is, and what it keeps: the ticks, the playhead's last
    /// position in bytes, and the bytes it moved on, as HMI's library reckons them.
    const HANDLER: u32 = 0x9000;
    const TICKS: u32 = 0x5000;
    const POSITION: u32 = 0x5004;
    const MOVED: u32 = 0x5008;
    const RING: u32 = 4096;

    fn library(cpu: &mut Cpu) {
        let low = super::super::soundcard::read(cpu, 0xc6).unwrap();
        let high = super::super::soundcard::read(cpu, 0xc6).unwrap();
        // Words left, less one.
        let position = RING - ((high << 8 | low) + 1) * 2;
        let (ticks, last, moved) = (cpu.r32(TICKS), cpu.r32(POSITION), cpu.r32(MOVED));
        cpu.w32(TICKS, ticks + 1);
        cpu.w32(POSITION, position);
        cpu.w32(MOVED, moved + (position + RING - last) % RING);
        // The interrupt's return: address, selector and flags.
        cpu.esp += 12;
    }

    /// Plays the card for ten seconds of 120 Hz ticks with a pause of `pause` ms between
    /// rounds, and gives the seconds that passed by the ticks and by the sound.
    fn play(pause: u64) -> (f64, f64) {
        let mut cpu = crate::cpu::test_cpu();
        cpu.functions.insert(HANDLER, library);
        cpu.host.dos.vectors.insert(TIMER_VECTOR, (super::super::dos::FLAT, HANDLER));
        let start = Instant::now();
        cpu.host.pc.divisor = 9943;
        cpu.host.pc.next_tick = start;
        super::super::soundcard::test_card(&mut cpu, start, 0x1_3830, RING);
        for round in 1..=10_000 / pause {
            run_timer(&mut cpu, start + Duration::from_millis(round * pause));
        }
        (cpu.r32(TICKS) as f64 * 9943.0 / PIT_HZ, cpu.r32(MOVED) as f64 / 4.0 / 22_050.0)
    }

    #[test]
    fn sounds_keep_step_with_the_clock_when_the_timer_is_late() {
        // In time, late by more than a turn of the ring (46 ms), and later than the timer makes up.
        for pause in [1, 20, 60, 100, 200, 1000] {
            let (clock, sound) = play(pause);
            assert!((clock - sound).abs() < 0.05, "{pause} ms late: {clock:.2} s by the clock, {sound:.2} s of sound");
        }
    }

    #[test]
    fn a_timer_a_little_behind_loses_nothing() {
        let (start, period) = (Instant::now(), Duration::from_millis(2));
        assert_eq!(ticks(start, start + Duration::from_millis(200), period), 101);
        assert_eq!(ticks(start + period, start, period), 0);
    }
}
