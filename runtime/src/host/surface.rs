//! What the game asks of the host, and how the runtime answers.
//!
//! A recompiled game calls into the host in several layers: Windows imports,
//! Glide's functions, DOS and BIOS interrupts, hardware ports, a sound
//! driver's functions. Each of them used to answer in its own way, and a
//! function the runtime didn't act on went by silently (a Glide call fell back
//! to a no-op that returns 0), so a menu option that did nothing was found only
//! by a player. Every layer now reports here the first time the game asks
//! something, with what the runtime did: `Implemented`, `NotNeeded` (nothing to
//! do on a modern host, said why), `Ignored` (answered, but without the effect
//! the game wanted, said what) or `Missing` (not known at all).
//!
//! Each distinct request is named once in the log, as `surface: <layer> <name>
//! <answer>`: `Ignored` and `Missing` always, the rest with `--surface` on the
//! command line. `tools/check-surface.py` reads those lines of a run, and the
//! port's `docs/surface.json` says which of them the user knows about (see
//! `dos-win-porting-tool/docs/host-surface-plan.md`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Implemented,
    /// Answered by doing nothing, because a modern host needs nothing there.
    NotNeeded(&'static str),
    /// Answered without the effect the game wanted.
    Ignored(&'static str),
    /// The runtime knows nothing of it.
    Missing,
}

impl Status {
    /// How bad it is, so that a later and worse answer replaces an earlier one.
    fn rank(self) -> u8 {
        match self {
            Status::Implemented => 0,
            Status::NotNeeded(_) => 1,
            Status::Ignored(_) => 2,
            Status::Missing => 3,
        }
    }

    fn text(self) -> String {
        match self {
            Status::Implemented => "implemented".to_string(),
            Status::NotNeeded(why) => format!("not-needed ({why})"),
            Status::Ignored(what) => format!("ignored ({what})"),
            Status::Missing => "missing".to_string(),
        }
    }
}

struct Entry {
    status: Status,
    name: String,
    /// How often the game asked, and how often at the last mark.
    hits: u64,
    at_mark: u64,
}

type Seen = HashMap<(&'static str, u64), Entry>;

fn seen() -> &'static Mutex<Seen> {
    static SEEN: OnceLock<Mutex<Seen>> = OnceLock::new();
    SEEN.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Set by the first `mark:` step of a script.
static MARKED: AtomicBool = AtomicBool::new(false);

/// Whether the run lists every request, not only the ones that need a look.
pub fn everything() -> bool {
    static OPTION: OnceLock<bool> = OnceLock::new();
    *OPTION.get_or_init(|| std::env::args().any(|argument| argument == "--surface")) || MARKED.load(Ordering::Relaxed)
}

/// A script's `mark:NAME` step: what the game asks for from here to the next
/// mark belongs to NAME (an option being tried, say). From the first mark on,
/// every new request is listed, so the walk shows what each step reached.
pub fn mark(name: &str) {
    MARKED.store(true, Ordering::Relaxed);
    // What the game asked again since the last mark: requests answered other
    // than `implemented` by name and number (a slider that calls the driver
    // again shows here, though it was first reached long before), the others
    // only counted.
    let mut again = Vec::new();
    let mut counted = 0;
    for ((layer, _), entry) in seen().lock().unwrap().iter_mut() {
        if entry.hits > entry.at_mark {
            if entry.status == Status::Implemented {
                counted += 1;
                // With `--surface`, the answered requests are named too.
                if std::env::args().any(|argument| argument == "--surface") {
                    again.push(format!("surface-used: {layer} {} x{}", entry.name, entry.hits - entry.at_mark));
                }
            } else {
                again.push(format!("surface-again: {layer} {} x{}", entry.name, entry.hits - entry.at_mark));
            }
            entry.at_mark = entry.hits;
        }
    }
    again.sort();
    for line in again {
        println!("{line}");
    }
    println!("surface-mark: {name} (before it, {counted} implemented requests were asked again)");
}

/// A stable number for a name, to look a request up without building a string.
pub fn id_of(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The game asked for something in `layer`. `id` tells requests apart (a number
/// or `id_of(name)`), `name` is built only the first time, for the log.
pub fn reached(layer: &'static str, id: u64, name: impl FnOnce() -> String, status: Status) {
    let mut all = seen().lock().unwrap();
    if let Some(entry) = all.get_mut(&(layer, id)) {
        entry.hits += 1;
        if entry.status.rank() >= status.rank() {
            return;
        }
        entry.status = status;
        let line = format!("surface: {layer} {} {}", entry.name, status.text());
        drop(all);
        if status.rank() >= Status::Ignored("").rank() || everything() {
            println!("{line}");
        }
        return;
    }
    let name = name();
    let line = format!("surface: {layer} {name} {}", status.text());
    all.insert((layer, id), Entry { status, name, hits: 1, at_mark: 1 });
    drop(all);
    if status.rank() >= Status::Ignored("").rank() || everything() {
        println!("{line}");
    }
}

/// `reached` for a request known by its name.
pub fn reached_named(layer: &'static str, name: &str, status: Status) {
    reached(layer, id_of(name), || name.to_string(), status);
}

/// What was reached so far, sorted, for tests and reports.
pub fn reached_so_far() -> Vec<(&'static str, u64, Status)> {
    let mut all: Vec<_> = seen().lock().unwrap().iter().map(|(&(layer, id), entry)| (layer, id, entry.status)).collect();
    all.sort_by_key(|&(layer, id, _)| (layer, id));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worse_answer_replaces_a_better_one_and_a_better_one_changes_nothing() {
        reached_named("test-layer", "first", Status::Implemented);
        reached_named("test-layer", "first", Status::Ignored("does nothing"));
        reached_named("test-layer", "first", Status::Implemented);
        let status = reached_so_far().into_iter().find(|&(layer, id, _)| layer == "test-layer" && id == id_of("first")).map(|entry| entry.2);
        assert_eq!(status, Some(Status::Ignored("does nothing")));
    }

    #[test]
    fn names_get_different_ids() {
        assert_ne!(id_of("_grGammaCorrectionValue@4"), id_of("_grSstControl@4"));
        assert_eq!(id_of("same"), id_of("same"));
    }
}
