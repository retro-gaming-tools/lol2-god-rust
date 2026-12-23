//! The folders a port makes under the player's home are named after the game.
//! A title's colon, as in "Drakan: Order of the Flame", stays out of them:
//! Windows refuses it, and it's awkward in a Linux shell. Folders that an
//! earlier build made with it stay in use while they're the only ones with
//! anything in them, so that no settings, installs or saves are left behind.
//! (Until 2026-12-11 the shared runtime, Drakan and FAKK 2 each had this file
//! and it was changed in all of them by hand; now it's here, for every runtime.)

use std::path::{Path, PathBuf};

/// A title as a folder's name has it: without the characters that a file name
/// can't have everywhere.
pub fn without_marks(title: &str) -> String {
    title.chars().filter(|character| !"<>:\"/\\|?*".contains(*character)).collect()
}

/// A game's XDG settings and data folders.
pub type Folders = (PathBuf, PathBuf);

/// `new`, unless of the two only `old`, an earlier build's, hold anything.
pub fn in_use(new: Folders, old: Folders) -> Folders {
    let holds = |folder: &Path| std::fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_some());
    let used = |folders: &Folders| holds(&folders.0) || holds(&folders.1);
    if used(&old) && !used(&new) {
        old
    } else {
        new
    }
}

/// The settings file to use: `path`, in SDL's folder for the title without its
/// marks, unless only an earlier build's, under the full `title`, is there.
pub fn settings_file_in_use(path: PathBuf, title: &str) -> PathBuf {
    let earlier = (|| Some(path.parent()?.with_file_name(title).join(path.file_name()?)))();
    match earlier {
        Some(earlier) if !path.exists() && earlier.exists() => earlier,
        _ => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct Home(PathBuf);

    impl Home {
        fn new() -> Home {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let root = std::env::temp_dir().join(format!("folder names {} {}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            Home(root)
        }

        fn folders(&self, name: &str) -> Folders {
            (self.0.join("config").join(name), self.0.join("data").join(name))
        }

        fn put(&self, path: &Path) {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "something").unwrap();
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_titles_colon_stays_out_of_the_name() {
        assert_eq!(without_marks("Drakan: Order of the Flame"), "Drakan Order of the Flame");
        assert_eq!(without_marks("Heavy Metal: F.A.K.K. 2"), "Heavy Metal F.A.K.K. 2");
        assert_eq!(without_marks("Dungeon Keeper 2"), "Dungeon Keeper 2");
        assert_eq!(without_marks(r#"a<b>c:d"e/f\g|h?i*j"#), "abcdefghij");
    }

    #[test]
    fn new_players_get_the_new_folders() {
        let home = Home::new();
        let (new, old) = (home.folders("game"), home.folders("ga:me"));
        assert_eq!(in_use(new.clone(), old.clone()), new);
        // Empty ones left by an earlier build don't count.
        std::fs::create_dir_all(&old.1).unwrap();
        assert_eq!(in_use(new.clone(), old), new);
    }

    #[test]
    fn earlier_folders_with_something_in_them_stay_in_use() {
        for which in 0..2 {
            let home = Home::new();
            let (new, old) = (home.folders("game"), home.folders("ga:me"));
            home.put(&[&old.0, &old.1][which].join("file"));
            assert_eq!(in_use(new.clone(), old.clone()), old);
            // Until the new ones are in use too.
            home.put(&new.0.join("file"));
            assert_eq!(in_use(new.clone(), old), new);
        }
    }

    #[test]
    fn an_earlier_settings_file_stays_in_use() {
        let home = Home::new();
        let new = home.0.join("Game Two").join("settings.ini");
        let old = home.0.join("Game: Two").join("settings.ini");
        // SDL gives the folder with a slash at its end.
        assert_eq!(settings_file_in_use(new.clone(), "Game: Two"), new);
        home.put(&old);
        assert_eq!(settings_file_in_use(new.clone(), "Game: Two"), old);
        home.put(&new);
        assert_eq!(settings_file_in_use(new.clone(), "Game: Two"), new);
    }
}
