//! How many frames a second the game draws at most: 60, or the DOS version's 30.
//!
//! Its main loop waits in units of 1/480 s before each frame: 16 (30 a second),
//! or 8 (60) with its option *Variable Frame Rate* on. The game's own clock runs at 60 ticks
//! a second and a frame advances it by whole ticks, so 60 is one tick a frame, and
//! more would draw frames in which nothing moved: no higher rate is offered.
//!
//! The option is off in every game as installed, so the port has its own row, which
//! decides alone (user, 2026-12-23): the wait (patched in `port.json`, `recompPatches`)
//! looks at the byte here in place of the option, and is 16 units at 30 in software too,
//! where the original waits 24 (20 a second).

use crate::cpu::Cpu;

/// The rates offered, the default first.
pub const RATES: [u32; 2] = [60, 30];
pub const DEFAULT: u32 = RATES[0];
/// The byte the patched wait reads, in a part of the runtime's thread block that
/// the program doesn't know of. `port.json` has this address too.
const FAST_WAIT: u32 = 0x7ffd_0800;
const VARIABLE: &str = "RECOMP_FRAME_RATE";

/// The offered rate for a wanted one: 30 up to 30, and 60 above.
pub fn nearest(wanted: u32) -> u32 {
    if wanted <= RATES[1] { RATES[1] } else { RATES[0] }
}

/// `--frame-rate=N`.
pub fn from_arguments(arguments: &[String]) -> Option<u32> {
    arguments.iter().find_map(|argument| argument.strip_prefix("--frame-rate=")?.parse().ok()).map(nearest)
}

/// The other rate, for the launcher's row.
pub fn after(rate: u32) -> u32 {
    if rate == RATES[0] { RATES[1] } else { RATES[0] }
}

/// Keeps the chosen rate for the game's thread. A rate already set wins, as in tests.
pub fn choose(rate: u32) {
    if std::env::var_os(VARIABLE).is_none() {
        std::env::set_var(VARIABLE, rate.to_string());
    }
}

/// Tells the program's main loop, before it starts.
pub fn tell(cpu: &mut Cpu) {
    let rate = std::env::var(VARIABLE).ok().and_then(|value| value.trim().parse().ok()).map_or(DEFAULT, nearest);
    cpu.w8(FAST_WAIT, (rate == RATES[0]) as u8);
    println!("frame rate: up to {rate} a second");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_rates_the_games_clock_allows_are_offered() {
        assert_eq!(DEFAULT, 60);
        assert_eq!([0, 20, 30, 31, 60, 144].map(nearest), [30, 30, 30, 60, 60, 60]);
        assert_eq!((after(60), after(30)), (30, 60));
        let given = |text: &str| from_arguments(&[text.to_string()]);
        assert_eq!((given("--frame-rate=30"), given("--frame-rate=x"), given("--play")), (Some(30), None, None));
    }
}
