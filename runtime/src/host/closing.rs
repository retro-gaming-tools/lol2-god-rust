//! Closing the window is a proper end of the game (user, 2026-12-28).
//!
//! While a level is loaded, the game keeps a cache of its data in `CDCACHE.MIX` and a marker,
//! `cdcache2.smf`. Leaving the level writes the cache's index, closes it and deletes the marker.
//! A marker that is still there at the next start makes the game ask whether to build the cache
//! again, as after a crash. So the game's own routine for that runs before the program ends.
//! Deleting the marker alone would leave an old index beside a changed cache.
//!
//! The window's events can come in the middle of a write to the cache. The routine waits until
//! the game looks for a key, which it does on every screen, between two frames and never while
//! it reads or writes (`at_rest`, from `mods/stick_look.rs`).
//!
//! Addresses are `LOLG.DAT` 1.30's linked ones plus 0xff0000, where the program is loaded.

use crate::cpu::Cpu;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Writes the cache's index, closes the cache and deletes the marker (linked 0xe0d50). No
/// arguments; does nothing without a cache.
const CLOSE_CACHE: u32 = 0x010d_0d50;
const MARKER: &str = "cdcache2.smf";
/// The loaded level's flags (linked 0x1a2cdc). All of `LOADED` are set once it is there, and
/// leaving it takes one away before anything is freed.
const LEVEL_FLAGS: u32 = 0x0119_2cdc;
const LOADED: u32 = 0x7;
/// The game ends without its cleanup if it hasn't looked for a key for this long, such as in a
/// film or a level that takes long to load.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// When the window was first asked to close.
static ASKED: OnceLock<Instant> = OnceLock::new();

/// What to do about a window that is to close.
#[derive(Debug, PartialEq)]
enum Next {
    /// Until the game looks for a key.
    Wait,
    /// The game cleans up, then the end.
    CleanUp,
    End,
}

/// `at_rest`: the game looks for a key now. `marker`: it has a cache open, or an earlier run left
/// it so. `loaded`: a level is, so the cache is this run's.
fn next(at_rest: bool, marker: bool, loaded: bool, waited: Duration) -> Next {
    match (marker, at_rest) {
        (false, _) => Next::End,
        (true, true) if loaded => Next::CleanUp,
        // The game asks about the last run's end: its answer is still open.
        (true, true) => Next::End,
        (true, false) if waited >= LONGEST_WAIT => Next::End,
        (true, false) => Next::Wait,
    }
}

fn go_on(cpu: &mut Cpu, at_rest: bool) {
    let Some(asked) = ASKED.get() else { return };
    let marker = super::kernel32::host_path(cpu, MARKER).exists();
    let loaded = cpu.r32(LEVEL_FLAGS) & LOADED == LOADED;
    match next(at_rest, marker, loaded, asked.elapsed()) {
        Next::Wait => {}
        Next::CleanUp => {
            super::call_guest(cpu, CLOSE_CACHE, &[]);
            end("the window was closed, and the game cleaned up");
        }
        Next::End if marker => end("the window was closed, but the game couldn't clean up: it may ask about it at the next start"),
        Next::End => end("the window was closed"),
    }
}

fn end(text: &str) -> ! {
    println!("{text}");
    crate::runlog::line(text);
    std::process::exit(0)
}

/// The player closes the window.
pub fn window(cpu: &mut Cpu) {
    ASKED.get_or_init(Instant::now);
    go_on(cpu, false);
}

/// The player closes the window while a window of the port's own waits for an answer.
pub fn at_once() -> ! {
    end("the window was closed")
}

/// The game looks for a key: nothing of it is half done.
pub fn at_rest(cpu: &mut Cpu) {
    if ASKED.get().is_some() {
        go_on(cpu, true);
    }
}

/// Called about once a millisecond (`pc::service`), for a game that never looks for a key.
pub fn overdue(cpu: &mut Cpu) {
    if ASKED.get().is_some_and(|asked| asked.elapsed() >= LONGEST_WAIT) {
        go_on(cpu, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT_ONCE: Duration = Duration::ZERO;

    #[test]
    fn the_game_cleans_up_only_when_it_looks_for_a_key() {
        assert_eq!(next(false, true, true, AT_ONCE), Next::Wait);
        assert_eq!(next(true, true, true, AT_ONCE), Next::CleanUp);
    }

    #[test]
    fn without_a_cache_the_window_closes_at_once() {
        // In the menu before the first level, and after one was left.
        assert_eq!(next(false, false, false, AT_ONCE), Next::End);
        assert_eq!(next(true, false, true, AT_ONCE), Next::End);
    }

    #[test]
    fn a_cache_of_an_earlier_run_is_left_alone() {
        // The game asks whether to build it again, and no level is loaded yet.
        assert_eq!(next(true, true, false, AT_ONCE), Next::End);
        // A level that still loads: first it has to be there.
        assert_eq!(next(false, true, false, AT_ONCE), Next::Wait);
    }

    #[test]
    fn closing_never_hangs() {
        assert_eq!(next(false, true, true, LONGEST_WAIT), Next::End);
        assert_eq!(next(false, true, false, LONGEST_WAIT), Next::End);
    }
}
