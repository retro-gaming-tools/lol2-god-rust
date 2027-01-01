//! Sets up guest memory and starts the game.
//!
//! The game's data sections are read from the player's own files at run time,
//! at the same addresses the recompiler used.

use crate::cpu::{Cpu, GuestFn, Host, IMPORT_BASE};
use crate::{host, pe};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

const STACK_TOP: u32 = 0x7000_0000;
const STACK_SIZE: u32 = 0x0040_0000;
const THREAD_BLOCK: u32 = 0x7ffd_0000;
/// Rust frames stand in for the guest's calls, so the host stack has to be deep.
const HOST_STACK: usize = 512 * 1024 * 1024;

/// DLLs Windows would start before the program, dependencies first. The others
/// wait for LoadLibrary.
const STARTED_FIRST: &[&str] = &["msvcrt.dll", "msvcirt.dll", "newtoolsr.dll"];

pub struct Module {
    pub file: &'static str,
    pub base: u32,
    pub sha256: &'static str,
    /// `pe::Image::fingerprint` of that file: its code, and the places in its
    /// data that name places in the code.
    pub code: &'static str,
    pub pointers: &'static str,
    /// A program, which starts a program of its own with the DLLs after it.
    /// A port can carry several, such as a game's DOS and Windows versions,
    /// and starts the one the game folder holds.
    pub program: bool,
    /// The version players know a program by, from `recompVersionNames`, such
    /// as `patched to 1.23`. The launcher names the version it finds with it.
    pub name: &'static str,
}

/// The name of the version in a folder or disc image, when its program is
/// one the port carries and has a name for.
pub(crate) fn version_in(game: &Game, place: &str) -> Option<&'static str> {
    let path = std::path::Path::new(place);
    // The CDs are the version of their unpacked copy.
    if let Some(copy) = cds_copy(path) {
        return version_in(game, &copy.display().to_string());
    }
    let program = if host::cds::is_disc(path) {
        programs_on_image(game, path).first().copied()?
    } else {
        let program = program_in(game, place);
        let path = find_file(place, program[0].file)?;
        fits(file_fit(&program[0], &path)).then_some(program)?
    };
    if !host::cds::is_disc(path) && host::rtpatch::is_cd_version(path) {
        return Some(host::cds::version_name(path));
    }
    Some(program[0].name).filter(|name| !name.is_empty())
}

/// The port's programs that a disc image holds, by their contents.
fn programs_on_image(game: &Game, image: &std::path::Path) -> Vec<&'static [Module]> {
    let Ok(mut disc) = host::disc::Disc::of(image) else { return Vec::new() };
    let files = disc.files();
    best_fitting(programs(game), |module| {
        let name = without_tag(module.file);
        let places: Vec<String> = std::iter::once(name.to_string()).chain(install_folders().iter().map(|folder| format!("{folder}/{name}"))).collect();
        let Some(entry) = places.iter().find_map(|place| files.iter().find(|entry| entry.path.eq_ignore_ascii_case(place))) else { return Fit::Different("not there") };
        match disc.read(entry) {
            Ok(data) => checked_file(module, &format!("{} : {}", image.display(), entry.path), &data),
            Err(_) => Fit::Different("can't be read"),
        }
    })
}

/// The programs whose first file fits, as `fit_of` finds it: those of a supported
/// release, or if there are none, those an untested release fits. Two versions
/// of one program share a name, so the exact build counts first.
fn best_fitting(all: Vec<&'static [Module]>, mut fit_of: impl FnMut(&Module) -> Fit) -> Vec<&'static [Module]> {
    let verdicts: Vec<(&'static [Module], Fit)> = all.into_iter().map(|program| (program, fit_of(&program[0]))).collect();
    let wanted = if verdicts.iter().any(|(_, fit)| *fit == Fit::Supported) { Fit::Supported } else { Fit::Untested };
    verdicts.into_iter().filter(|(_, fit)| *fit == wanted).map(|(program, _)| program).collect()
}

/// Whether the folder has each of these programs, the same builds.
fn holds(folder: &std::path::Path, wanted: &[&[Module]]) -> bool {
    let folder = folder.to_string_lossy();
    !wanted.is_empty() && wanted.iter().all(|program| program.iter().all(|module| find_file(&folder, module.file).is_some_and(|path| fits(file_fit(module, &path)))))
}

/// The programs a port carries: each program's module, then its DLLs.
fn programs(game: &Game) -> Vec<&'static [Module]> {
    let modules = game.modules;
    let starts: Vec<usize> = (0..modules.len()).filter(|&index| index == 0 || modules[index].program).collect();
    starts.iter().enumerate().map(|(n, &start)| &modules[start..starts.get(n + 1).copied().unwrap_or(modules.len())]).collect()
}

/// The program whose file is in the folder, the exact build first, since two
/// versions of one program can have the same name; or else the first. A
/// program of the chosen renderer comes before the others (see
/// `choose_renderer`).
pub(crate) fn program_in(game: &Game, folder: &str) -> &'static [Module] {
    let all = programs(game);
    let preferred = *PREFERRED_PROGRAM.lock().unwrap();
    let chosen = |program: &&[Module]| preferred.is_some_and(|file| same_program(program[0].file, file));
    let fit = |program: &&[Module]| find_file(folder, program[0].file).map(|path| file_fit(&program[0], &path));
    let matches = |program: &&[Module]| fit(program) == Some(Fit::Supported);
    // Another release with the same code, such as a translation nobody tried.
    let untested = |program: &&[Module]| fit(program) == Some(Fit::Untested);
    let present = |program: &&[Module]| find_file(folder, program[0].file).is_some();
    let first = |test: &dyn Fn(&&[Module]) -> bool| all.iter().copied().find(|program| test(program));
    first(&|p| chosen(p) && matches(p))
        .or_else(|| first(&matches))
        .or_else(|| first(&|p| chosen(p) && untested(p)))
        .or_else(|| first(&untested))
        .or_else(|| first(&|p| chosen(p) && present(p)))
        .or_else(|| first(&present))
        .unwrap_or(all[0])
}

/// The program file a renderer stands for, when the game's renderers are
/// separate programs, as Extreme Assault's `XA_3DFX.EXE` (Glide) and `XA.EXE`
/// (software) are: `recompRenderers` then names the file in place of a switch.
static PREFERRED_PROGRAM: std::sync::Mutex<Option<&'static str>> = std::sync::Mutex::new(None);

/// Whether a module's file, such as `XA.EXE@1.1`, is the program `file` names.
fn same_program(module: &str, file: &str) -> bool {
    let name = without_tag(module);
    name.rsplit('/').next().unwrap_or(name).eq_ignore_ascii_case(file)
}

/// The program a renderer's switch names, if it names one of the port's programs.
fn renderer_program(game: &Game, index: usize) -> Option<&'static str> {
    let (switch, _) = *game.renderers.get(index)?;
    programs(game).iter().any(|program| same_program(program[0].file, switch)).then_some(switch)
}

/// Makes the programs of the chosen renderer the ones started, when there's one in the folder.
pub(crate) fn choose_renderer(game: &Game, index: usize) {
    *PREFERRED_PROGRAM.lock().unwrap() = renderer_program(game, index);
}

/// Whether the folder can run the renderer: always, unless the renderer is a
/// program of its own that the folder lacks, such as Glide on the German disc,
/// which has only the software `XA.EXE`. A disc image has its own programs, or
/// those of its unpacked copy, which a patch may have added to.
pub(crate) fn renderer_available(game: &Game, folder: &str, index: usize) -> bool {
    let Some(file) = renderer_program(game, index) else { return index < game.renderers.len() };
    let path = std::path::Path::new(folder);
    let unpacked;
    let mut folder = folder;
    if host::cds::is_disc(path) {
        match unpacked_copy(game, path) {
            Some(copy) => {
                unpacked = copy.display().to_string();
                folder = &unpacked;
            }
            None => return programs_on_image(game, path).iter().any(|program| same_program(program[0].file, file)),
        }
    }
    programs(game).iter().any(|program| same_program(program[0].file, file) && find_file(folder, program[0].file).is_some_and(|path| fits(file_fit(&program[0], &path))))
}

/// The chosen renderer if the folder can run it, or else the first it can.
pub(crate) fn usable_renderer(game: &Game, folder: &str, chosen: usize) -> usize {
    if game.renderers.is_empty() || renderer_available(game, folder, chosen) {
        return chosen;
    }
    (0..game.renderers.len()).find(|&index| renderer_available(game, folder, index)).unwrap_or(chosen)
}

/// Larger than any program of the game: nothing bigger is read as one.
const LARGEST_PROGRAM: usize = 16 << 20;

/// How a file stands to a module's translated code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    /// The release translated.
    Supported,
    /// Another release, such as a translation, whose code and every address of
    /// it in its data are the translated one's: the code fits it, and its data
    /// comes from the player's file. Nobody tried it.
    Untested,
    /// Not a file the code fits, and why, for the log.
    Different(&'static str),
}

/// Whether the translated code fits a file of this verdict.
fn fits(fit: Fit) -> bool {
    !matches!(fit, Fit::Different(_))
}

/// How the file with these contents and this SHA-256 stands to the module.
fn fit(module: &Module, data: &[u8], found: &str) -> Fit {
    if found == module.sha256 {
        return Fit::Supported;
    }
    if module.code.is_empty() {
        return Fit::Different("the port has no fingerprint of its code");
    }
    let image = (data.len() <= LARGEST_PROGRAM).then(|| pe::Image::parse_any(data)).flatten();
    let Some(mut image) = image else { return Fit::Different("not a program this can read") };
    image.rebase(module.base);
    let (code, pointers) = image.fingerprint();
    if code != module.code {
        Fit::Different("its code differs")
    } else if pointers != module.pointers {
        Fit::Different("its data names other places in the code")
    } else if found == host::rtpatch::CD_PROGRAM {
        // GOG's program but for the name of the levels' folder, and tried.
        Fit::Supported
    } else {
        Fit::Untested
    }
}

/// Whether the port runs a program with these contents, for what a patch made.
pub(crate) fn runs(game: &Game, data: &[u8]) -> bool {
    programs(game).iter().any(|program| fits(checked_file(&program[0], "the patched program", data)))
}

/// `checked_file` for a file on disk.
fn file_fit(module: &Module, path: &std::path::Path) -> Fit {
    let data = std::fs::read(path).unwrap_or_default();
    checked_file(module, &path.display().to_string(), &data)
}

/// Checks a file against a module, and writes its hash and the verdict to the
/// log, so a player's log says which version they have even when it isn't a
/// supported one (the supported versions' hashes are in the README). Once per
/// file and contents, since the launcher checks again whenever the folder changes.
fn checked_file(module: &Module, place: &str, data: &[u8]) -> Fit {
    static LOGGED: std::sync::Mutex<Vec<(String, Fit)>> = std::sync::Mutex::new(Vec::new());
    let found: String = Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect();
    let key = format!("{} {} {place} {found}", module.file, module.sha256);
    let mut logged = LOGGED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&(_, verdict)) = logged.iter().find(|(known, _)| *known == key) {
        return verdict;
    }
    let verdict = fit(module, data, &found);
    let words = match verdict {
        Fit::Supported => "supported".to_string(),
        Fit::Untested => "an untested release with the supported one's code".to_string(),
        Fit::Different(why) => format!("not {}: {why}", without_tag(module.file)),
    };
    crate::runlog::line(&format!("checked {place}: {} bytes, sha256 {found}, {words}", data.len()));
    logged.push((key, verdict));
    verdict
}

/// Folders of an unpacked disc whose files the game's installer copied to the
/// game's own folder, from `recompInstall`, such as `EXTREME/ROOT` and then
/// `EXTREME`. The game then runs on the disc's files as if installed: a file
/// that isn't in the game folder is looked for in these.
static INSTALL_FOLDERS: std::sync::OnceLock<&'static [&'static str]> = std::sync::OnceLock::new();

pub(crate) fn install_folders() -> &'static [&'static str] {
    INSTALL_FOLDERS.get().copied().unwrap_or(&[])
}

/// The game's CD as its table of contents says, from `recompCdTracks`: where
/// each track starts, in sectors from the start of the disc, track 1 first,
/// and where the disc ends. Empty when the port doesn't give it.
static CD_TRACKS: std::sync::OnceLock<&'static [u32]> = std::sync::OnceLock::new();

pub(crate) fn cd_tracks() -> &'static [u32] {
    CD_TRACKS.get().copied().unwrap_or(&[])
}

/// A module's file name without the tag that tells two versions apart, as
/// in `XA_3DFX.EXE@1.1`.
fn without_tag(name: &str) -> &str {
    name.split_once('@').map_or(name, |(path, _)| path)
}

pub struct Game {
    pub title: &'static str,
    /// The release, from the generated repo's `VERSION` file, such as `0.5-beta`.
    pub version: &'static str,
    pub needs: &'static str,
    pub command: &'static str,
    /// Command-line switches, the guest address each sets to 1, and its label.
    /// With address 0 the game reads the switch itself, from its command line.
    pub switches: &'static [(&'static str, u32, &'static str)],
    /// The renderers the launcher offers, from `recompRenderers`: the game's own switch that
    /// picks each, or the program file that is that renderer, and its label. The first is the
    /// default.
    pub renderers: &'static [(&'static str, &'static str)],
    /// The languages the launcher offers, from `recompLanguages`, the same way.
    pub languages: &'static [(&'static str, &'static str)],
    /// Mods the player can turn off in the launcher: the file in `mods/`, its
    /// label, whether it starts on, and whether its row is on the launcher's
    /// advanced page. Mods not listed are always on.
    pub mods: &'static [(&'static str, &'static str, bool, bool)],
    pub modules: &'static [Module],
    /// Each program's translated functions, by address: one table per program crate.
    pub tables: &'static [&'static [(u32, GuestFn)]],
    pub icon: &'static [u8],
    /// CD music files, from `recompMusic`: see `host::State::music`.
    pub music: &'static [(&'static str, u32, u32)],
    /// Registry strings the game expects from its installer, from
    /// `recompRegistry`: the key and name, and the text.
    pub registry: &'static [(&'static str, &'static str)],
    /// The volume label of the game's CD, from `recompCd`. With one, the game
    /// finds a CD drive D: with that label, which is the game folder.
    pub cd: &'static str,
    /// Folders of the disc that its installer copied into the game's folder,
    /// from `recompInstall`: see `install_folders`.
    pub install: &'static [&'static str],
    /// The CD's track layout, from `recompCdTracks`: see `cd_tracks`.
    pub cd_tracks: &'static [u32],
    /// Exit codes besides 0 that mean the player quit, from `recompNormalExits`.
    pub normal_exits: &'static [i32],
}

/// A program with no console would otherwise end without a word, so a crash
/// goes into `<program>.log` and tells the player.
fn report_crashes(title: &'static str) {
    std::panic::set_hook(Box::new(move |information| {
        let text = format!("{title} stopped with an error:\n\n{information}");
        let backtrace = std::backtrace::Backtrace::force_capture();
        crate::runlog::write_panic(&format!("\n{text}\n\nbacktrace:\n{backtrace}\n"));
        let text = match crate::runlog::path() {
            Some(path) => format!("{text}\n\nPlease send this file with your report:\n{}", path.display()),
            None => text,
        };
        if crate::runlog::automated() {
            eprintln!("{text}");
        } else {
            host::video::show_error(title, &text);
        }
    }));
}

#[cfg(test)]
mod crash_tests;
#[cfg(test)]
mod fit_tests;

/// What the run chose, at the top of `recomp.log`.
fn log_settings(game: &Game, settings: &Settings, folder: &str, command: &str) {
    let on = |list: Vec<&str>| if list.is_empty() { "none".to_string() } else { list.join(", ") };
    crate::runlog::line(&format!("game folder: {folder}"));
    if let Some((_, label)) = game.renderers.get(settings.renderer) {
        crate::runlog::line(&format!("renderer: {label}"));
    }
    if let Some((_, label)) = game.languages.get(settings.language) {
        crate::runlog::line(&format!("language: {label}"));
    }
    let switches: Vec<&str> = game.switches.iter().zip(&settings.switches).filter(|(_, on)| **on).map(|((name, _, _), _)| *name).collect();
    crate::runlog::line(&format!("switches: {}", on(switches)));
    let off: Vec<&str> = game.mods.iter().zip(&settings.mods).filter(|(_, on)| !**on).map(|((file, _, _, _), _)| *file).collect();
    crate::runlog::line(&format!("mods off: {}", on(off)));
    crate::runlog::line(&format!(
        "3D height {}, aspect {}, fullscreen {}, vsync {}, Glide on the processor {}",
        settings.height,
        host::aspect::NAMES.get(settings.aspect).copied().unwrap_or("?"),
        settings.fullscreen,
        settings.vsync,
        settings.processor
    ));
    crate::runlog::line(&format!("command: {command}"));
    crate::runlog::line("--- the game's output ---");
}

/// The game folder's name that every port knows: where earlier builds unpacked
/// discs, and where a player may put the game's files by hand.
const PLAIN_FOLDER: &str = "game";

/// The folder a port unpacks or copies a disc into, `<program>-game`, so that
/// ports whose programs are in one folder each keep their own.
pub(crate) fn own_folder_name() -> String {
    format!("{}-game", host::launcher::program_name())
}

/// Without a path, the game folder is `<program>-game` or `game` here or beside
/// the program, or else this folder or the program's own, for a build copied in
/// with the game's files.
pub(crate) fn default_folder(game: &Game) -> String {
    let program = std::env::current_exe().ok().and_then(|path| Some(path.parent()?.to_path_buf()));
    // With the XDG folders chosen, an unpacked disc is in the data folder.
    let bases = [Some(std::path::PathBuf::new()), program.clone(), host::launcher::files_folder()];
    let own = own_folder_name();
    let mut places: Vec<std::path::PathBuf> = bases.into_iter().flatten().flat_map(|base| [base.join(&own), base.join(PLAIN_FOLDER)]).collect();
    places.push(std::path::PathBuf::from("."));
    places.extend(program);
    let firsts: Vec<&str> = programs(game).iter().map(|program| program[0].file).collect();
    let found = places.iter().map(|place| place.to_string_lossy().to_string()).find(|place| firsts.iter().any(|file| find_file(place, file).is_some()));
    found.unwrap_or(own)
}

/// Checks the files the code was recompiled from, before anything starts. Only the folder
/// itself counts: Extreme Assault's port also takes a folder with an installed game and a CD
/// image somewhere below it, which here made a game out of a collection (user, 2026-12-23).
pub(crate) fn check_files(game: &Game, folder: &str) -> Result<(), String> {
    folder_fit(game, folder).map(|_| ())
}

/// Whether a folder or disc image passes its check with a release nobody tried
/// (`Fit::Untested`), for the launcher's warning.
pub(crate) fn untested_in(game: &Game, place: &str) -> bool {
    let path = std::path::Path::new(place);
    match host::cds::is_disc(path) {
        true => image_fit(game, path) == Ok(true),
        false => folder_fit(game, place) == Ok(true),
    }
}

/// `check_files`, telling whether the folder holds a release nobody tried.
fn folder_fit(game: &Game, folder: &str) -> Result<bool, String> {
    let mut missing = Vec::new();
    let mut different = Vec::new();
    let mut untested = false;
    for module in program_in(game, folder) {
        match find_file(folder, module.file) {
            None => missing.push(module.file),
            Some(path) => match file_fit(module, &path) {
                Fit::Supported => {}
                Fit::Untested => untested = true,
                Fit::Different(_) => different.push(without_tag(module.file)),
            },
        }
    }
    let missing: Vec<&str> = missing.into_iter().map(without_tag).collect();
    if missing.is_empty() && different.is_empty() {
        return Ok(untested);
    }
    let absolute = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    let mut text = format!("{} can't start, because of the files in this folder:\n{absolute}\n", game.title);
    if !missing.is_empty() {
        text.push_str(&format!("\nMissing: {}\n", missing.join(", ")));
    }
    if !different.is_empty() {
        text.push_str(&format!("\nFrom a different version: {}\n", different.join(", ")));
    }
    text.push_str(&format!(
        "\n{} needs {}.\n\nPut this program in the game's folder, or put the game's files in a folder named {} beside it, or start it with the folder as its argument.",
        game.title,
        game.needs,
        own_folder_name()
    ));
    Err(text)
}

/// Checks a disc image as `check_files` checks a folder, with a reason short
/// enough for the launcher.
pub(crate) fn check_image(game: &Game, image: &std::path::Path) -> Result<(), String> {
    image_fit(game, image).map(|_| ())
}

/// `check_image`, telling whether the image holds a release nobody tried. A
/// supported program on the image counts before an untested one.
fn image_fit(game: &Game, image: &std::path::Path) -> Result<bool, String> {
    // The game's CDs hold version 1.06, so their unpacked copy counts, once it's patched.
    if let Some(set) = host::cds::set_of(image) {
        set?;
        let copy = cds_copy(image).ok_or(CDS_UNPATCHED)?;
        return folder_fit(game, &copy.display().to_string()).map_err(|_| CDS_UNPATCHED.to_string());
    }
    let mut disc = host::disc::Disc::of(image).map_err(|_| "Not a disc image this can read".to_string())?;
    let files = disc.files();
    // The count tells a disc of something else from an image that couldn't
    // be read: that one has no files at all.
    let mut problem = format!("Not this game's disc ({} files)", files.len());
    let mut untested_found = false;
    'programs: for program in programs(game) {
        let mut untested = false;
        for module in program {
            let name = without_tag(module.file);
            let places: Vec<String> = std::iter::once(name.to_string()).chain(install_folders().iter().map(|folder| format!("{folder}/{name}"))).collect();
            let Some(entry) = places.iter().find_map(|place| files.iter().find(|entry| entry.path.eq_ignore_ascii_case(place))) else {
                continue 'programs;
            };
            let data = disc.read(entry).map_err(|_| "The disc image is damaged".to_string())?;
            match checked_file(module, &format!("{} : {}", image.display(), entry.path), &data) {
                Fit::Supported => {}
                Fit::Untested => untested = true,
                Fit::Different(_) => {
                    problem = "This disc is a different version".to_string();
                    continue 'programs;
                }
            }
        }
        if !untested {
            return Ok(false);
        }
        untested_found = true;
    }
    if untested_found {
        return Ok(true);
    }
    Err(problem)
}

/// Why the game's CDs can't start as they are. The launcher says it at more length.
const CDS_UNPATCHED: &str = "The CDs hold version 1.06, which needs patch 1.30";

/// The folder the game's CDs were unpacked to earlier, for an image of one of them.
pub(crate) fn cds_copy(image: &std::path::Path) -> Option<std::path::PathBuf> {
    if !host::cds::is_disc(image) {
        return None;
    }
    let set = host::cds::set_of(image)?.ok()?;
    let (folder, done) = cds_place(&set);
    done.then_some(folder)
}

fn cds_place(set: &host::cds::Set) -> (std::path::PathBuf, bool) {
    host::cds::place(&host::launcher::files_folder().unwrap_or_default(), &own_folder_name(), set)
}

/// Whether the image is one of the game's four CDs, all there, and patch 1.30 isn't in their
/// unpacked copy yet, or there's no copy.
pub(crate) fn cds_want_patch(image: &std::path::Path) -> bool {
    host::cds::is_disc(image)
        && host::cds::set_of(image).is_some_and(|set| set.is_ok())
        && cds_copy(image).map_or(true, |copy| host::rtpatch::wanted(&copy.display().to_string()))
}

/// Where a disc image is unpacked, and whether that's done already:
/// `<program>-game` beside the program, which is also where a start without any
/// path looks first, or the same with the version's name when that folder holds
/// something else.
pub(crate) fn unpack_target(game: &Game, image: &std::path::Path) -> (std::path::PathBuf, bool) {
    let base = host::launcher::files_folder().unwrap_or_default();
    target_for(&base, &programs_on_image(game, image))
}

fn target_for(base: &std::path::Path, wanted: &[&[Module]]) -> (std::path::PathBuf, bool) {
    let own = own_folder_name();
    let plain = base.join(&own);
    let Some(first) = wanted.first() else { return (plain, false) };
    // The version's name without its spaces and dots.
    let version: String = first[0].name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let named = base.join(format!("{own}-{version}"));
    // A copy made earlier stays in use, with its saves, even if the first name
    // has become free since; also one an earlier build made in `game`.
    let earlier = [base.join(PLAIN_FOLDER), base.join(format!("{PLAIN_FOLDER}-{version}"))];
    if let Some(copy) = [&plain, &named, &earlier[0], &earlier[1]].into_iter().find(|folder| holds(folder, wanted)) {
        return (copy.clone(), true);
    }
    (if plain.exists() { named } else { plain }, false)
}

/// Where a copy of a read-only game folder goes under `base`, and whether it's
/// there already: the port's own folder, or a `game` that `holds` the game.
fn game_copy(base: &std::path::Path, holds: impl Fn(&std::path::Path) -> bool) -> (std::path::PathBuf, bool) {
    let own = base.join(own_folder_name());
    match [own.clone(), base.join(PLAIN_FOLDER)].into_iter().find(|folder| holds(folder)) {
        Some(copy) => (copy, true),
        None => (own, false),
    }
}

/// The folder an image was unpacked to earlier, if it was.
pub(crate) fn unpacked_copy(game: &Game, image: &std::path::Path) -> Option<std::path::PathBuf> {
    let (folder, done) = unpack_target(game, image);
    done.then_some(folder)
}

/// Unpacks a disc image where `unpack_target` says, unless that's done, and
/// returns the folder. `progress` gets the bytes written so far and the total.
pub(crate) fn unpack_image(game: &Game, image: &std::path::Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    // The game's four CDs are unpacked together, without the patch, which goes in afterwards.
    if let Some(set) = host::cds::set_of(image) {
        let set = set?;
        let (target, done) = cds_place(&set);
        if !done {
            if target.exists() {
                return Err(format!("{} is in the way: it holds other files. Move or delete it.", target.display()));
            }
            println!("unpacking the CDs of {} into {}", image.display(), target.display());
            host::cds::unpack(&set, &target, progress)?;
        }
        return Ok(target.display().to_string());
    }
    check_image(game, image)?;
    let (target, done) = unpack_target(game, image);
    if !done {
        if target.exists() {
            return Err(format!("{} is in the way: it holds other files. Move or delete it.", target.display()));
        }
        println!("unpacking {} into {}", image.display(), target.display());
        host::disc::unpack(image, &target, progress)?;
        choose_cd_music(image, &target);
    }
    // The image's music is played from the image, so the folder keeps where it is.
    host::cue::keep(image, &target);
    Ok(target.display().to_string())
}

/// The drive behind a read-only folder that is a mounted CD or DVD, read like a disc image.
pub(crate) fn disc_drive(folder: &std::path::Path) -> Option<std::path::PathBuf> {
    (folder.is_dir() && !host::disc::is_writable(folder)).then(|| host::disc::drive_of(folder)).flatten()
}

/// A game folder that can't be written to, such as a mounted CD or DVD, is copied into
/// `<program>-game` beside the program, since the game writes its saves and settings
/// beside its files. Gives the folder to use: the copy, or `folder` itself when it's
/// writable or doesn't hold the game.
pub(crate) fn copy_read_only(game: &Game, folder: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let path = std::path::Path::new(folder);
    if !path.is_dir() || check_files(game, folder).is_err() || host::disc::is_writable(path) {
        return Ok(folder.to_string());
    }
    let base = host::launcher::files_folder().unwrap_or_default();
    let (target, done) = game_copy(&base, |copy| check_files(game, &copy.display().to_string()).is_ok());
    let copy = target.display().to_string();
    if done {
        return Ok(copy);
    }
    if target.exists() {
        return Err(format!("{folder} can't be written to, and {copy} is in the way of a copy: it holds other files. Move or delete it."));
    }
    host::disc::copy_folder(path, &target, progress)?;
    Ok(copy)
}

/// The folder the game runs in for what the player chose: that folder, or a
/// disc image's unpacked copy. A folder that holds only an image stands for it.
pub(crate) fn playable_folder(game: &Game, chosen: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let mut place = std::path::PathBuf::from(chosen);
    // A mounted CD or DVD whose game is somewhere on it stands for its drive.
    if check_files(game, chosen).is_err() {
        if let Some(drive) = disc_drive(&place).filter(|drive| check_image(game, drive).is_ok()) {
            place = drive;
        }
    }
    if place.is_dir() && check_files(game, chosen).is_err() {
        place = host::cds::image_in(&place).or_else(|| host::disc::image_in(&place)).unwrap_or(place);
    }
    if !host::cds::is_disc(&place) {
        return copy_read_only(game, chosen, progress);
    }
    unpack_image(game, &place, progress).map_err(|problem| {
        format!("{} can't use this disc image:\n{}\n\n{problem}\n\n{} needs {}.", game.title, place.display(), game.title, game.needs)
    })
}

/// After a disc image is unpacked: CD music from the image, rather than
/// MIDI, as the game's setting (see `cue::prefer_cd_music`). Only on a fresh
/// unpack, so a choice the player makes later stays.
pub(crate) fn choose_cd_music(image: &std::path::Path, target: &std::path::Path) {
    if let Some(config) = find_file(&target.display().to_string(), "INIT.CFG") {
        host::cue::prefer_cd_music(image, &config);
        use_controller(&config);
    }
}

/// The game's reset of its controls, and a folder unpacked before the
/// controller came, leave the disc's bindings (forward and back on a/z, a/y
/// on the German disc, height on the left stick). Those get the controller's again at each
/// start; bindings the player chose in Controls Setup stay.
fn restore_controller(folder: &str) {
    let Some(config) = find_file(folder, "INIT.CFG") else { return };
    let Ok(data) = std::fs::read(&config) else { return };
    let text = String::from_utf8_lossy(&data);
    let german = text.lines().any(|line| line.trim().eq_ignore_ascii_case("LANGUAGE=GERMAN"));
    host::gamepad::GERMAN.store(german, std::sync::atomic::Ordering::Relaxed);
    if is_disc_binding(&text) {
        use_controller(&config);
    }
}

/// Whether the game wrote to `INIT.CFG` since it last closed it.
static CONFIG_WRITTEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn is_config(path: &std::path::Path) -> bool {
    path.file_name().is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("INIT.CFG"))
}

/// The game wrote to a file; only `INIT.CFG` counts (`config_closed`).
pub(crate) fn config_written(path: &std::path::Path) {
    if is_config(path) {
        CONFIG_WRITTEN.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether the player was told this session that the controls were reset.
static TOLD_OF_RESET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The game closed a file. When it's `INIT.CFG` with the disc's bindings
/// again, the player reset the controls in Adjust Controls, which the game
/// applies at once and writes when the player leaves that screen (user's
/// test, 2026-11-29); the controller's come back only at the next start
/// (`restore_controller`), so the player is told (user, 2026-11-29: "just
/// the fallback with the message"). Once a session.
pub(crate) fn config_closed(cpu: &mut crate::cpu::Cpu, path: &std::path::Path) {
    if !is_config(path) || !CONFIG_WRITTEN.swap(false, std::sync::atomic::Ordering::Relaxed) || TOLD_OF_RESET.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let Ok(data) = std::fs::read(path) else { return };
    if !is_disc_binding(&String::from_utf8_lossy(&data)) {
        return;
    }
    TOLD_OF_RESET.store(true, std::sync::atomic::Ordering::Relaxed);
    println!("the controls were reset: the controller's layout comes back at the next start");
    tell_of_reset(cpu);
}

/// The message itself; the script's `message:reset` shows it too.
pub(crate) fn tell_of_reset(cpu: &mut crate::cpu::Cpu) {
    let (title, text) = reset_message(host::gamepad::GERMAN.load(std::sync::atomic::Ordering::Relaxed));
    host::ask(cpu, title, text, "OK", "");
}

fn reset_message(german: bool) -> (&'static str, &'static str) {
    if german {
        ("Controller", "Die Steuerung ist zurückgesetzt. Die Standardbelegung des Controllers gilt wieder nach einem Neustart des Spiels.")
    } else {
        ("Controller", "The controls are reset. The default controller layout will work again after restarting the game.")
    }
}

/// The disc's bindings, which the game's reset brings back too: forward and
/// back on a and z, or a and y on the German disc, where a German keyboard
/// has y (user, 2026-12-12: no message after a reset in the German game).
fn is_disc_binding(text: &str) -> bool {
    let has = |wanted: &str| text.lines().any(|line| line.trim().eq_ignore_ascii_case(wanted));
    (has("FORBACK=KEY@<NO_KEY>@a@z") || has("FORBACK=KEY@<NO_KEY>@a@y")) && has("HEIGHT=JOY@<NO_KEY>@Y_AXES_1_N")
}

#[cfg(test)]
#[test]
fn only_the_discs_bindings_are_replaced() {
    assert!(is_disc_binding("STEERING=NORMAL\r\nFORBACK=KEY@<NO_KEY>@a@z\r\nHEIGHT=JOY@<NO_KEY>@Y_AXES_1_N\r\n"));
    assert!(is_disc_binding("LANGUAGE=GERMAN\r\nSTEERING=NORMAL\r\nFORBACK=KEY@<NO_KEY>@a@y\r\nHEIGHT=JOY@<NO_KEY>@Y_AXES_1_N\r\n"), "the German disc's");
    assert!(!is_disc_binding("FORBACK=JOY@<NO_KEY>@Y_AXES_1_N\r\nHEIGHT=JOY@<NO_KEY>@Y_AXES_2_N\r\n"));
    assert!(!is_disc_binding("FORBACK=KEY@<NO_KEY>@w@s\r\nHEIGHT=JOY@<NO_KEY>@Y_AXES_1_N\r\n"));
}

/// The controller as the game's joystick from the start (see
/// `gamepad::game_port_read`): a 4-button joystick, calibrated to the
/// runtime's counts, so no calibration is needed. The disc's own controls
/// already put turning and height on the joystick. Only the named lines
/// change, and the file keeps its DOS line endings.
fn use_controller(config: &std::path::Path) {
    let calibrated = host::gamepad::port_calibration();
    let wanted = [
        ("JOYSTICKTYP", "4BUTTON".to_string()),
        // The game's presets (`NORMAL`, `PILOT`, `ARCADE`) bring their own
        // bindings, so the lines below only count with its own choice.
        ("STEERING", "INDIVIDUAL".to_string()),
        ("JOY1X", calibrated.clone()),
        ("JOY1Y", calibrated.clone()),
        ("JOY2X", calibrated.clone()),
        ("JOY2Y", calibrated),
        // The left stick flies: forward and back, and turning. The
        // triggers are the throttle, for height, and the right stick slides.
        ("FORBACK", "JOY@<NO_KEY>@Y_AXES_1_N".to_string()),
        ("ROTATE", "JOY@<NO_KEY>@X_AXES_1".to_string()),
        ("HEIGHT", "JOY@<NO_KEY>@Y_AXES_2_N".to_string()),
        ("SLIDE", "JOY@<NO_KEY>@X_AXES_2".to_string()),
        // Not the controller: the briefings as text and voice (Options'
        // "Briefing", 0 text, 1 both, 2 voice). The disc says 2, which leaves
        // every spoken line without its text box; an installed copy set up
        // on DOS (and the original in the user's recording) has 1.
        ("BRIEFING", "1".to_string()),
    ];
    let Ok(data) = std::fs::read(config) else { return };
    let text = String::from_utf8_lossy(&data);
    let changed: String = text
        .split_inclusive('\n')
        .map(|line| {
            let name = line.split('=').next().unwrap_or_default().trim();
            match wanted.iter().find(|(wanted, _)| name.eq_ignore_ascii_case(wanted)) {
                Some((name, value)) => format!("{name}={value}{}", if line.ends_with("\r\n") { "\r\n" } else if line.ends_with('\n') { "\n" } else { "" }),
                None => line.to_string(),
            }
        })
        .collect();
    if changed != text && std::fs::write(config, changed).is_ok() {
        println!("the controller is the joystick in {}", config.display());
    }
}

fn find_file(folder: &str, name: &str) -> Option<std::path::PathBuf> {
    // A name may hold folders, such as `Z/WINZ.EXE` on a copy of a disc. Each
    // part is matched without regard to case. On an unpacked disc, the file
    // may be in one of the folders the installer would have copied.
    let name = without_tag(name);
    let find = |name: &str| {
        let mut path = std::path::PathBuf::from(folder);
        for part in name.split('/') {
            path = std::fs::read_dir(&path).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part)).map(|entry| entry.path())?;
        }
        Some(path)
    };
    find(name).or_else(|| install_folders().iter().find_map(|install| find(&format!("{install}/{name}"))))
}

fn load_images(modules: &[Module], folder: &str) -> Vec<(String, pe::Image)> {
    modules
        .iter()
        .map(|module| {
            let path = find_file(folder, module.file).unwrap_or_else(|| panic!("{} is missing from {folder}", module.file));
            let file = std::fs::read(path).expect("a game file can't be read");
            let mut image = pe::Image::parse_any(&file).expect("a game file isn't a 32-bit Windows or DOS/4GW program");
            image.rebase(module.base);
            // Other modules import it by its name alone, whatever folder it's in.
            let file = without_tag(module.file);
            (file.rsplit('/').next().unwrap_or(file).to_lowercase(), image)
        })
        .collect()
}

fn resolve(image: &pe::Image, others: &[(String, pe::Image)], cpu: &mut Cpu, known: &mut HashMap<String, u32>) {
    for import in &image.imports {
        let label = match &import.name {
            Some(name) => format!("{}!{name}", import.dll),
            None => format!("{}!#{}", import.dll, import.ordinal),
        };
        let export = others.iter().find(|(file, _)| *file == import.dll).and_then(|(_, other)| {
            other.exports.iter().find(|e| match &import.name {
                Some(name) => e.name.as_deref() == Some(name),
                None => e.ordinal == import.ordinal,
            })
        });
        let address = match export {
            Some(export) => export.address,
            None => *known.entry(label.clone()).or_insert_with(|| {
                let key = import.name.clone().unwrap_or_else(|| format!("#{}", import.ordinal));
                let function = host::find(&import.dll, &key);
                cpu.imports.push(Host { name: label.clone(), function });
                IMPORT_BASE + cpu.imports.len() as u32 - 1
            }),
        };
        cpu.w32(import.slot, address);
    }
}

fn start(game: &'static Game, folder: String, switches: Vec<bool>, mods: Vec<bool>, command: &'static str) {
    let table: Vec<(u32, GuestFn)> = game.tables.iter().flat_map(|table| table.iter().copied()).collect();
    let images = load_images(program_in(game, &folder), &folder);
    host::cue::find(std::path::Path::new(&folder));
    let mut cpu = Cpu {
        eax: 0, ecx: 0, edx: 0, ebx: 0, esp: STACK_TOP - 0x100, ebp: 0, esi: 0, edi: 0, returned_to: 0,
        segments: [host::dos::FLAT; 6], bases: [0; 6],
        cf: false, zf: false, sf: false, of: false, df: false, parity: 1,
        fs_base: THREAD_BLOCK,
        st: [0.0; 8], top: 0, c0: false, c1: false, c2: false, c3: false, fpu_control: 0x27f,
        memory: crate::sys::reserve_memory(),
        functions: table.iter().copied().collect(),
        imports: Vec::new(),
        host: Box::new(host::State::new(&folder)),
        trace: std::env::var_os("RECOMP_TRACE").is_some(),
        trace_filter: std::env::var("RECOMP_TRACE").ok().filter(|value| value != "1"),
        watched: HashMap::new(),
        watch_counts: HashMap::new(),
        profiling: false,
        hits: HashMap::new(),
        error_function: None,
    };
    // Where guest memory and the runtime's state lie, for a crash report's addresses.
    println!(
        "memory: guest {:p} to {:p}, the game thread's host heap at {:p}",
        cpu.memory,
        cpu.memory.wrapping_add(1 << 32),
        &*cpu.host as *const host::State
    );
    let errors = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("errors:").map(str::to_string));
    if let Some(address) = errors {
        cpu.host.script.steps.pop_front();
        cpu.error_function = u32::from_str_radix(&address, 16).ok();
        cpu.profiling = true;
    }
    // A script can name a DLL with a `watch:` first step, to log its exports.
    let watched = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("watch:").map(str::to_string));
    if let Some(watched) = watched {
        cpu.host.script.steps.pop_front();
        for (name, image) in &images {
            if *name == watched.to_lowercase() {
                for export in &image.exports {
                    cpu.watched.insert(export.address, export.name.clone().unwrap_or_default());
                }
            }
        }
    }
    for (_, image) in &images {
        unsafe { std::ptr::copy_nonoverlapping(image.memory.as_ptr(), cpu.memory.add(image.base as usize), image.memory.len()) };
    }
    let mut known = HashMap::new();
    for (_, image) in &images {
        resolve(image, &images, &mut cpu, &mut known);
    }
    for ((_, address, _), on) in game.switches.iter().zip(switches) {
        // A switch at 0 went on the command line instead.
        if on && *address != 0 {
            cpu.w32(*address, 1);
        }
    }
    cpu.w32(THREAD_BLOCK, 0xffff_ffff); // No exception handlers yet.
    cpu.w32(THREAD_BLOCK + 4, STACK_TOP);
    cpu.w32(THREAD_BLOCK + 8, STACK_TOP - STACK_SIZE);
    cpu.w32(THREAD_BLOCK + 0x18, THREAD_BLOCK);
    host::frame_rate::tell(&mut cpu);

    println!("{} modules loaded, {} functions, {} imports for the runtime", images.len(), table.len(), cpu.imports.len());
    if let Ok(path) = std::env::var("RECOMP_IMPORTS") {
        let missing: Vec<&str> = cpu.imports.iter().filter(|host| host.function.is_none()).map(|host| host.name.as_str()).collect();
        let _ = std::fs::write(path, missing.join("\n"));
    }
    cpu.host.title = game.title;
    cpu.host.command = command;
    cpu.host.icon = game.icon;
    cpu.host.music = game.music;
    cpu.host.cd = game.cd;
    cpu.host.registry = host::registry::Registry::load(&cpu.host.folder, game.registry);
    cpu.host.mods_off = game.mods.iter().zip(mods).filter(|(_, on)| !on).map(|((file, ..), _)| *file).collect();
    let entry = images[0].1.entry;
    if images[0].1.is_dos() {
        // DOS's start: the PSP, the environment and the selectors, with the
        // program as `Z.BAT` and friends named it.
        let program = format!("C:\\{}", images[0].0.to_uppercase());
        // The words after the program's name, as a batch file such as
        // `LOWMEM.BAT` passed them (`forbidhires`).
        let line = std::env::var("RECOMP_COMMAND").unwrap_or_else(|_| command.to_string());
        let from_command = line.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
        let arguments = std::env::var("RECOMP_DOS_ARGUMENTS").ok().filter(|text| !text.is_empty()).unwrap_or(from_command);
        if !arguments.is_empty() {
            println!("{program} {arguments}");
        }
        // The program really started, which the renderer chose (XA.EXE or XA_3DFX.EXE).
        crate::runlog::line(&format!("started: {program} {arguments}"));
        host::dos::start(&mut cpu, images[0].1.stack, &program, &arguments);
    }
    for (name, image) in images {
        cpu.host.modules.push(host::LoadedModule {
            name,
            base: image.base,
            entry: image.entry,
            exports: image.exports,
            started: !image.is_dll, // The program's entry point runs last, below.
        });
    }
    for name in STARTED_FIRST {
        if let Some(index) = cpu.host.modules.iter().position(|module| module.name == *name) {
            cpu.start_module(index);
        }
    }
    cpu.push(0); // Returning from here ends the game.
    cpu.call(entry);
    // A program that ends normally exits through DOS or Windows. Returning
    // means a `ret` went somewhere unexpected and the frames unwound.
    println!("the game's entry point returned, to {:#x}, with esp {:#x} and eax {:#x}", cpu.returned_to, cpu.esp, cpu.eax);
}

/// What the player chose, on the command line or in the launcher.
pub struct Settings {
    pub folder: String,
    /// The height asked for 3D (480 to 2880), or `host::aspect::DISPLAY_HEIGHT`
    /// (0) for the display's own; what is drawn is the nearest the aspect
    /// offers (`host::aspect::fit_height`), and its width follows from it.
    pub height: usize,
    /// The picture's shape, an index into `host::aspect::NAMES`: Auto, the display's own
    /// size, unless chosen (`host::aspect::DEFAULT`), from the launcher's *Aspect ratio* row.
    pub aspect: usize,
    pub fullscreen: bool,
    /// Whether each pixel of the picture is one of the screen's, with black around it, instead of
    /// the picture as large as the window or display (the launcher's *Scaling*).
    pub one_to_one: bool,
    /// Whether each picture waits for the display's refresh, so none is torn. Off by default.
    pub vsync: bool,
    /// Whether Glide is drawn by the processor, only as `--drawing=processor` asks: the
    /// graphics card draws it otherwise, where it has OpenGL 3.3.
    pub processor: bool,
    /// Anisotropic filtering on the graphics card: 1 (off), 2, 4, 8 or 16.
    pub anisotropy: u32,
    /// Frames a second at most, 60 or 30 (`host::frame_rate`).
    pub frame_rate: u32,
    /// What plays the game's MIDI music (`host::fm_music`): the soundfont unless chosen.
    pub midi_music: host::fm_music::Player,
    /// Whether X and the crouch key switch crouching on and off (`host::controller`).
    pub crouch_toggles: bool,
    /// Whether the mouse and the keyboard have the modern layout (`host::modern`), not the original's.
    pub modern_controls: bool,
    /// Whether the mouse looks up and down there, too.
    pub mouse_tilts: bool,
    /// Anti-aliasing of Glide on the graphics card, samples per pixel: 1 (off, the default), 2, 4
    /// or 8 (`recomp_msaa`). The launcher's *Anti-aliasing* row, `--msaa=N`, or the hotkey's last
    /// choice.
    pub msaa: i32,
    /// Whether settings, `recomp.log` and unpacked discs go to the XDG folders (Linux).
    pub xdg: bool,
    /// Whether later starts go straight into the game, past the launcher.
    pub skip_launcher: bool,
    /// One for each of the game's switches.
    pub switches: Vec<bool>,
    /// An index into the game's renderers.
    pub renderer: usize,
    /// An index into the game's languages.
    pub language: usize,
    /// One for each of the game's optional mods: whether it's on.
    pub mods: Vec<bool>,
}

/// The renderer or language named by a label or a switch, ignoring case.
pub fn find_choice(choices: &[(&str, &str)], name: &str) -> Option<usize> {
    choices.iter().position(|(switch, label)| label.eq_ignore_ascii_case(name) || switch.eq_ignore_ascii_case(name))
}

/// The game's command line, with the chosen renderer's and language's switches in place of
/// any others from those lists, and the switches the game reads itself that are on. A
/// renderer that is a program of its own is the command's first word, its program.
fn command_with_choices(game: &Game, settings: &Settings) -> String {
    let lists = [(game.renderers, settings.renderer), (game.languages, settings.language)];
    let listed = |word: &str| lists.iter().any(|(list, _)| list.iter().any(|(switch, _)| switch.eq_ignore_ascii_case(word)));
    let mut words: Vec<&str> = game.command.split_whitespace().filter(|word| !listed(word)).collect();
    for (number, (list, index)) in lists.into_iter().enumerate() {
        if let Some((chosen, _)) = list.get(index) {
            if number == 0 && renderer_program(game, index).is_some() {
                words.insert(0, chosen);
            } else {
                words.push(chosen);
            }
        }
    }
    for ((name, address, _), on) in game.switches.iter().zip(&settings.switches) {
        if *on && *address == 0 {
            words.push(name);
        }
    }
    words.join(" ")
}

pub const DEFAULT_ANISOTROPY: u32 = 16;

/// The nearest offered anisotropy at or below `wanted`: 1 (off), 2, 4, 8 or 16.
pub fn anisotropy_step(wanted: u32) -> u32 {
    [16, 8, 4, 2].into_iter().find(|&step| wanted >= step).unwrap_or(1)
}

/// Reads `[folder] [--height=480 to 2880, the nearest the aspect offers] [--scale=N, the same as 480·N] [--aspect=4:3|16:10|16:9|21:9|auto, auto the display's own size, 4:3 when only a size is given] [--fullscreen] [--scaling=fit|1:1] [--vsync=on|off] [--drawing=processor|card] [--renderer=NAME] [--language=NAME]
/// [--frame-rate=60|30] [--midi-music=soundfont|fm] [--crouch-toggle=on|off] [--controls=classic|modern] [--mouse-look-up-down=on|off] [--mod-off=NAME] [--mod-on=NAME] [--add-patch=FILE] [--play] [game switches]`.
pub(crate) fn settings_from_arguments(game: &Game, arguments: &[String]) -> Settings {
    let has = |wanted: &str| arguments.iter().any(|argument| argument.eq_ignore_ascii_case(wanted));
    // `--scale=N` and `RECOMP_SCALE` (the tool's `zoneCheck.scale`) are the
    // earlier versions' way, 480·N high.
    let height = arguments.iter().find_map(|argument| argument.strip_prefix("--height=")?.parse::<usize>().ok());
    let scale = arguments.iter().find_map(|argument| argument.strip_prefix("--scale=")?.parse::<usize>().ok());
    let scale = scale.or_else(|| std::env::var("RECOMP_SCALE").ok()?.parse().ok());
    let height = height.or(scale.map(|scale| 480 * scale)).map_or(host::aspect::DISPLAY_HEIGHT, |height| height.clamp(host::aspect::LOWEST, host::aspect::HIGHEST));
    // Auto is the display's own size, so a size given alone means 4:3, as it
    // did before there were shapes (the zones' `zoneCheck.scale`).
    let unshaped = if height == host::aspect::DISPLAY_HEIGHT { host::aspect::DEFAULT } else { 0 };
    Settings {
        folder: arguments.iter().find(|argument| !argument.starts_with("--")).cloned().unwrap_or_else(|| default_folder(game)),
        height,
        aspect: arguments.iter().find_map(|argument| host::aspect::index_of(argument.strip_prefix("--aspect=")?)).unwrap_or(unshaped),
        fullscreen: has("--fullscreen"),
        one_to_one: has("--scaling=1:1"),
        // Off unless asked for or saved: the launcher's VSync row and the F7 hotkey turn it on
        // (user, 2026-12-11; it was on by default before).
        vsync: has("--vsync=on"),
        processor: has("--drawing=processor"),
        anisotropy: arguments.iter().find_map(|argument| argument.strip_prefix("--anisotropy=")?.parse().ok()).map_or(DEFAULT_ANISOTROPY, anisotropy_step),
        frame_rate: host::frame_rate::from_arguments(arguments).unwrap_or(host::frame_rate::DEFAULT),
        midi_music: host::fm_music::from_arguments(arguments).unwrap_or_default(),
        crouch_toggles: has("--crouch-toggle=on"),
        modern_controls: has("--controls=modern"),
        mouse_tilts: !has("--mouse-look-up-down=off"),
        msaa: recomp_msaa::from_arguments(arguments).unwrap_or(1),
        xdg: host::launcher::xdg_on(),
        skip_launcher: false,
        switches: game.switches.iter().map(|(name, _, _)| has(name)).collect(),
        renderer: arguments.iter().find_map(|argument| find_choice(game.renderers, argument.strip_prefix("--renderer=")?)).unwrap_or(0),
        language: arguments.iter().find_map(|argument| find_choice(game.languages, argument.strip_prefix("--language=")?)).unwrap_or(0),
        mods: game.mods.iter().map(|(file, _, on, _)| {
            let named = |prefix: &str| arguments.iter().any(|argument| argument.strip_prefix(prefix).is_some_and(|name| name.eq_ignore_ascii_case(file)));
            if named("--mod-off=") { false } else if named("--mod-on=") { true } else { *on }
        }).collect(),
    }
}

/// Runs the game on a thread with a host stack deep enough for its calls.
pub fn run(game: &'static Game) {
    host::launcher::choose_folders(game, &std::env::args().skip(1).collect::<Vec<String>>());
    crate::runlog::start(game.title, game.version, game.normal_exits, || host::launcher::settings_folder(game));
    report_crashes(game.title);
    let _ = INSTALL_FOLDERS.set(game.install);
    let _ = CD_TRACKS.set(game.cd_tracks);
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mut settings = settings_from_arguments(game, &arguments);
    // A test's own command line (`./port recomp NAME STEPS "" "XA.EXE forbidhires"`) picks
    // the renderer that its first word names.
    let test_command = std::env::var("RECOMP_COMMAND").ok();
    if let Some(index) = test_command.as_deref().and_then(|command| find_choice(game.renderers, command.split_whitespace().next()?)) {
        settings.renderer = index;
    }
    choose_renderer(game, settings.renderer);
    host::launcher::snapshot(game, &settings);
    // The port's keys as the player set them, with or without the launcher.
    host::launcher::load_hotkeys(game);
    if host::launcher::wanted(&arguments) {
        // The launcher guesses no folder: it shows the one saved last time, or none to choose.
        if !arguments.iter().any(|argument| !argument.starts_with("--")) {
            settings.folder = String::new();
        }
        // A player starts in fullscreen unless they chose a window before
        // (the saved setting wins) or asked for one with `--window`.
        settings.fullscreen = !arguments.iter().any(|argument| argument == "--window");
        if host::launcher::skipped(game, &arguments, &mut settings) {
            // Straight into the game with the saved settings.
        } else {
            match host::launcher::show(game, settings) {
                host::launcher::Outcome::Start(chosen) => settings = chosen,
                host::launcher::Outcome::Quit => std::process::exit(0),
                host::launcher::Outcome::Unavailable(unchanged) => settings = unchanged,
            }
        }
    }
    // The graphics code reads these when the game opens its window.
    std::env::set_var("RECOMP_HEIGHT", settings.height.to_string());
    // Only Glide is drawn wider (`host::aspect`): the software renderer stays 4:3.
    let software = game.renderers.get(settings.renderer).is_some_and(|(_, label)| label.eq_ignore_ascii_case("Software"));
    let aspect = if software { 0 } else { settings.aspect };
    std::env::set_var("RECOMP_ASPECT", host::aspect::NAMES[aspect.min(host::aspect::NAMES.len() - 1)]);
    if settings.fullscreen {
        std::env::set_var("RECOMP_FULLSCREEN", "1");
    }
    if settings.one_to_one {
        std::env::set_var("RECOMP_SCALING", "1:1");
    }
    // Only ever set: the player's own RECOMP_NO_VSYNC wins, as it does for tests.
    if !settings.vsync {
        std::env::set_var("RECOMP_NO_VSYNC", "1");
    }
    if std::env::var_os("RECOMP_ANISOTROPY").is_none() {
        std::env::set_var("RECOMP_ANISOTROPY", settings.anisotropy.to_string());
    }
    host::frame_rate::choose(settings.frame_rate);
    host::fm_music::choose(settings.midi_music);
    host::controller::choose_crouch(settings.crouch_toggles);
    host::modern::choose(settings.modern_controls, settings.mouse_tilts);
    host::acceleration::choose(host::launcher::absolute(&settings.folder), &arguments);
    // The player's own RECOMP_MSAA wins, as it does for tests.
    if std::env::var_os("RECOMP_MSAA").is_none() {
        std::env::set_var("RECOMP_MSAA", settings.msaa.to_string());
    }
    // The player's own RECOMP_GLIDE wins, as it does for tests.
    if settings.processor && std::env::var_os("RECOMP_GLIDE").is_none() {
        std::env::set_var("RECOMP_GLIDE", "cpu");
    }
    // The launcher has unpacked a chosen image already; one given on the command line is unpacked here.
    let folder = playable_folder(game, &settings.folder, &mut |_, _| {}).unwrap_or_else(|text| {
        host::video::show_error(game.title, &text);
        std::process::exit(1);
    });
    // `--add-patch=FILE`: patch 1.30 for the CD version (`ll2_130e.zip`, `ll2_130f.zip`, `ll2_130g.zip`), as the
    // launcher adds it. A relative FILE may also be in the game folder, as in tests.
    if let Some(file) = arguments.iter().find_map(|argument| argument.strip_prefix("--add-patch=")) {
        let path = std::path::Path::new(file);
        let path = if path.exists() { path.to_path_buf() } else { std::path::Path::new(&folder).join(file) };
        let added = host::rtpatch::patch_data(&path).and_then(|patch| patch.ok_or_else(|| format!("{file} isn't patch 1.30 for this game")))
            .and_then(|patch| host::rtpatch::apply_to(&folder, &patch, &|program| runs(game, program)));
        match added {
            Ok(written) => println!("patch 1.30 added: {written} files written"),
            Err(problem) => {
                host::video::show_error(game.title, &problem);
                std::process::exit(1);
            }
        }
    }
    // A renderer the folder lacks gives way to one it has: the German disc has only software.
    settings.renderer = usable_renderer(game, &folder, settings.renderer);
    choose_renderer(game, settings.renderer);
    let command: &'static str = Box::leak(command_with_choices(game, &settings).into_boxed_str());
    log_settings(game, &settings, &folder, command);
    restore_controller(&folder);
    let Settings { switches, mods, .. } = settings;
    if let Err(text) = check_files(game, &folder) {
        host::video::show_error(game.title, &text);
        std::process::exit(1);
    }
    // The installer makes SAVEGAME, and a disc doesn't hold one. Without it the
    // game can't write its saves. A read-only folder, as in tests, keeps none.
    let has_saves = std::fs::read_dir(&folder).is_ok_and(|mut entries| entries.any(|entry| entry.is_ok_and(|entry| entry.file_name().eq_ignore_ascii_case("SAVEGAME"))));
    if !game.install.is_empty() && !has_saves {
        let _ = std::fs::create_dir(std::path::Path::new(&folder).join("SAVEGAME"));
    }
    // Named, so that a crash report tells the game's thread from a library's.
    let thread = std::thread::Builder::new().name("game".to_string()).stack_size(HOST_STACK).spawn(move || start(game, folder, switches, mods, command));
    if thread.expect("couldn't start the game's thread").join().is_err() {
        crate::runlog::line("the game exited with code 1 after the error above");
        std::process::exit(1);
    }
    crate::runlog::line("the game exited with code 0");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_only_reuses_its_own_version() {
        let base = std::env::temp_dir().join("loader-test-image-version");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let module = |name: &'static str, contents: &str| {
            let sha256 = Sha256::digest(contents.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
            [Module { file: "XA.EXE", base: 0, sha256: Box::leak(sha256.into_boxed_str()), code: "", pointers: "", program: true, name }]
        };
        let (english, german) = (module("English CD 1.1.0", "english"), module("German CD 1.0.1", "german"));
        let own = own_folder_name();
        let (plain, named) = (base.join(&own), base.join(format!("{own}-german-cd-1-0-1")));

        assert_eq!(target_for(&base, &[&german]), (plain.clone(), false));
        std::fs::create_dir_all(&plain).unwrap();
        std::fs::write(plain.join("XA.EXE"), "english").unwrap();
        assert_eq!(target_for(&base, &[&english]), (plain.clone(), true));
        assert_eq!(target_for(&base, &[&german]), (named.clone(), false));
        std::fs::create_dir_all(&named).unwrap();
        std::fs::write(named.join("XA.EXE"), "german").unwrap();
        assert_eq!(target_for(&base, &[&german]), (named.clone(), true));
        std::fs::remove_dir_all(&plain).unwrap();
        assert_eq!(target_for(&base, &[&german]), (named, true));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn copies_an_earlier_build_made_stay_in_use() {
        let base = std::env::temp_dir().join(format!("loader-test-earlier-copies-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let sha256 = Sha256::digest(b"german").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        let german = [Module { file: "XA.EXE", base: 0, sha256: Box::leak(sha256.into_boxed_str()), code: "", pointers: "", program: true, name: "German CD 1.0.1" }];
        let own = base.join(own_folder_name());
        // Another port's `game` doesn't push this disc to a second name.
        std::fs::create_dir_all(base.join("game")).unwrap();
        assert_eq!(target_for(&base, &[&german]), (own.clone(), false));
        for earlier in ["game-german-cd-1-0-1", "game"] {
            let folder = base.join(earlier);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("XA.EXE"), "german").unwrap();
            assert_eq!(target_for(&base, &[&german]), (folder, true));
        }
        assert_eq!(game_copy(&base, |_| false), (own, false));
        assert_eq!(game_copy(&base, |folder| folder == base.join("game")), (base.join("game"), true));
        let _ = std::fs::remove_dir_all(&base);
    }
}
