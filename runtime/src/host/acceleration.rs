//! Hardware acceleration on from the first start of a new installation (user, 2026-12-23).
//!
//! The game turns acceleration on by itself when it finds a 3dfx card and its `OPTIONS.INI`
//! says nothing, as with the CDs. GOG's file says Off, since GOG's copy finds no card. So the
//! port changes that one line, once for each game folder, and only where a graphics card
//! draws. From then on the game's own option decides: a player who turns it off keeps it off.
//!
//! The folders it's done for are in the launcher's settings (`KEY`).

use super::{kernel32, launcher};
use crate::cpu::Cpu;
use std::path::Path;
use std::sync::Mutex;

/// The settings' line: the folders done, separated by `SEPARATOR`. It's written even when
/// empty, which tells settings of this version from those of 0.50-beta.
const KEY: &str = "acceleration_set";
const SEPARATOR: char = '|';
/// The option in the game's `OPTIONS.INI`.
const OPTION: &[u8] = b"Acceleration_Toggle";
/// Lets a scripted run, such as a zone, count as a new installation's first start. It leaves
/// the settings alone.
const TEST_ARGUMENT: &str = "--new-installation";

/// The game folders this is done for.
static DONE: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// This start's game folder, as the player chose it, and whether to remember it.
static CHOSEN: Mutex<Option<(String, bool)>> = Mutex::new(None);

/// Takes the folders from the saved settings, for every start, the launcher's or not.
pub fn read_settings(settings: &str) {
    *DONE.lock().unwrap() = done_in(settings);
}

/// The line for the saved settings.
pub fn setting_line() -> String {
    format!("{KEY}={}\n", listed(&DONE.lock().unwrap()))
}

/// Notes the folder (or disc image) the player starts, in its full form as it's saved.
/// Scripted and headless runs keep the game's file as it is.
pub fn choose(folder: String, arguments: &[String]) {
    let scripted = std::env::var("RECOMP_SCRIPT").is_ok_and(|script| !script.trim().is_empty()) || std::env::var_os("RECOMP_HEADLESS").is_some();
    let asked = arguments.iter().any(|argument| argument == TEST_ARGUMENT);
    *CHOSEN.lock().unwrap() = (!scripted || asked).then_some((folder, !scripted));
}

/// Called when the window is open, so it's known whether a card draws, and before the game's
/// own code runs and reads its options.
pub fn before_the_game(cpu: &Cpu) {
    let Some((folder, remember)) = CHOSEN.lock().unwrap().take() else { return };
    let card = cpu.host.video.as_ref().is_some_and(|video| video.gl().is_some());
    let options = kernel32::host_path(cpu, "OPTIONS.INI");
    let mut done = DONE.lock().unwrap();
    match first_start(&mut done, &folder, card, &options) {
        Ok(false) => return,
        Ok(true) => {}
        Err(problem) => {
            crate::runlog::line(&format!("hardware acceleration left as it is: {} can't be changed: {problem}", options.display()));
            return;
        }
    }
    if remember {
        launcher::save_setting(cpu.host.title, KEY, &listed(&done));
    }
}

/// Turns acceleration on in the file `options` when a card draws and `folder` isn't in
/// `done`, and puts it there. Whether `done` changed. Without a card the folder stays new.
fn first_start(done: &mut Vec<String>, folder: &str, card: bool, options: &Path) -> std::io::Result<bool> {
    if !card || done.iter().any(|known| known == folder) {
        return Ok(false);
    }
    // No file, or none with the option: the game turns it on itself.
    let text = match std::fs::read(options) {
        Ok(text) => text,
        Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(problem) => return Err(problem),
    };
    if let Some(changed) = turned_on(&text) {
        // Written beside it first, so a full disk can't cost the player their options.
        let new = options.with_extension("NEW");
        let written = std::fs::write(&new, changed).and_then(|()| std::fs::rename(&new, options));
        if let Err(problem) = written {
            let _ = std::fs::remove_file(&new);
            return Err(problem);
        }
        crate::runlog::line("new installation: hardware acceleration turned on in the game's OPTIONS.INI");
    }
    done.push(folder.to_string());
    Ok(true)
}

/// `OPTIONS.INI` with acceleration on, or `None` if it isn't off there. Every other byte
/// stays, line ends too: with others the game reads the file wrongly.
fn turned_on(options: &[u8]) -> Option<Vec<u8>> {
    let mut changed = Vec::with_capacity(options.len());
    let mut found = false;
    for line in options.split_inclusive(|byte| *byte == b'\n') {
        let text = line.trim_ascii_end();
        let equals = text.iter().position(|byte| *byte == b'=');
        match equals {
            Some(at) if text[..at].trim_ascii().eq_ignore_ascii_case(OPTION) && text[at + 1..].trim_ascii().eq_ignore_ascii_case(b"Off") => {
                changed.extend_from_slice(&text[..=at]);
                changed.extend_from_slice(b"On");
                changed.extend_from_slice(&line[text.len()..]);
                found = true;
            }
            _ => changed.extend_from_slice(line),
        }
    }
    found.then_some(changed)
}

/// The folders in the saved settings. Settings without the line are 0.50-beta's: that
/// player may have turned acceleration off, so the folder they name counts as done.
fn done_in(settings: &str) -> Vec<String> {
    let value = |wanted: &str| settings.lines().filter_map(|line| line.split_once('=')).find(|(key, _)| key.trim() == wanted).map(|(_, value)| value.trim());
    let folders = value(KEY).map(|list| list.split(SEPARATOR).collect()).or_else(|| value("folder").map(|folder| vec![folder]));
    folders.unwrap_or_default().into_iter().filter(|folder| !folder.is_empty()).map(str::to_string).collect()
}

fn listed(folders: &[String]) -> String {
    folders.join(&SEPARATOR.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOG: &[u8] = b"[Video]\r\nGamma=0\r\n\r\n[Acceleration]\r\nAcceleration_Card=Primary\r\nAcceleration_Toggle=Off\r\n";
    const ON: &[u8] = b"[Video]\r\nGamma=0\r\n\r\n[Acceleration]\r\nAcceleration_Card=Primary\r\nAcceleration_Toggle=On\r\n";

    #[test]
    fn only_the_acceleration_line_changes() {
        assert_eq!(turned_on(GOG).as_deref(), Some(ON));
        assert_eq!(turned_on(ON), None);
        // The CDs' file has no such line, and the game decides.
        assert_eq!(turned_on(b"[Video]\r\nRun_Intro=Off\r\n"), None);
        assert_eq!(turned_on(b""), None);
        // The last line without an end, and a byte that isn't UTF-8.
        assert_eq!(turned_on(b"Name=\xfc\r\nacceleration_toggle = off").as_deref(), Some(&b"Name=\xfc\r\nacceleration_toggle =On"[..]));
    }

    #[test]
    fn acceleration_is_turned_on_once_for_a_folder_and_only_with_a_card() {
        let base = std::env::temp_dir().join(format!("acceleration-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let options = base.join("OPTIONS.INI");
        let mut done = Vec::new();
        std::fs::write(&options, GOG).unwrap();
        // No card: nothing happens, and a card put in later still counts as the first start.
        assert!(!first_start(&mut done, "/games/lol2", false, &options).unwrap());
        assert_eq!((std::fs::read(&options).unwrap(), done.len()), (GOG.to_vec(), 0));
        assert!(first_start(&mut done, "/games/lol2", true, &options).unwrap());
        assert_eq!(std::fs::read(&options).unwrap(), ON);
        assert_eq!(std::fs::read_dir(&base).unwrap().count(), 1);
        // The player turns it off in the game: it stays off, also after the settings are saved
        // and read again.
        std::fs::write(&options, GOG).unwrap();
        let mut done = done_in(&format!("folder=/games/lol2\n{KEY}={}\n", listed(&done)));
        assert!(!first_start(&mut done, "/games/lol2", true, &options).unwrap());
        assert_eq!(std::fs::read(&options).unwrap(), GOG);
        // Another folder is another installation.
        assert!(first_start(&mut done, "/games/german", true, &options).unwrap());
        assert_eq!(std::fs::read(&options).unwrap(), ON);
        assert_eq!(done, ["/games/lol2", "/games/german"]);
        // Without the file the game decides, and the folder is done.
        assert!(first_start(&mut done, "/games/cd", true, &base.join("none.ini")).unwrap());
        assert!(!base.join("none.ini").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_player_of_0_50_beta_keeps_their_choice() {
        // Its settings have no line of this, so the folder they name is done.
        assert_eq!(done_in("folder=/games/lol2\nheight=0\n"), ["/games/lol2"]);
        // This version writes the line before the first start, still empty: a new installation.
        assert!(done_in(&format!("folder=/games/lol2\n{KEY}=\n")).is_empty());
        assert_eq!(done_in(&format!("folder=/b\n{KEY}=/a|/b\n")), ["/a", "/b"]);
        // No settings at all, or none that name a folder.
        assert!(done_in("").is_empty());
        assert!(done_in("folder=\nheight=0\n").is_empty());
    }
}
