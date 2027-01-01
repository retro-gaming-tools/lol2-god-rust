//! The game's four CDs as image files (version 1.06, 1997), unpacked into one folder that the
//! game runs from like GOG's, once patch 1.30 is in it (`rtpatch`).
//!
//! CD 1 has the game as its installer copies it, in `INSTALL`, and each CD has its levels at
//! the top. The game looks for a level in `CD1` to `CD4` in turn, as in GOG's one folder `DAT`,
//! so all levels go into `CD1` and the three archives several CDs have are there once.
//! The player picks any one of the images; the others are looked for beside it. Folders the
//! CDs were unpacked into count as images do, and so does one folder with all four in it
//! (user, 2027-01-01).
//! Nothing of the game is in this file.

use super::disc::{self, Disc, Entry};
use std::path::{Path, PathBuf};

const COUNT: usize = 4;
/// A file only that CD has, which tells which one an image is.
const KEY_FILES: [&str; COUNT] = ["INSTALL/LOLG.DAT", "L4_HJ.MIX", "L8_SJ.MIX", "L20_BB.MIX"];
/// The folder the levels go to, and the last CD's level, which shows that all are there.
const LEVELS: &str = "CD1";
const LAST_LEVEL: &str = KEY_FILES[COUNT - 1];
/// Files in `INSTALL` only for the Windows 95 program, which the port doesn't run.
const WINDOWS_ONLY: [&str; 4] = ["LOLG95.EXE", "LOLSETUP.EXE", "MSS32.DLL", "NOTES.ICO"];
/// The installer's settings, which the game wants with a sound card it knows: the Sound Blaster
/// the port plays (`soundcard`), and the music from the game's folder.
const SETTINGS_FILE: &str = "LOLSETUP.INI";
const SETTINGS: &str = "[Setup]\r\nComplete=1\r\n\r\n\
    [DIGITAL]\r\nDeviceName=Sound Blaster 16\r\nDeviceDriver=56\r\nDeviceID=0xe018\r\nDevicePort=0x220\r\nDeviceIRQ=5\r\nDeviceDMA=5\r\n\r\n\
    [MIDI]\r\nDeviceName=Sound Blaster 16\r\nDeviceDriver=56\r\nDeviceID=0xa009\r\nDevicePort=0x388\r\n\r\n\
    [Processor]\r\nRAM=26\r\nCPU=486\r\n\r\n\
    [Swap]\r\nSwap_Size=90000000\r\n\r\n\
    [CDROM]\r\nRate=8228\r\nX=10\r\n\r\n\
    [Destination]\r\nDir=.\r\nType=SCORES_FROM_HARDDRIVE_OPTION\r\nAmount=81208196\r\n";

/// The images of all four CDs, the first CD first.
#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    discs: Vec<PathBuf>,
    /// The ending of the game's `LANGUAGE` file, such as `ENG`.
    language: String,
}

/// The ending of the `LANGUAGE.*` file among these names, which says the game's language.
fn language_among<'a>(mut names: impl Iterator<Item = &'a str>) -> Option<String> {
    names.find_map(|name| {
        let (stem, ending) = name.rsplit('/').next()?.split_once('.')?;
        stem.eq_ignore_ascii_case("LANGUAGE").then(|| ending.to_ascii_uppercase())
    })
}

/// The language of a game folder, as the ending of its `LANGUAGE` file.
pub fn language_in(folder: &Path) -> Option<String> {
    let names: Vec<String> = std::fs::read_dir(folder).ok()?.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    language_among(names.iter().map(String::as_str))
}

/// The four `LANGUAGE` files the game's program looks for, with the version's name for the
/// launcher and the language's in a folder's name (no Japanese CDs seen yet). A copy with any
/// other is taken too: its folder has the ending, and the version's name no language.
const LANGUAGES: [(&str, &str, &str); 4] = [
    ("ENG", "CD 1.30 (English)", "english"),
    ("FRE", "CD 1.30 (French)", "french"),
    ("GER", "CD 1.30 (German)", "german"),
    ("JAP", "CD 1.30 (Japanese)", "japanese"),
];

/// What players know the CD version by, for the launcher.
pub fn version_name(folder: &Path) -> &'static str {
    let language = language_in(folder).unwrap_or_default();
    LANGUAGES.iter().find(|(ending, ..)| *ending == language).map_or("CD version 1.30", |(_, name, _)| *name)
}

/// A file or folder in `folder`, each part of `name` matched without regard to case.
fn find(folder: &Path, name: &str) -> Option<PathBuf> {
    name.split('/').try_fold(folder.to_path_buf(), |path, part| std::fs::read_dir(path).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part)).map(|entry| entry.path()))
}

/// Whether a folder has the files of all four CDs.
fn holds_all(folder: &Path) -> bool {
    KEY_FILES.iter().all(|key| find(folder, key).is_some())
}

/// A folder one of the CDs was unpacked into, or all four: it has the file only that CD has, or
/// all of them, and no program at the top, as the game made of them does. A GOG install's `DAT`
/// folder has three of them, and is none.
pub fn is_disc_folder(folder: &Path) -> bool {
    folder.is_dir() && find(folder, "LOLG.DAT").is_none() && (KEY_FILES.iter().filter(|key| find(folder, key).is_some()).count() == 1 || holds_all(folder))
}

/// A disc image, a drive, or a folder a CD was unpacked into, which is read like one.
pub fn is_disc(path: &Path) -> bool {
    disc::is_image(path) || is_disc_folder(path)
}

fn files_on(image: &Path) -> Vec<Entry> {
    // Of folders, only a CD's is listed: that lists every file below it.
    if image.is_dir() && !is_disc_folder(image) {
        return Vec::new();
    }
    Disc::of(image).map(|mut disc| disc.files()).unwrap_or_default()
}

/// Which of the game's CDs has these files, counted from 0.
fn number_of(files: &[Entry]) -> Option<usize> {
    KEY_FILES.iter().position(|key| files.iter().any(|entry| entry.path.eq_ignore_ascii_case(key)))
}

fn number(image: &Path) -> Option<usize> {
    number_of(&files_on(image))
}

/// The image files in a folder, in name order, and then the folders CDs were unpacked into.
fn images_in(folder: &Path) -> Vec<PathBuf> {
    let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let entries: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    // Only files: `is_image` also takes a drive, and `/dev` is one's folder.
    let mut images: Vec<PathBuf> = entries.iter().filter(|path| path.is_file() && disc::is_image(path)).cloned().collect();
    images.sort();
    let mut folders: Vec<PathBuf> = entries.into_iter().filter(|path| is_disc_folder(path)).collect();
    folders.sort();
    images.extend(folders);
    images
}

/// One of the game's CDs among the images in a folder, the first CD if it's there, and that of
/// a set with all four when there are several. A CD's own folder is itself.
pub fn image_in(folder: &Path) -> Option<PathBuf> {
    if is_disc_folder(folder) {
        return Some(folder.to_path_buf());
    }
    let numbered: Vec<(usize, PathBuf)> = images_in(folder).into_iter().filter_map(|image| Some((number(&image)?, image))).collect();
    let lowest = numbered.iter().map(|(number, _)| *number).min()?;
    let mut first = numbered.into_iter().filter(|(number, _)| *number == lowest).map(|(_, image)| image).peekable();
    let any = first.peek().cloned();
    first.find(|image| matches!(set_of(image), Some(Ok(_)))).or(any)
}

/// An image of one of the game's CDs, with the files the game takes from it and their sizes:
/// two copies of one release have the same, another language's differ on every CD (the user's
/// English, French and German sets, 2026-12-25).
struct Numbered {
    image: PathBuf,
    number: usize,
    files: Vec<(String, u64)>,
}

fn numbered(image: PathBuf) -> Option<Numbered> {
    let entries = files_on(&image);
    let number = number_of(&entries)?;
    let mut files: Vec<(String, u64)> = entries.iter().filter_map(|entry| Some((place_of(&entry.path)?, entry.size))).collect();
    files.sort();
    Some(Numbered { image, number, files })
}

/// Whether an image belongs to another set than the CDs chosen so far: its name is more like
/// that of a different release's copy of one of them.
fn of_another_set(image: &Numbered, chosen: &[Option<&Numbered>], all: &[Numbered]) -> bool {
    chosen.iter().flatten().any(|disc| {
        all.iter().any(|rival| rival.number == disc.number && rival.files != disc.files && unlikeness(&rival.image, &image.image) < unlikeness(&disc.image, &image.image))
    })
}

/// How unlike two images' names are: another ending counts most, then the characters between
/// the start and the end they share. A folder may hold several sets, such as `LOLG_CD1.ISO` to
/// `LOLG_CD4.ISO`, `LOLG_CD1of4.iso` to `LOLG_CD4of4.iso` and `LLGD1.BIN` to `LLGD4.BIN`.
fn unlikeness(one: &Path, other: &Path) -> (bool, usize) {
    let name = |path: &Path| path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let ending = |path: &Path| path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let (a, b) = (name(one), name(other));
    let start = a.chars().zip(b.chars()).take_while(|(a, b)| a == b).count();
    let end = a.chars().rev().zip(b.chars().rev()).take_while(|(a, b)| a == b).count();
    (ending(one) != ending(other), a.chars().count().max(b.chars().count()).saturating_sub(start + end))
}

/// The set an image belongs to, or which CDs of it aren't beside it. None for an image of
/// something else.
pub fn set_of(image: &Path) -> Option<Result<Set, String>> {
    let picked = numbered(image.to_path_buf())?;
    let language = |first: &Path| language_among(files_on(first).iter().map(|entry| entry.path.as_str())).unwrap_or_default();
    // All four unpacked into one folder are the set by themselves.
    if image.is_dir() && holds_all(image) {
        return Some(Ok(Set { discs: vec![image.to_path_buf(); COUNT], language: language(image) }));
    }
    let beside = if disc::is_drive(image) { Vec::new() } else { images_in(image.parent().unwrap_or(Path::new("."))) };
    let mut others: Vec<Numbered> = beside.into_iter().filter_map(numbered).collect();
    others.sort_by_key(|other| unlikeness(image, &other.image));
    let mut discs: Vec<Option<&Numbered>> = vec![None; COUNT];
    discs[picked.number] = Some(&picked);
    let mut foreign = false;
    for other in &others {
        if discs[other.number].is_some() {
            continue;
        }
        // Filled from another language's set, the game would speak both (until 2026-12-25).
        if of_another_set(other, &discs, &others) {
            foreign = true;
        } else {
            discs[other.number] = Some(other);
        }
    }
    let missing: Vec<String> = (0..COUNT).filter(|&number| discs[number].is_none()).map(|number| format!("CD {}", number + 1)).collect();
    if !missing.is_empty() {
        let why = if foreign { " What's there belongs to another set of the CDs, such as another language's." } else { "" };
        return Some(Err(format!("This is CD {} of the game's four. Not found beside it: {}.{why}\n\nPut the images of all four CDs in one folder and choose any of them.", picked.number + 1, missing.join(", "))));
    }
    let discs: Vec<PathBuf> = discs.into_iter().flatten().map(|disc| disc.image.clone()).collect();
    let language = language(&discs[0]);
    Some(Ok(Set { discs, language }))
}

/// Whether a folder is this set's copy: the game in its language, with the last CD's level.
fn is_copy(folder: &Path, set: &Set) -> bool {
    folder.join(LEVELS).join(LAST_LEVEL).is_file() && language_in(folder).unwrap_or_default() == set.language
}

/// Where a set is unpacked under `base`, and whether it is there already: the port's own folder,
/// or one named after the language when that one holds something else.
pub fn place(base: &Path, own: &str, set: &Set) -> (PathBuf, bool) {
    let known = LANGUAGES.iter().find(|(ending, ..)| *ending == set.language).map(|(.., language)| language.to_string());
    let language = known.unwrap_or_else(|| set.language.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase());
    let named = if language.is_empty() { format!("{own}-cd") } else { format!("{own}-{language}-cd") };
    let (plain, named) = (base.join(own), base.join(named));
    if let Some(copy) = [&plain, &named].into_iter().find(|folder| is_copy(folder, set)) {
        return (copy.clone(), true);
    }
    (if plain.exists() { named } else { plain }, false)
}

/// Where a file of a CD goes in the game folder, if the game needs it.
fn place_of(path: &str) -> Option<String> {
    let path = path.to_ascii_uppercase();
    match path.split_once('/') {
        None => path.ends_with(".MIX").then(|| format!("{LEVELS}/{path}")),
        Some(("INSTALL", name)) => (!name.contains('/') && !WINDOWS_ONLY.contains(&name)).then(|| name.to_string()),
        Some(("SETUP", name)) => name.starts_with("LANGUAGE.").then(|| name.to_string()),
        _ => None,
    }
}

/// Unpacks a set into `target`. It's made under another name first, so that a copy that was
/// interrupted is never taken for the game. `progress` gets the bytes written and the total.
pub fn unpack(set: &Set, target: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".unpacking");
    let partial = target.with_file_name(name);
    let _ = std::fs::remove_dir_all(&partial);
    let done = unpack_into(set, &partial, progress)
        .and_then(|_| std::fs::rename(&partial, target).map_err(|error| format!("{}: {error}", target.display())));
    if done.is_err() {
        // Two gigabytes nobody could use, most likely on a full disk.
        let _ = std::fs::remove_dir_all(&partial);
    }
    done
}

fn unpack_into(set: &Set, folder: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("The CDs couldn't be unpacked into {}: {error}", folder.display());
    let mut taken: Vec<(Disc, Vec<(Entry, String)>)> = Vec::new();
    for image in &set.discs {
        let mut disc = Disc::of(image)?;
        let mut files: Vec<(Entry, String)> = Vec::new();
        for entry in disc.files() {
            let Some(place) = place_of(&entry.path) else { continue };
            let known = |files: &[(Entry, String)]| files.iter().any(|(_, other)| *other == place);
            if !known(&files) && !taken.iter().any(|(_, files)| known(files)) {
                files.push((entry, place));
            }
        }
        taken.push((disc, files));
    }
    let total: u64 = taken.iter().flat_map(|(_, files)| files).map(|(entry, _)| entry.size).sum();
    let mut written = 0;
    std::fs::create_dir_all(folder.join(LEVELS)).map_err(failed)?;
    // The installer makes it, and the game can't write its saves without.
    std::fs::create_dir_all(folder.join("SAVEGAME")).map_err(failed)?;
    std::fs::write(folder.join(SETTINGS_FILE), SETTINGS).map_err(failed)?;
    for ((mut disc, files), image) in taken.into_iter().zip(&set.discs) {
        for (entry, place) in files {
            let data = disc.read(&entry).map_err(|error| format!("{} ends early or can't be read at {}: {error}", image.display(), entry.path))?;
            std::fs::write(folder.join(place), data).map_err(failed)?;
            written += entry.size;
            progress(written, total);
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A small ISO 9660 image with these files, each in the top folder or in a folder of it.
    pub(crate) fn iso(files: &[(&str, &str)]) -> Vec<u8> {
        const SECTOR: usize = 2048;
        const ROOT: usize = 18;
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
        let mut folders: Vec<&str> = files.iter().filter_map(|(path, _)| Some(path.split_once('/')?.0)).collect();
        folders.sort();
        folders.dedup();
        // The root, a sector for each folder, then a sector for each file.
        let first_file = ROOT + 1 + folders.len();
        let mut image = vec![0u8; (first_file + files.len()) * SECTOR];
        image[16 * SECTOR + 1..16 * SECTOR + 6].copy_from_slice(b"CD001");
        let top = record(&[0], ROOT, SECTOR, 2);
        image[16 * SECTOR + 156..16 * SECTOR + 156 + top.len()].copy_from_slice(&top);
        let mut ends: Vec<usize> = (0..=folders.len()).map(|n| (ROOT + n) * SECTOR).collect();
        let mut put = |image: &mut Vec<u8>, folder: usize, entry: Vec<u8>| {
            image[ends[folder]..ends[folder] + entry.len()].copy_from_slice(&entry);
            ends[folder] += entry.len();
        };
        for (n, folder) in folders.iter().enumerate() {
            put(&mut image, 0, record(folder.as_bytes(), ROOT + 1 + n, SECTOR, 2));
        }
        for (n, (path, contents)) in files.iter().enumerate() {
            let (folder, name) = path.split_once('/').map_or((0, *path), |(folder, name)| (1 + folders.iter().position(|other| *other == folder).unwrap(), name));
            put(&mut image, folder, record(format!("{name};1").as_bytes(), first_file + n, contents.len(), 0));
            let at = (first_file + n) * SECTOR;
            image[at..at + contents.len()].copy_from_slice(contents.as_bytes());
        }
        image
    }

    /// The four CDs in small, with this program and language, as files named by `name`.
    pub(crate) fn write_set(folder: &Path, program: &str, language: &str, name: &dyn Fn(usize) -> String) -> Vec<PathBuf> {
        std::fs::create_dir_all(folder).unwrap();
        let language = format!("SETUP/LANGUAGE.{language}");
        let discs: [Vec<(&str, &str)>; COUNT] = [
            vec![("INSTALL/LOLG.DAT", program), ("INSTALL/LOLG95.EXE", "windows"), ("INSTALL/OPTIONS.INI", "options"), ("SETUP/SETUP.EXE", "setup"), (language.as_str(), "\r\n"), ("GLOBAL.MIX", "global"), ("L1_DC.MIX", "level 1"), ("SETUP.EXE", "setup")],
            vec![("GLOBAL.MIX", "global"), ("L4_HJ.MIX", "level 4")],
            vec![("GLOBAL.MIX", "global"), ("L8_SJ.MIX", "level 8")],
            vec![("GLOBAL.MIX", "global"), ("L20_BB.MIX", "level 20")],
        ];
        discs.iter().enumerate().map(|(n, files)| {
            let path = folder.join(name(n + 1));
            std::fs::write(&path, iso(files)).unwrap();
            path
        }).collect()
    }

    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("cds-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn all_files(folder: &Path) -> Vec<String> {
        let names = |folder: &Path| -> Vec<(String, bool)> { std::fs::read_dir(folder).unwrap().flatten().map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.path().is_dir())).collect() };
        let mut all = Vec::new();
        for (name, is_folder) in names(folder) {
            if is_folder {
                all.extend(names(&folder.join(&name)).into_iter().map(|(file, _)| format!("{name}/{file}")));
            } else {
                all.push(name);
            }
        }
        all.sort();
        all
    }

    #[test]
    fn four_cds_become_one_game_folder() {
        let folder = scratch("one-folder");
        let discs = write_set(&folder.join("discs"), "old program", "GER", &|n| format!("LOLG_CD{n}.ISO"));
        // Any of the four stands for the set.
        let set = set_of(&discs[2]).unwrap().unwrap();
        assert_eq!((&set.discs, set.language.as_str()), (&discs, "GER"));
        let target = folder.join("game");
        let mut last = (0, 0);
        unpack(&set, &target, &mut |written, total| last = (written, total)).unwrap();
        assert!(last.0 == last.1 && last.1 > 0);
        assert_eq!(all_files(&target), ["CD1/GLOBAL.MIX", "CD1/L1_DC.MIX", "CD1/L20_BB.MIX", "CD1/L4_HJ.MIX", "CD1/L8_SJ.MIX", "LANGUAGE.GER", "LOLG.DAT", "LOLSETUP.INI", "OPTIONS.INI"]);
        assert!(target.join("SAVEGAME").is_dir());
        assert_eq!(std::fs::read(target.join("CD1/L20_BB.MIX")).unwrap(), b"level 20");
        assert_eq!(version_name(&target), "CD 1.30 (German)");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_missing_cd_is_named() {
        let folder = scratch("missing");
        let discs = write_set(&folder, "old program", "ENG", &|n| format!("cd{n}.iso"));
        std::fs::remove_file(&discs[1]).unwrap();
        std::fs::remove_file(&discs[3]).unwrap();
        let problem = set_of(&discs[0]).unwrap().unwrap_err();
        assert!(problem.contains("CD 1 of") && problem.contains("beside it: CD 2, CD 4."), "{problem}");
        // Another game's disc is none of these.
        std::fs::write(folder.join("other.iso"), iso(&[("OTHER.EXE", "other")])).unwrap();
        assert!(set_of(&folder.join("other.iso")).is_none());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn two_sets_in_a_folder_stay_apart() {
        let folder = scratch("two-sets");
        let isos = write_set(&folder, "english", "ENG", &|n| format!("LOLG_CD{n}of4.iso"));
        let german = write_set(&folder, "german", "GER", &|n| format!("LOLG_CD{n}.ISO"));
        let bins = write_set(&folder, "english too", "ENG", &|n| format!("LLGD{n}.BIN"));
        for discs in [&isos, &german, &bins] {
            for disc in discs {
                assert_eq!(&set_of(disc).unwrap().unwrap().discs, discs, "from {}", disc.display());
            }
        }
        // A folder picked as a whole gives a first CD.
        assert_eq!(image_in(&folder), Some(bins[0].clone()));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Another language's set: every CD has a file of another size.
    fn write_other_language(folder: &Path, name: &dyn Fn(usize) -> String) -> Vec<PathBuf> {
        let discs: [Vec<(&str, &str)>; COUNT] = [
            vec![("INSTALL/LOLG.DAT", "old program"), ("SETUP/LANGUAGE.GER", "\r\n"), ("L1_DC.MIX", "Stufe eins")],
            vec![("L4_HJ.MIX", "Stufe vier")],
            vec![("L8_SJ.MIX", "Stufe acht")],
            vec![("L20_BB.MIX", "Stufe zwanzig")],
        ];
        discs.iter().enumerate().map(|(n, files)| {
            let path = folder.join(name(n + 1));
            std::fs::write(&path, iso(files)).unwrap();
            path
        }).collect()
    }

    #[test]
    fn a_missing_cd_isnt_taken_from_another_languages_set() {
        let folder = scratch("no-mixing");
        let english = write_set(&folder, "old program", "ENG", &|n| format!("LOLG_CD{n}of4.iso"));
        let german = write_other_language(&folder, &|n| format!("LOLG_CD{n}.ISO"));
        for gap in 0..COUNT {
            let kept = std::fs::read(&english[gap]).unwrap();
            std::fs::remove_file(&english[gap]).unwrap();
            for picked in english.iter().filter(|image| **image != english[gap]) {
                let problem = set_of(picked).unwrap().unwrap_err();
                assert!(problem.contains(&format!("beside it: CD {}.", gap + 1)) && problem.contains("another set"), "{problem}");
            }
            // The other set is whole, and stands for the folder.
            assert_eq!(set_of(&german[gap]).unwrap().unwrap().discs, german);
            assert_eq!(image_in(&folder), Some(german[0].clone()));
            std::fs::write(&english[gap], kept).unwrap();
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_whole_set_stands_for_a_folder_before_one_with_a_gap() {
        let folder = scratch("whole-first");
        let gap = write_set(&folder, "old program", "ENG", &|n| format!("A_CD{n}.iso"));
        std::fs::remove_file(&gap[2]).unwrap();
        let whole = write_other_language(&folder, &|n| format!("German disc {n}.iso"));
        assert_eq!(image_in(&folder), Some(whole[0].clone()));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn another_copy_of_the_same_release_still_fills_a_gap() {
        let folder = scratch("same-release");
        let isos = write_set(&folder, "old program", "ENG", &|n| format!("LOLG_CD{n}of4.iso"));
        let bins = write_set(&folder, "old program", "ENG", &|n| format!("LLGD{n}.BIN"));
        std::fs::remove_file(&bins[2]).unwrap();
        assert_eq!(set_of(&bins[0]).unwrap().unwrap().discs, [bins[0].clone(), bins[1].clone(), isos[2].clone(), bins[3].clone()]);
        // A sheet picked for a CD whose others have none.
        let cue = folder.join("LLGD1.cue");
        std::fs::write(&cue, "FILE \"LLGD1.BIN\" BINARY\n  TRACK 01 MODE1/2048\n    INDEX 01 00:00:00\n").unwrap();
        assert!(set_of(&cue).unwrap().is_ok());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn each_language_has_its_own_copy() {
        let base = scratch("languages");
        let set = |language: &str| Set { discs: Vec::new(), language: language.to_string() };
        let (english, german) = (set("ENG"), set("GER"));
        let copy = |folder: &Path, language: &str| {
            std::fs::create_dir_all(folder.join(LEVELS)).unwrap();
            std::fs::write(folder.join(LEVELS).join(LAST_LEVEL), "").unwrap();
            std::fs::write(folder.join(format!("LANGUAGE.{language}")), "").unwrap();
        };
        let (plain, named) = (base.join("own"), base.join("own-german-cd"));
        assert_eq!(place(&base, "own", &english), (plain.clone(), false));
        copy(&plain, "ENG");
        assert_eq!(place(&base, "own", &english), (plain, true));
        assert_eq!(place(&base, "own", &german), (named.clone(), false));
        copy(&named, "GER");
        assert_eq!(place(&base, "own", &german), (named, true));
        let (french, third) = (set("FRE"), base.join("own-french-cd"));
        assert_eq!(place(&base, "own", &french), (third.clone(), false));
        copy(&third, "FRE");
        assert_eq!(place(&base, "own", &french), (third, true));
        // A language nobody has seen is one of its own, too, and so is a game without the file.
        assert_eq!(place(&base, "own", &set("POL")), (base.join("own-pol-cd"), false));
        assert_eq!(place(&base, "own", &set("../X")), (base.join("own-x-cd"), false));
        assert_eq!(place(&base, "own", &set("")), (base.join("own-cd"), false));
        copy(&base.join("own-pol-cd"), "POL");
        assert_eq!(place(&base, "own", &set("POL")), (base.join("own-pol-cd"), true));
        assert_eq!(version_name(&base.join("own-pol-cd")), "CD version 1.30");
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// The French CDs as players have them: the fourth image is named unlike the others.
    #[test]
    fn the_french_cds_are_a_set() {
        let folder = scratch("french");
        let discs = write_set(&folder.join("discs"), "old program", "FRE", &|n| if n == 4 { "LOLG_CD4.iso".to_string() } else { format!("LOL2-{n}.iso") });
        for disc in &discs {
            let set = set_of(disc).unwrap().unwrap();
            assert_eq!((&set.discs, set.language.as_str()), (&discs, "FRE"), "from {}", disc.display());
        }
        let target = folder.join("game");
        unpack(&set_of(&discs[0]).unwrap().unwrap(), &target, &mut |_, _| {}).unwrap();
        assert!(target.join("LANGUAGE.FRE").is_file());
        assert_eq!(version_name(&target), "CD 1.30 (French)");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The four CDs unpacked by hand, each into a folder, are taken like their images
    /// (user, 2027-01-01).
    #[test]
    fn unpacked_cds_are_a_set() {
        let folder = scratch("unpacked");
        let discs = write_set(&folder.join("images"), "old program", "GER", &|n| format!("cd{n}.iso"));
        let copies = folder.join("copies");
        let unpacked: Vec<PathBuf> = (1..=COUNT).map(|n| copies.join(format!("LOL2 CD{n}"))).collect();
        for (image, copy) in discs.iter().zip(&unpacked) {
            std::fs::create_dir_all(&copies).unwrap();
            disc::unpack(image, copy, &mut |_, _| {}).unwrap();
        }
        // A folder of something else among them doesn't count.
        std::fs::create_dir_all(copies.join("other")).unwrap();

        // The folder above them, and any one of them.
        assert_eq!(image_in(&copies), Some(unpacked[0].clone()));
        assert_eq!(image_in(&unpacked[2]), Some(unpacked[2].clone()));
        for copy in &unpacked {
            let set = set_of(copy).unwrap().unwrap();
            assert_eq!((&set.discs, set.language.as_str()), (&unpacked, "GER"), "from {}", copy.display());
        }
        let target = folder.join("game");
        unpack(&set_of(&unpacked[3]).unwrap().unwrap(), &target, &mut |_, _| {}).unwrap();
        assert_eq!(all_files(&target), ["CD1/GLOBAL.MIX", "CD1/L1_DC.MIX", "CD1/L20_BB.MIX", "CD1/L4_HJ.MIX", "CD1/L8_SJ.MIX", "LANGUAGE.GER", "LOLG.DAT", "LOLSETUP.INI", "OPTIONS.INI"]);
        // The game made of them is none of them.
        assert_eq!(set_of(&target), None);

        std::fs::rename(&unpacked[1], folder.join("away")).unwrap();
        assert!(set_of(&unpacked[0]).unwrap().unwrap_err().contains("beside it: CD 2."));

        // All four copied into one folder.
        let merged = folder.join("merged");
        std::fs::create_dir_all(&merged).unwrap();
        for image in &discs {
            let mut disc = Disc::open(image).unwrap();
            for entry in disc.files() {
                let path = merged.join(&entry.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, disc.read(&entry).unwrap()).unwrap();
            }
        }
        assert_eq!(image_in(&merged), Some(merged.clone()));
        let set = set_of(&merged).unwrap().unwrap();
        assert_eq!(set.discs, vec![merged.clone(); COUNT]);
        let target = folder.join("game-of-one");
        unpack(&set, &target, &mut |_, _| {}).unwrap();
        assert!(target.join("CD1/L20_BB.MIX").is_file() && target.join("LOLG.DAT").is_file());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_cut_off_image_leaves_nothing_behind() {
        let folder = scratch("cut-off");
        let discs = write_set(&folder.join("discs"), "old program", "GER", &|n| format!("cd{n}.iso"));
        let whole = std::fs::read(&discs[3]).unwrap();
        std::fs::write(&discs[3], &whole[..whole.len() - 2048]).unwrap();
        let set = set_of(&discs[0]).unwrap().unwrap();
        assert!(unpack(&set, &folder.join("game"), &mut |_, _| {}).unwrap_err().contains("ends early"));
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "only the discs");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
