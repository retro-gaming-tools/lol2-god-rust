//! The launcher from a picked file to the folder that runs (user, 2026-11-22: a
//! German image started the English game's Glide, and its path wasn't saved).
//! The discs are made here and hold no game data.

use super::*;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const ENGLISH: &[(&str, &str)] = &[("XA_3DFX.EXE", "english glide"), ("XA.EXE", "english software")];
const GERMAN: &[(&str, &str)] = &[("XA.EXE", "german software")];
const GERMAN_GLIDE: &str = "german glide";
const PATCHED: &[(&str, &str)] = &[("XA_3DFX.EXE", "patched glide"), ("XA.EXE", "patched software")];
const GLIDE: usize = 0;
const SOFTWARE: usize = 1;

/// A small ISO 9660 image holding these files in its top folder.
fn iso(files: &[(&str, &str)]) -> Vec<u8> {
    const SECTOR: usize = 2048;
    fn record(name: &[u8], sector: usize, size: usize, flags: u8) -> Vec<u8> {
        let mut record = vec![0u8; (33 + name.len() + 1) & !1];
        record[0] = record.len() as u8;
        record[2..6].copy_from_slice(&(sector as u32).to_le_bytes());
        record[10..14].copy_from_slice(&(size as u32).to_le_bytes());
        record[25] = flags;
        record[32] = name.len() as u8;
        record[33..33 + name.len()].copy_from_slice(name);
        record
    }
    let mut image = vec![0u8; (19 + files.len()) * SECTOR];
    image[16 * SECTOR + 1..16 * SECTOR + 6].copy_from_slice(b"CD001");
    let top = record(&[0], 18, SECTOR, 2);
    image[16 * SECTOR + 156..16 * SECTOR + 156 + top.len()].copy_from_slice(&top);
    let mut at = 18 * SECTOR;
    for (number, (file, contents)) in files.iter().enumerate() {
        let entry = record(format!("{file};1").as_bytes(), 19 + number, contents.len(), 0);
        image[at..at + entry.len()].copy_from_slice(&entry);
        at += entry.len();
        let data = (19 + number) * SECTOR;
        image[data..data + contents.len()].copy_from_slice(contents.as_bytes());
    }
    image
}

struct Player {
    game: Game,
    root: PathBuf,
    beside: PathBuf,
    /// Saving and loading settings reads and sets the hotkeys, which other tests change.
    _hotkeys: std::sync::MutexGuard<'static, ()>,
}

impl Player {
    fn new(test: &str) -> Player {
        let _hotkeys = hotkeys::list_lock();
        let root = std::env::temp_dir().join(format!("launcher-test-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let beside = root.join("program");
        std::fs::create_dir_all(&beside).unwrap();
        recomp_host::settings::set_program_folder_for_tests(Some(beside.clone()));
        let module = |file: &'static str, contents: &str, name: &'static str| {
            let sha256: String = Sha256::digest(contents.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect();
            loader::Module { file, base: 0, sha256: Box::leak(sha256.into_boxed_str()), code: "", pointers: "", program: true, name }
        };
        let modules = vec![
            module("XA_3DFX.EXE@1.1", ENGLISH[0].1, "English CD 1.1.0"),
            module("XA.EXE@1.1", ENGLISH[1].1, "English CD 1.1.0"),
            module("XA.EXE@de", GERMAN[0].1, "German CD 1.0.1"),
            module("XA_3DFX.EXE@de", GERMAN_GLIDE, "German 3dfx patch 1.1.0"),
            module("XA_3DFX.EXE", PATCHED[0].1, "version 1.23 (patched)"),
            module("XA.EXE", PATCHED[1].1, "version 1.22 (patched)"),
        ];
        let game = Game {
            title: "Test",
            version: "0",
            needs: "a test disc",
            command: "XA_3DFX.EXE",
            switches: &[],
            renderers: &[("XA_3DFX.EXE", "Glide"), ("XA.EXE", "Software")],
            languages: &[],
            mods: &[],
            modules: Box::leak(modules.into_boxed_slice()),
            tables: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            install: &[],
            cd_tracks: &[],
            normal_exits: &[],
        };
        Player { game, root, beside, _hotkeys }
    }

    /// A folder with a `.cue` and the ISO 9660 `.bin` it names; returns the `.cue`.
    fn disc(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let folder = self.root.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(format!("{name}.bin")), iso(files)).unwrap();
        let cue = folder.join(format!("{name}.cue"));
        std::fs::write(&cue, format!("FILE \"{name}.bin\" BINARY\n  TRACK 01 MODE1/2048\n    INDEX 01 00:00:00\n")).unwrap();
        cue
    }

    /// The folder beside the program that this port unpacks into, with `ending`.
    fn own_folder(&self, ending: &str) -> PathBuf {
        self.beside.join(format!("{}{ending}", loader::own_folder_name()))
    }

    fn folder(&self, path: &Path, files: &[(&str, &str)]) {
        std::fs::create_dir_all(path).unwrap();
        for (file, contents) in files {
            std::fs::write(path.join(file), contents).unwrap();
        }
    }

    fn settings(&self, folder: &Path) -> Settings {
        Settings {
            folder: folder.display().to_string(),
            height: crate::host::aspect::DISPLAY_HEIGHT,
            aspect: crate::host::aspect::DEFAULT,
            fullscreen: false,
            one_to_one: false,
            vsync: true,
            processor: false,
            anisotropy: crate::loader::DEFAULT_ANISOTROPY,
            frame_rate: crate::host::frame_rate::DEFAULT,
            midi_music: Default::default(),
            crouch_toggles: false,
            modern_controls: false,
            mouse_tilts: true,
            msaa: 1,
            xdg: false,
            skip_launcher: false,
            switches: Vec::new(),
            renderer: GLIDE,
            language: 0,
            mods: Vec::new(),
        }
    }

    fn pick(&self, settings: &mut Settings, path: &Path) -> (String, bool) {
        choose_game(&self.game, settings, &path.display().to_string())
    }

    /// Start, as the launcher does it and then the loader; returns the folder that runs.
    fn start(&self, settings: &Settings) -> PathBuf {
        prepare_start(&self.game, settings, &mut |_, _| {}).unwrap();
        save(&self.game, settings);
        PathBuf::from(loader::playable_folder(&self.game, &settings.folder, &mut |_, _| {}).unwrap())
    }

    fn next_launch(&self) -> Settings {
        let mut settings = self.settings(Path::new(""));
        load(&self.game, &mut settings, false);
        settings.renderer = loader::usable_renderer(&self.game, &settings.folder, settings.renderer);
        settings
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn contents(folder: &Path, file: &str) -> String {
    std::fs::read_to_string(folder.join(file)).unwrap()
}

#[test]
fn german_image_over_an_english_game_runs_german_software() {
    let player = Player::new("reported");
    let english = player.beside.join("game");
    player.folder(&english, ENGLISH);
    let german = player.disc("german", GERMAN);
    let mut settings = player.settings(&english);

    let status = player.pick(&mut settings, &german);
    assert_eq!(status, ("Found: German CD 1.0.1, disc image".to_string(), true));
    assert_eq!(settings.renderer, SOFTWARE);
    let runs = player.start(&settings);
    assert_eq!(runs, player.own_folder(""));
    assert_eq!(contents(&runs, "XA.EXE"), GERMAN[0].1);
    assert_eq!(contents(&english, "XA.EXE"), ENGLISH[1].1);
}

#[test]
fn an_image_offers_only_the_renderers_on_it() {
    let player = Player::new("renderers");
    let german = player.disc("german", GERMAN).display().to_string();
    let english = player.disc("english", ENGLISH).display().to_string();
    assert!(!loader::renderer_available(&player.game, &german, GLIDE));
    assert!(loader::renderer_available(&player.game, &german, SOFTWARE));
    assert!(loader::renderer_available(&player.game, &english, GLIDE));
    assert!(loader::renderer_available(&player.game, &english, SOFTWARE));
}

#[test]
fn the_image_path_is_saved_and_used_next_launch() {
    let player = Player::new("saved");
    let german = player.disc("german", GERMAN);
    let mut settings = player.settings(Path::new(""));
    player.pick(&mut settings, &german);
    let runs = player.start(&settings);

    let again = player.next_launch();
    assert_eq!(Path::new(&again.folder), std::fs::canonicalize(&german).unwrap());
    assert_eq!(again.renderer, SOFTWARE);
    assert_eq!(player.start(&again), runs);
}

#[test]
fn switching_images_keeps_each_copy_and_its_saves() {
    let player = Player::new("switching");
    let (english, german) = (player.disc("english", ENGLISH), player.disc("german", GERMAN));
    let mut settings = player.settings(Path::new(""));
    player.pick(&mut settings, &german);
    let german_copy = player.start(&settings);
    std::fs::write(german_copy.join("SAVE"), "progress").unwrap();

    player.pick(&mut settings, &english);
    let english_copy = player.start(&settings);
    assert_ne!(english_copy, german_copy);
    assert_eq!(contents(&english_copy, "XA.EXE"), ENGLISH[1].1);

    player.pick(&mut settings, &german);
    assert_eq!(player.start(&settings), german_copy);
    assert_eq!(contents(&german_copy, "SAVE"), "progress");
}

#[test]
fn a_patched_copy_gives_its_image_glide() {
    let player = Player::new("patched");
    let german = player.disc("german", GERMAN);
    let mut settings = player.settings(Path::new(""));
    player.pick(&mut settings, &german);
    let copy = player.start(&settings);
    std::fs::write(copy.join("XA_3DFX.EXE"), GERMAN_GLIDE).unwrap();

    assert!(loader::renderer_available(&player.game, &settings.folder, GLIDE));
    assert_eq!(player.start(&settings), copy);
}

#[test]
fn every_way_of_picking_replaces_the_saved_folder() {
    let player = Player::new("picking");
    let old = player.beside.join("game");
    player.folder(&old, ENGLISH);
    let cue = player.disc("german", GERMAN);
    let installed = player.root.join("installed");
    player.folder(&installed, GERMAN);
    let cases = [
        (cue.clone(), cue.clone()),                                    // the sheet
        (cue.with_extension("bin"), cue.with_extension("bin")),        // the image
        (cue.parent().unwrap().to_path_buf(), cue.clone()),            // a folder holding only an image
        (installed.join("XA.EXE"), installed.clone()),                 // a file of the game
        (installed.clone(), installed.clone()),                        // the game's folder
    ];
    for (picked, chosen) in cases {
        let mut settings = player.settings(&old);
        assert!(player.pick(&mut settings, &picked).1, "{}", picked.display());
        assert_eq!(Path::new(&settings.folder), chosen);
        assert_eq!(contents(&player.start(&settings), "XA.EXE"), GERMAN[0].1, "{}", picked.display());
        assert_eq!(Path::new(&player.next_launch().folder), std::fs::canonicalize(&chosen).unwrap());
    }
}

#[test]
fn a_folder_in_the_way_is_left_alone() {
    let player = Player::new("in-the-way");
    player.folder(&player.own_folder(""), ENGLISH);
    let blocked = player.own_folder("-german-cd-1-0-1");
    player.folder(&blocked, &[("NOTES.TXT", "the player's")]);
    let mut settings = player.settings(Path::new(""));
    player.pick(&mut settings, &player.disc("german", GERMAN));

    assert!(prepare_start(&player.game, &settings, &mut |_, _| {}).unwrap_err().contains("in the way"));
    assert_eq!(contents(&blocked, "NOTES.TXT"), "the player's");
}

#[test]
fn an_image_of_something_else_is_refused() {
    let player = Player::new("other-disc");
    let mut settings = player.settings(Path::new(""));
    assert!(!player.pick(&mut settings, &player.disc("other", &[("OTHER.EXE", "other")])).1);
    assert!(prepare_start(&player.game, &settings, &mut |_, _| {}).is_err());
    assert!(!player.own_folder("").exists());
}

#[test]
fn another_ports_game_folder_is_left_alone() {
    let player = Player::new("other-port");
    let theirs = player.beside.join("game");
    player.folder(&theirs, &[("OTHER.EXE", "other")]);
    let mut settings = player.settings(Path::new(""));
    player.pick(&mut settings, &player.disc("english", ENGLISH));

    assert_eq!(player.start(&settings), player.own_folder(""));
    assert_eq!(contents(&theirs, "OTHER.EXE"), "other");
}

/// A collection with the game in one folder, a CD image in another and videos in a third
/// (user, 2026-12-23: picking the videos chose the folder above as a "repacked" game, and
/// Start unpacked the image and mixed the two). What the player picks stays picked, and is
/// told not to be the game.
#[test]
fn a_folder_beside_the_game_is_not_the_game() {
    let player = Player::new("collection");
    let collection = player.root.join("collection");
    let installed = collection.join("GOG/Lands Of Lore 2");
    player.folder(&installed, PATCHED);
    player.folder(&installed.join("DAT"), &[("L1.MIX", "level")]);
    player.folder(&collection.join("Images"), &[]);
    std::fs::write(collection.join("Images/CD1.iso"), iso(ENGLISH)).unwrap();
    let videos = collection.join("Gameplay-Video");
    player.folder(&videos, &[("video.mkv", "video")]);

    let mut settings = player.settings(&installed);
    for picked in [&videos, &collection] {
        let status = player.pick(&mut settings, picked);
        assert!(!status.1, "{}: {status:?}", picked.display());
        assert_eq!(Path::new(&settings.folder), picked.as_path());
        assert!(problem_text(&player.game, &settings.folder).unwrap().contains(&picked.display().to_string()));
        let _ = prepare_start(&player.game, &settings, &mut |_, _| {});
        assert_eq!(std::fs::read_dir(&player.beside).unwrap().count(), 0, "nothing is unpacked");
    }
    // A folder inside the game still stands for the game.
    assert!(player.pick(&mut settings, &installed.join("DAT")).1);
    assert_eq!(Path::new(&settings.folder), installed);
}

/// The images of the game's four CDs: they ask for the patch, are unpacked together, and
/// their copy runs once it has a program the port knows.
#[test]
fn the_four_cds_start_once_patched() {
    let player = Player::new("four-cds");
    let folder = player.root.join("discs");
    let discs = crate::host::cds::tests::write_set(&folder, "old program", "GER", &|n| format!("LOLG_CD{n}.ISO"));
    let mut settings = player.settings(Path::new(""));
    // The folder with the images, or any one of them.
    assert_eq!(player.pick(&mut settings, &folder), (PATCH_NEEDED.to_string(), false));
    assert_eq!(Path::new(&settings.folder), discs[0]);
    assert_eq!(player.pick(&mut settings, &discs[3]), (PATCH_NEEDED.to_string(), false));
    assert!(rows(&player.game, Tab::Main, &settings.folder).contains(&Row::Patch));
    assert!(problem_text(&player.game, &settings.folder).unwrap().contains("unpacked"));

    let copy = PathBuf::from(loader::unpack_image(&player.game, &discs[3], &mut |_, _| {}).unwrap());
    assert_eq!(copy, player.own_folder(""));
    assert_eq!(contents(&copy, "LOLG.DAT"), "old program");
    assert!(loader::check_image(&player.game, &discs[3]).unwrap_err().contains("1.30"), "not without the patch");
    std::fs::write(copy.join("XA_3DFX.EXE"), PATCHED[0].1).unwrap();
    std::fs::write(copy.join("SAVEGAME/SAVE"), "progress").unwrap();

    assert_eq!(player.pick(&mut settings, &discs[1]), ("Found: version 1.23 (patched), disc image".to_string(), true));
    assert!(!rows(&player.game, Tab::Main, &settings.folder).contains(&Row::Patch));
    assert_eq!(player.start(&settings), copy);
    assert_eq!(contents(&copy, "SAVEGAME/SAVE"), "progress");
}

/// The four CDs unpacked by hand, each into a folder (user, 2027-01-01): picked by the folder
/// above them, by one of them or by a file in one, they're taken like their images.
#[test]
fn the_four_unpacked_cds_start_once_patched() {
    let player = Player::new("four-folders");
    let discs = crate::host::cds::tests::write_set(&player.root.join("images"), "old program", "GER", &|n| format!("cd{n}.iso"));
    let copies = player.root.join("unpacked");
    std::fs::create_dir_all(&copies).unwrap();
    let unpacked: Vec<PathBuf> = (1..=4).map(|n| copies.join(format!("CD{n}"))).collect();
    for (image, folder) in discs.iter().zip(&unpacked) {
        disc::unpack(image, folder, &mut |_, _| {}).unwrap();
    }
    let mut settings = player.settings(Path::new(""));
    for picked in [copies.clone(), unpacked[0].clone(), unpacked[0].join("SETUP.EXE"), unpacked[0].join("INSTALL")] {
        assert_eq!(player.pick(&mut settings, &picked), (PATCH_NEEDED.to_string(), false), "{}", picked.display());
        assert_eq!(Path::new(&settings.folder), unpacked[0], "{}", picked.display());
    }
    assert!(rows(&player.game, Tab::Main, &settings.folder).contains(&Row::Patch));
    assert!(problem_text(&player.game, &settings.folder).unwrap().contains("unpacked"));

    let copy = PathBuf::from(loader::unpack_image(&player.game, &unpacked[0], &mut |_, _| {}).unwrap());
    assert_eq!(copy, player.own_folder(""));
    assert_eq!(contents(&copy, "LOLG.DAT"), "old program");
    std::fs::write(copy.join("XA_3DFX.EXE"), PATCHED[0].1).unwrap();
    // Another CD first: the launcher keeps its answer for the last choice, and the patch came
    // in behind its back here.
    for picked in [&unpacked[3], &copies] {
        assert_eq!(player.pick(&mut settings, picked), ("Found: version 1.23 (patched), disc copy".to_string(), true));
    }
    assert_eq!(player.start(&settings), copy);
    assert!(!unpacked[0].join("XA_3DFX.EXE").exists(), "the chosen folder stays as it is");
}

#[test]
fn a_set_without_one_cd_says_which() {
    let player = Player::new("three-cds");
    let discs = crate::host::cds::tests::write_set(&player.root.join("discs"), "old program", "GER", &|n| format!("LOLG_CD{n}.ISO"));
    std::fs::remove_file(&discs[2]).unwrap();
    let mut settings = player.settings(Path::new(""));
    assert_eq!(player.pick(&mut settings, &discs[0]), (message::IMAGE_PROBLEM.to_string(), false));
    assert!(problem_text(&player.game, &settings.folder).unwrap().contains("CD 3"));
    assert!(!rows(&player.game, Tab::Main, &settings.folder).contains(&Row::Patch));
}

#[test]
fn an_old_settings_file_counts_only_for_this_games_folder() {
    let player = Player::new("old-settings");
    let ours = player.root.join("installed");
    player.folder(&ours, GERMAN);
    let theirs = player.root.join("other-port");
    player.folder(&theirs, &[("OTHER.EXE", "other")]);
    // `settings.ini`, which every port's launcher wrote before each had its own name.
    let write_old = |folder: &Path| {
        let text = format!("{SETTINGS_HEADER}folder={}\nscale=5\n", folder.display());
        std::fs::write(player.beside.join(OLD_SETTINGS_FILE), text).unwrap();
    };

    write_old(&theirs);
    let ignored = player.next_launch();
    assert_eq!((ignored.folder.as_str(), ignored.height), ("", crate::host::aspect::DISPLAY_HEIGHT));
    write_old(&ours);
    let taken = player.next_launch();
    // An old file's `scale=5` is 2400 high; with no `aspect=` it is Auto, which draws at
    // the display's own size (user, 2026-12-14), 1440 high with no display known.
    assert_eq!((Path::new(&taken.folder), taken.height), (ours.as_path(), 2400));
    assert_eq!(crate::host::aspect::fit_height(taken.aspect, None, taken.height), 1440);
    assert_eq!(crate::host::aspect::size_for(taken.aspect, Some((1920, 1080)), taken.height), (1920, 1080));
}

#[test]
fn a_saved_cpu_drawing_no_longer_counts() {
    let player = Player::new("drawing");
    let installed = player.root.join("installed");
    player.folder(&installed, ENGLISH);
    // As 0.61-beta and earlier saved the launcher's row "3D drawn by".
    let text = format!("{SETTINGS_HEADER}folder={}\nscale=5\ndrawing=processor\n", installed.display());
    std::fs::write(player.beside.join(settings_file()), text).unwrap();
    let settings = player.next_launch();
    assert_eq!((settings.height, settings.processor), (2400, false));
    save(&player.game, &settings);
    let saved = std::fs::read_to_string(player.beside.join(settings_file())).unwrap();
    assert!(!saved.contains("drawing="), "{saved}");
}

#[test]
fn the_aspect_ratio_is_kept_for_next_launch() {
    let player = Player::new("aspect");
    let installed = player.root.join("installed");
    player.folder(&installed, ENGLISH);
    // A settings file from before shapes: the default, Auto (the display's own size).
    let text = format!("{SETTINGS_HEADER}folder={}\nscale=3\n", installed.display());
    std::fs::write(player.beside.join(settings_file()), text).unwrap();
    let mut settings = player.next_launch();
    assert_eq!((settings.aspect, settings.height), (crate::host::aspect::DEFAULT, 1440));
    assert_eq!(crate::host::aspect::NAMES[settings.aspect], "Auto");
    settings.aspect = crate::host::aspect::index_of("21:9").unwrap();
    settings.height = 1080;
    save(&player.game, &settings);
    let saved = std::fs::read_to_string(player.beside.join(settings_file())).unwrap();
    assert!(saved.contains("aspect=21:9\n") && saved.contains("height=1080\n") && !saved.contains("scale="), "{saved}");
    let again = player.next_launch();
    assert_eq!((again.aspect, again.height), (settings.aspect, 1080));
}

/// A first start has no height of its own: it takes the display's (user,
/// 2026-12-13: the Steam Deck got 1440p), and keeps doing so until the
/// player picks one, also after the launcher saved.
#[test]
fn a_fresh_start_keeps_the_displays_height() {
    let player = Player::new("fresh-height");
    let installed = player.root.join("installed");
    player.folder(&installed, ENGLISH);
    let text = format!("{SETTINGS_HEADER}folder={}\n", installed.display());
    std::fs::write(player.beside.join(settings_file()), text).unwrap();
    let settings = player.next_launch();
    assert_eq!(settings.height, crate::host::aspect::DISPLAY_HEIGHT);
    save(&player.game, &settings);
    let saved = std::fs::read_to_string(player.beside.join(settings_file())).unwrap();
    assert!(saved.contains("height=0\n"), "{saved}");
    let again = player.next_launch();
    assert_eq!(again.height, crate::host::aspect::DISPLAY_HEIGHT);
    assert_eq!(crate::host::aspect::size_for(again.aspect, Some((1280, 800)), again.height), (1280, 800));
}

/// A row changed and then left with Quit stays changed next time (user, 2026-12-12).
#[test]
fn quitting_the_launcher_keeps_the_settings() {
    let player = Player::new("quit");
    let installed = player.root.join("installed");
    player.folder(&installed, ENGLISH);
    let text = format!("{SETTINGS_HEADER}folder={}\nheight=1080\nfullscreen=0\n", installed.display());
    std::fs::write(player.beside.join(settings_file()), text).unwrap();
    let mut settings = player.next_launch();
    assert_eq!((settings.height, settings.fullscreen), (1080, false));
    settings.height = 1440;
    settings.fullscreen = true;
    settings.one_to_one = true;
    assert!(matches!(close(&player.game, settings, false), Outcome::Quit));
    let again = player.next_launch();
    assert_eq!((again.height, again.fullscreen, again.one_to_one), (1440, true, true));
    // Start keeps them as before.
    let mut settings = again;
    settings.height = 720;
    assert!(matches!(close(&player.game, settings, true), Outcome::Start(_)));
    assert_eq!(player.next_launch().height, 720);
}

/// FM music, once chosen, is chosen at the next start too; a settings file from before the
/// row, or with a name nobody knows, means the soundfont.
#[test]
fn the_midi_music_choice_is_kept_for_next_launch() {
    use crate::host::fm_music::Player as Music;
    let player = Player::new("midi-music");
    let installed = player.root.join("installed");
    player.folder(&installed, ENGLISH);
    let text = format!("{SETTINGS_HEADER}folder={}\n", installed.display());
    std::fs::write(player.beside.join(settings_file()), &text).unwrap();
    let mut settings = player.next_launch();
    assert_eq!(settings.midi_music, Music::Soundfont);
    settings.midi_music = Music::Fm;
    save(&player.game, &settings);
    assert_eq!(player.next_launch().midi_music, Music::Fm);
    std::fs::write(player.beside.join(settings_file()), format!("{text}midi_music=organ\n")).unwrap();
    assert_eq!(player.next_launch().midi_music, Music::Soundfont);
}

/// Settings are saved and loaded with the hotkeys, one list for all tests: a player here waits
/// for a test that has changed it, and doesn't save that test's keys and load them later.
#[test]
fn a_player_waits_for_the_list_of_hotkeys() {
    let changed = hotkeys::list_lock();
    let (done, finished) = std::sync::mpsc::channel();
    let other = std::thread::spawn(move || {
        let player = Player::new("hotkeys");
        let settings = player.settings(Path::new(""));
        save(&player.game, &settings);
        player.next_launch();
        done.send(()).unwrap();
    });
    assert!(finished.recv_timeout(std::time::Duration::from_millis(300)).is_err(), "it didn't wait");
    drop(changed);
    other.join().unwrap();
    assert!(finished.recv().is_ok());
}
