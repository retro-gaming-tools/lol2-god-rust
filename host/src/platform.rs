//! What differs between the systems a game is built for when it starts: the
//! thread it runs on, that thread's stack, and where SDL3's library is looked
//! for. macOS came from a contributor (inc-tiro-twm-rust pull request 1,
//! 2026-12-13), after FAKK 2's (hmf2-rust pull request 5); nothing here builds
//! or runs it, so the choices are kept in functions of the system's name that
//! the Linux tests can call.
//!
//! The generated `build.rs` uses this crate too, as a build dependency, so the
//! stack size the linker gives macOS's main thread is the one written here.

/// The host stack the game runs on, in bytes: Rust frames stand in for the
/// guest's calls, so it has to be deep.
pub const HOST_STACK: usize = 512 * 1024 * 1024;

/// SDL's Cocoa window has to live on the main thread, so on macOS the game
/// runs there; elsewhere it gets a thread of its own with `HOST_STACK`.
pub fn game_on_main_thread(os: &str) -> bool {
    os == "macos"
}

/// The arguments the generated `build.rs` passes to the linker for a target
/// system (`CARGO_CFG_TARGET_OS`): on macOS the main thread's stack size,
/// since the game runs there.
pub fn link_arguments(os: &str) -> Vec<String> {
    if game_on_main_thread(os) {
        vec![format!("-Wl,-stack_size,{HOST_STACK:#x}")]
    } else {
        Vec::new()
    }
}

/// The names SDL3's library is tried by on a system, in order: beside the
/// program first, then wherever the system's loader looks. On macOS that
/// loader doesn't search Homebrew's folder on Apple Silicon (or MacPorts'),
/// so those are tried by their full path at the end.
pub fn sdl_libraries(os: &str) -> &'static [&'static str] {
    match os {
        "windows" => &["SDL3.dll"],
        "macos" => &[
            "@executable_path/libSDL3.0.dylib",
            "libSDL3.0.dylib",
            "/opt/homebrew/lib/libSDL3.0.dylib",
            "/usr/local/lib/libSDL3.0.dylib",
            "/opt/local/lib/libSDL3.0.dylib",
        ],
        _ => &["./libSDL3.so.0", "libSDL3.so.0", "libSDL3.so"],
    }
}

/// Runs the game's `start` where this system needs it (see
/// `game_on_main_thread`) and waits for it. False when it panicked.
pub fn run_game(start: impl FnOnce() + Send + 'static) -> bool {
    run_game_on(std::env::consts::OS, start)
}

fn run_game_on(os: &str, start: impl FnOnce() + Send + 'static) -> bool {
    if game_on_main_thread(os) {
        return std::panic::catch_unwind(std::panic::AssertUnwindSafe(start)).is_ok();
    }
    // Named, so that a crash report tells the game's thread from a library's.
    let thread = std::thread::Builder::new().name("game".to_string()).stack_size(HOST_STACK).spawn(start);
    thread.expect("couldn't start the game's thread").join().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_macos_runs_the_game_on_the_main_thread_with_a_linked_stack() {
        assert!(game_on_main_thread("macos"));
        assert!(!game_on_main_thread("linux"));
        assert!(!game_on_main_thread("windows"));
        assert_eq!(link_arguments("macos"), vec!["-Wl,-stack_size,0x20000000".to_string()]);
        assert!(link_arguments("linux").is_empty());
        assert!(link_arguments("windows").is_empty());
    }

    #[test]
    fn sdl_is_looked_for_beside_the_program_first_then_in_homebrew_on_macos() {
        assert_eq!(sdl_libraries("linux"), ["./libSDL3.so.0", "libSDL3.so.0", "libSDL3.so"]);
        assert_eq!(sdl_libraries("windows"), ["SDL3.dll"]);
        let mac = sdl_libraries("macos");
        assert_eq!(mac[0], "@executable_path/libSDL3.0.dylib");
        assert!(mac.contains(&"/opt/homebrew/lib/libSDL3.0.dylib"));
        assert!(mac.iter().all(|name| name.ends_with(".dylib")));
    }

    #[test]
    fn the_game_runs_on_its_own_thread_except_on_macos() {
        let caller = std::thread::current().id();
        let (sender, receiver) = std::sync::mpsc::channel();
        let send = sender.clone();
        assert!(run_game_on("linux", move || send.send((std::thread::current().id(), std::thread::current().name().map(str::to_string))).unwrap()));
        let (thread, name) = receiver.recv().unwrap();
        assert_ne!(thread, caller);
        assert_eq!(name.as_deref(), Some("game"));
        assert!(run_game_on("macos", move || sender.send((std::thread::current().id(), None)).unwrap()));
        assert_eq!(receiver.recv().unwrap().0, caller);
    }

    #[test]
    fn a_panicking_game_is_reported_on_either_thread() {
        assert!(!run_game_on("linux", || panic!("test panic on the game's thread")));
        assert!(!run_game_on("macos", || panic!("test panic on the calling thread")));
    }
}
