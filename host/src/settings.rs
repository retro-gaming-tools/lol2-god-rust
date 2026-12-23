//! Where a recompiled game's settings and files go: beside the program, or in
//! the XDG folders on Linux, and the file's format (`KEY=VALUE` lines under a
//! header that marks it as ours).
//!
//! What needs SDL stays in the runtime: SDL's own settings folder
//! (`SDL_GetPrefPath`), whether Shift is held, the launcher's `note` log. A
//! function here that has something to log returns it as an `Err`.

use crate::folder_names;
use std::path::PathBuf;
use std::sync::Mutex;

/// An organisation name for SDL's settings folder, shared by every recompiled game.
pub const SETTINGS_OWNER: &str = "Recompiled Games";
pub const USER_SETTINGS_FILE: &str = "launcher.ini";
/// The shared name earlier builds kept beside the program; read only when the program's own
/// file isn't there yet and it names this game's folder, so its settings carry over.
pub const OLD_SETTINGS_FILE: &str = "settings.ini";
/// Marks a settings file as the launcher's, so a game's own file of that name is never overwritten.
pub const SETTINGS_HEADER: &str = "; Launcher settings for this recompiled game\n";

/// The started program's name without its extension (`z-rust`), so that two ports' programs
/// in one folder keep their own settings and logs. Inside an AppImage this is the program in
/// the mount, whose name stays the same from one release to the next.
pub fn program_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|program| program.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "recomp".to_string())
}

/// The settings file beside the program: `<program>.settings.ini`.
pub fn settings_file() -> String {
    format!("{}.settings.ini", program_name())
}

thread_local! {
    static TEST_PROGRAM_FOLDER: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// For a runtime's tests: the folder `program_folder` gives on this thread, instead of the
/// real one; `None` takes it back.
pub fn set_program_folder_for_tests(folder: Option<PathBuf>) {
    TEST_PROGRAM_FOLDER.with(|test| *test.borrow_mut() = folder);
}

/// The folder of the program the player started. An AppImage's program sits in a read-only
/// mount, so for one it's the folder holding the AppImage file.
pub fn program_folder() -> Option<PathBuf> {
    if let Some(folder) = TEST_PROGRAM_FOLDER.with(|folder| folder.borrow().clone()) {
        return Some(folder);
    }
    let program = std::env::var_os("APPIMAGE").map(PathBuf::from).or_else(|| std::env::current_exe().ok())?;
    program.parent().map(|folder| folder.to_path_buf())
}

/// The XDG folders for settings and for data (`<program>.log`, unpacked discs), when the player
/// chose them; `None` keeps everything beside the program (the portable default).
static XDG: Mutex<Option<(PathBuf, PathBuf)>> = Mutex::new(None);

pub fn xdg() -> Option<(PathBuf, PathBuf)> {
    XDG.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}

/// Whether the launcher offers the choice of where files go: only Linux has XDG folders.
pub const XDG_OFFERED: bool = cfg!(target_os = "linux");

/// The XDG base folder from `variable`, or `fallback` under the home folder, as the spec says:
/// a relative path in the variable is ignored.
pub fn xdg_base(variable: &str, fallback: &str) -> Option<PathBuf> {
    let set = std::env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute());
    set.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(fallback)))
}

/// `$XDG_CONFIG_HOME/<game>-rust` and `$XDG_DATA_HOME/<game>-rust`, on Linux.
pub fn xdg_paths(title: &str) -> Option<(PathBuf, PathBuf)> {
    if !XDG_OFFERED {
        return None;
    }
    let (config, data) = (xdg_base("XDG_CONFIG_HOME", ".config")?, xdg_base("XDG_DATA_HOME", ".local/share")?);
    let folders = |title: &str| {
        let name = format!("{}-rust", title.to_lowercase().replace(' ', "-"));
        (config.join(&name), data.join(&name))
    };
    Some(folder_names::in_use(folders(&folder_names::without_marks(title)), folders(title)))
}

/// The game's XDG data folder, whether or not it's in use (Linux).
pub fn xdg_data_folder(title: &str) -> Option<PathBuf> {
    xdg_paths(title).map(|(_, data)| data)
}

/// Linux only: the launcher's "Files kept" row, or `--xdg`, keeps the settings in
/// `$XDG_CONFIG_HOME/<game>-rust` and the data in `$XDG_DATA_HOME/<game>-rust`, for an
/// AppImage kept in a shared folder such as an AppImage manager's. Our `settings.ini` in
/// that settings folder is what keeps the choice for later starts. Called once at the
/// start, before anything is written. An `Err` is a line for the log.
pub fn choose_folders(title: &str, arguments: &[String]) -> Result<(), String> {
    let asked = arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--xdg"));
    let Some((config, _)) = xdg_paths(title) else { return Ok(()) };
    let chosen = [settings_file(), OLD_SETTINGS_FILE.to_string()]
        .iter()
        .any(|name| std::fs::read_to_string(config.join(name)).is_ok_and(|text| text.starts_with(SETTINGS_HEADER)));
    if asked || chosen {
        set_xdg(title, true)?;
    }
    Ok(())
}

/// Switches between the XDG folders and the program's. The XDG ones are made, and a
/// `settings.ini` with only the header marks the choice until the settings are saved there.
/// Switching back removes that `settings.ini` and the folder if it's then empty; the data
/// folder, with any unpacked discs, is left alone. An `Err` is a line for the log: the
/// folders couldn't be made, so the files stay beside the program.
pub fn set_xdg(title: &str, on: bool) -> Result<(), String> {
    let Some((config, data)) = xdg_paths(title) else { return Ok(()) };
    set_xdg_in(config, data, on)
}

fn set_xdg_in(config: PathBuf, data: PathBuf, on: bool) -> Result<(), String> {
    let marker = config.join(settings_file());
    if on {
        let made = std::fs::create_dir_all(&config).is_ok() && std::fs::create_dir_all(&data).is_ok();
        if made && (marker.exists() || std::fs::write(&marker, SETTINGS_HEADER).is_ok()) {
            *XDG.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((config, data));
        } else {
            return Err(format!("couldn't make {} and {}: files stay beside the program", config.display(), data.display()));
        }
    } else {
        *XDG.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        for marker in [marker, config.join(OLD_SETTINGS_FILE)] {
            if std::fs::read_to_string(&marker).is_ok_and(|text| text.starts_with(SETTINGS_HEADER)) {
                let _ = std::fs::remove_file(&marker);
            }
        }
        let _ = std::fs::remove_dir(&config);
    }
    Ok(())
}

/// Whether the XDG folders are in use.
pub fn xdg_on() -> bool {
    xdg().is_some()
}

/// Where the port's own files go: `<program>.log` and unpacked or copied discs. Beside the
/// program, or the XDG data folder.
pub fn files_folder() -> Option<PathBuf> {
    match xdg() {
        Some((_, data)) => Some(data),
        None => program_folder(),
    }
}

/// Where the settings go: beside the program (or in the XDG settings folder),
/// unless a game's own file of that name is there.
pub fn settings_beside_program() -> Option<PathBuf> {
    let folder = match xdg() {
        Some((config, _)) => config,
        None => program_folder()?,
    };
    let path = folder.join(settings_file());
    let ours = std::fs::read_to_string(&path).map_or(!path.exists(), |text| text.starts_with(SETTINGS_HEADER));
    ours.then_some(path)
}

/// `text` (a settings file) with `KEY=VALUE` in place of that key's line, or
/// added at the end.
pub fn with_setting(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key}={value}");
    let mut found = false;
    let mut lines: Vec<String> = text
        .lines()
        .map(|old| if old.split_once('=').is_some_and(|(name, _)| name.trim() == key) { found = true; line.clone() } else { old.to_string() })
        .collect();
    if !found {
        lines.push(line);
    }
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// The XDG choice is one global, which two tests would otherwise change at once.
    fn alone() -> std::sync::MutexGuard<'static, ()> {
        static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
        ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn temp(name: &str) -> PathBuf {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!("recomp host {name} {} {}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_setting_replaces_its_line_or_is_added() {
        assert_eq!(with_setting("a=1\nb=2\n", "b", "3"), "a=1\nb=3\n");
        assert_eq!(with_setting("a=1\n", "b", "3"), "a=1\nb=3\n");
        assert_eq!(with_setting("", "b", "3"), "b=3\n");
        // The key's spaces don't hide it, and another key sharing its start isn't it.
        assert_eq!(with_setting("b =2\nbb=5\n", "b", "3"), "b=3\nbb=5\n");
        // A header comment stays first.
        assert_eq!(with_setting(SETTINGS_HEADER, "vsync", "0"), format!("{SETTINGS_HEADER}vsync=0\n"));
    }

    #[test]
    fn a_relative_xdg_variable_is_ignored() {
        // A variable no one sets, so the test doesn't touch the environment.
        assert_eq!(xdg_base("RECOMP_HOST_TEST_UNSET_VARIABLE", ".config").map(|path| path.ends_with(".config")), std::env::var_os("HOME").map(|_| true));
    }

    #[test]
    fn the_program_folder_can_be_set_for_a_test() {
        let _alone = alone();
        let folder = temp("program");
        set_program_folder_for_tests(Some(folder.clone()));
        assert_eq!(program_folder(), Some(folder.clone()));
        let ours = settings_beside_program().unwrap();
        assert_eq!(ours, folder.join(settings_file()));
        // A game's own file of that name, without our header, is left alone.
        std::fs::write(&ours, "its own settings").unwrap();
        assert_eq!(settings_beside_program(), None);
        std::fs::write(&ours, SETTINGS_HEADER).unwrap();
        assert_eq!(settings_beside_program(), Some(ours));
        set_program_folder_for_tests(None);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn the_xdg_folders_are_made_marked_and_given_back() {
        let _alone = alone();
        let root = temp("xdg");
        let (config, data) = (root.join("config").join("game-rust"), root.join("data").join("game-rust"));
        set_xdg_in(config.clone(), data.clone(), true).unwrap();
        assert_eq!(xdg(), Some((config.clone(), data.clone())));
        assert!(xdg_on());
        assert_eq!(files_folder(), Some(data.clone()));
        // The marker is only the header, which makes the choice stick for later starts.
        assert_eq!(std::fs::read_to_string(config.join(settings_file())).unwrap(), SETTINGS_HEADER);
        // Switching back removes the marker and the empty folder, and leaves the data folder.
        set_xdg_in(config.clone(), data.clone(), false).unwrap();
        assert!(!xdg_on());
        assert!(!config.exists());
        assert!(data.exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn xdg_folders_that_cant_be_made_stay_off() {
        let root = temp("blocked");
        // A file where the folder should be.
        std::fs::write(root.join("config"), "x").unwrap();
        let error = set_xdg_in(root.join("config").join("game-rust"), root.join("data"), true).unwrap_err();
        assert!(error.contains("files stay beside the program"), "{error}");
        let _ = std::fs::remove_dir_all(root);
    }
}
