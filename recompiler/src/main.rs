//! Static recompiler for 32-bit Windows games.
//!
//! `recomp <game> <file>=<sha256>...` checks that each file is the exact build
//! this recompilation was made for, finds its code, translates it to Rust, and
//! writes a crate to /generated, with the runtime beside it.
//!
//! A file given as `NAME|-=<sha256>` is one the player doesn't have (the
//! repository's `regenerate.sh` checks the programs it can find). It is only
//! named: its place in the order, its base and its crate's name stay as they
//! are in the repository's `src/main.rs`, so the programs that are there come
//! out the same as in a full run, and its own code isn't written.

mod discover;
mod lift;
#[allow(dead_code)]
#[path = "../runtime/src/pe.rs"]
mod pe;
#[path = "../runtime/src/le.rs"]
mod le;

use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashSet};
use std::fmt::Write;
use std::path::Path;
use std::process::ExitCode;

const FUNCTIONS_PER_FILE: usize = 300;
const FIRST_DLL_BASE: u32 = 0x1000_0000;
const DLL_SPACING: u32 = 0x0100_0000;
/// The distance between DOS programs: room for the largest program and its data.
const DOS_SPACING: u32 = 0x0100_0000;

/// What's wrong with one input file, in words for the player.
fn check_file(path: &str, expected: &str) -> Result<Vec<u8>, String> {
    let file = std::fs::read(path).map_err(|_| "is missing".to_string())?;
    let found: String = Sha256::digest(&file).iter().map(|byte| format!("{byte:02x}")).collect();
    if found == expected.to_lowercase() {
        Ok(file)
    } else {
        Err(format!("is a different build ({} bytes, SHA-256 {found})", file.len()))
    }
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            // As bytes: the runtime can carry binary files, such as a sound bank.
            let bytes = std::fs::read(entry.path())?;
            if std::fs::read(&target).ok().as_deref() != Some(&bytes[..]) {
                std::fs::write(&target, &bytes)?;
            }
        }
    }
    Ok(())
}

struct Module {
    file: String,
    base: u32,
    sha256: String,
    /// `pe::Image::fingerprint` of the file, by which the runtime knows another
    /// release that the translation fits.
    fingerprint: (String, String),
    functions: Vec<u32>,
    /// A program, not a DLL: it starts a program of its own, with the DLLs
    /// listed after it.
    program: bool,
}

/// Embeds the icon in the Windows executable.
const BUILD_SCRIPT: &str = r#"use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=icon.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let object = format!("{}/icon.o", std::env::var("OUT_DIR").unwrap());
    let status = Command::new("x86_64-w64-mingw32-windres")
        .args(["icon.rc", "-O", "coff", "-o", &object])
        .status()
        .expect("windres isn't available");
    assert!(status.success(), "windres failed");
    println!("cargo:rustc-link-arg={object}");
}
"#;

/// What the player is told about the game.
struct Info {
    title: String,
    needs: String,
    /// The command line the game sees, which is how some games pick a renderer.
    command: String,
}

/// Leaves unchanged files alone, so cargo doesn't rebuild them.
fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    std::fs::write(path, text)
}

/// Writes the generated repo: one crate per program, with its translated code,
/// its mods and its table of functions, and a small main crate that joins the
/// tables and starts the game. A crate per program keeps each compile within
/// a machine's memory: one crate with a DOS and a Windows program didn't fit
/// in 14 GB. Each program's crate depends on the one before, only so that
/// cargo compiles them one at a time.
fn write_crate(game: &str, info: &Info, modules: &[Module], programs: &[Program], mods: &[Mod]) -> std::io::Result<()> {
    let root = Path::new("/generated");
    let source = root.join("src");
    std::fs::create_dir_all(&source)?;
    std::fs::create_dir_all(root.join("mods"))?;
    // What the single crate of earlier versions wrote.
    let _ = std::fs::remove_dir_all(source.join("code"));
    let _ = std::fs::remove_file(source.join("mods.rs"));
    copy_folder(Path::new("/recomp/runtime"), &root.join("runtime"))?;

    let mut previous: Option<&str> = None;
    for (number, program) in programs.iter().enumerate() {
        // A program the player doesn't have has no code here, but the next
        // crate still depends on it.
        if program.absent {
            previous = Some(&program.slug);
            continue;
        }
        let folder = root.join("programs").join(&program.slug);
        std::fs::create_dir_all(folder.join("src/code"))?;
        let addresses: HashSet<u32> = program.modules.iter().flat_map(|&m| modules[m].functions.iter().copied()).collect();
        // A mod goes with each program whose functions it replaces, or with the
        // first one when it replaces none. One file can serve two versions of
        // a program this way: each program uses its own functions from it.
        let own: Vec<&Mod> = mods
            .iter()
            .filter(|m| if m.functions.is_empty() { number == 0 } else { m.functions.iter().any(|f| addresses.contains(f)) })
            .collect();
        let after = previous.map_or(String::new(), |slug| format!("{game}-code-{slug} = {{ path = \"../{slug}\" }}\n"));
        let cargo = format!("[package]\nname = \"{game}-code-{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nrecomp-runtime = {{ path = \"../../runtime\" }}\n{after}", program.slug);
        write_if_changed(&folder.join("Cargo.toml"), &cargo)?;
        write_if_changed(&folder.join("src/mods.rs"), &mods_module(&own))?;
        let mut code = String::from("#![allow(warnings)]\n\npub use crate::mods::*;\n");
        for index in 0..program.chunks.len() {
            let _ = writeln!(code, "mod chunk_{index:03};\npub use chunk_{index:03}::*;");
        }
        write_if_changed(&folder.join("src/code/mod.rs"), &code)?;
        for (index, chunk) in program.chunks.iter().enumerate() {
            write_if_changed(&folder.join(format!("src/code/chunk_{index:03}.rs")), chunk)?;
        }
        // A translation with fewer files than the one before leaves the last
        // ones behind: nothing uses them, and `regenerate.sh` would find them.
        for entry in std::fs::read_dir(folder.join("src/code"))?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let number = name.strip_prefix("chunk_").and_then(|rest| rest.strip_suffix(".rs")).and_then(|digits| digits.parse::<usize>().ok());
            if number.is_some_and(|number| number >= program.chunks.len()) {
                std::fs::remove_file(entry.path())?;
            }
        }
        let mut lib = String::from("//! Written by the recompiler: one program's translated code.\n#![allow(warnings)]\n\npub mod code;\npub mod mods;\n\nuse recomp_runtime::GuestFn;\n\npub static TABLE: &[(u32, GuestFn)] = &[\n");
        for function in program.modules.iter().flat_map(|&m| &modules[m].functions) {
            let _ = writeln!(lib, "    ({function:#x}, code::f_{function:08x}),");
        }
        lib.push_str("];\n");
        write_if_changed(&folder.join("src/lib.rs"), &lib)?;
        previous = Some(&program.slug);
    }
    for name in ["icon.ico", "icon.rgba", "icon.png"] {
        std::fs::copy(Path::new("/port").join(name), root.join(name))?;
    }
    write_if_changed(&root.join("build.rs"), BUILD_SCRIPT)?;

    let version = std::env::var("RECOMP_VERSION").ok().filter(|v| !v.trim().is_empty()).unwrap_or("0.1".into());
    let version = version.trim();
    write_if_changed(&root.join("icon.rc"), &resources(game, &info.title, version))?;
    write_if_changed(&root.join("VERSION"), &format!("{version}\n"))?;
    let semver = cargo_version(version);
    let program_crates: String = programs.iter().map(|p| format!("{game}-code-{0} = {{ path = \"programs/{0}\" }}\n", p.slug)).collect();
    let cargo = format!(
        "[package]\nname = \"{game}-rust\"\nversion = \"{semver}\"\nedition = \"2021\"\n\n[dependencies]\nrecomp-runtime = {{ path = \"runtime\" }}\n{program_crates}\n[profile.release]\nopt-level = 2\ncodegen-units = 256\ndebug = false\npanic = \"unwind\"\n\n[profile.release.package.recomp-runtime]\nopt-level = 3\n"
    );
    write_if_changed(&root.join("Cargo.toml"), &cargo)?;
    write_if_changed(&root.join(".gitignore"), &format!("target/\ndist/\n{game}-rust\ngame\n"))?;
    write_if_changed(&root.join("README.md"), &readme(game, info))?;

    let mut main = String::from("#![windows_subsystem = \"windows\"]\n\nuse recomp_runtime::{loader, GuestFn};\n\nstatic MODULES: &[loader::Module] = &[\n");
    for module in modules {
        let (code, pointers) = &module.fingerprint;
        let _ = writeln!(main, "    loader::Module {{ file: \"{}\", base: {:#x}, sha256: \"{}\", code: \"{code}\", pointers: \"{pointers}\", program: {}, name: {:?} }},", module.file, module.base, module.sha256, module.program, version_name(&module.file));
    }
    main.push_str("];\n\n/// Each program's functions, from its own crate.\nstatic TABLES: &[&[(u32, GuestFn)]] = &[\n");
    for program in programs {
        let _ = writeln!(main, "    {}_code_{}::TABLE,", game.replace('-', "_"), program.slug);
    }
    let _ = write!(
        main,
        "];\n\nstatic GAME: loader::Game = loader::Game {{\n    title: \"{}\",\n    version: include_str!(\"../VERSION\").trim_ascii(),\n    needs: \"{}\",\n    command: {:?},\n    switches: &[{}],\n    renderers: &[{}],\n    languages: &[{}],\n    mods: &[{}],\n    modules: MODULES,\n    tables: TABLES,\n    icon: include_bytes!(\"../icon.rgba\"),\n    music: &[{}],\n    registry: &[{}],\n    cd: {:?},\n    install: &[{}],\n    cd_tracks: &[{}],\n    normal_exits: &[{}],\n}};\n\nfn main() {{\n    loader::run(&GAME);\n}}\n",
        info.title, info.needs, info.command, switches(), choices("RECOMP_RENDERERS"), choices("RECOMP_LANGUAGES"), launcher_mods(mods), music(),
        registry(), std::env::var("RECOMP_CD").unwrap_or_default(), install(), cd_tracks(), normal_exits()
    );
    write_if_changed(&source.join("main.rs"), &main)
}

/// The name players know a program's version by, from `recompVersionNames`
/// in `port.json` (`RECOMP_VERSION_NAMES`, `FILE=NAME` entries separated by
/// semicolons), such as `XA_3DFX.EXE@1.1=English CD, version 1.1.0`. The
/// launcher shows it for the version it finds. Empty when none is given.
fn version_name(file: &str) -> String {
    let text = std::env::var("RECOMP_VERSION_NAMES").unwrap_or_default();
    text.split(';').filter_map(|entry| entry.split_once('=')).find(|(key, _)| key.trim() == file).map(|(_, name)| name.trim().to_string()).unwrap_or_default()
}

/// `RECOMP_INSTALL`, from `recompInstall` in `port.json`: the folders of the
/// disc that its installer copied into the game's folder, separated by
/// semicolons, as Rust strings.
fn install() -> String {
    let text = std::env::var("RECOMP_INSTALL").unwrap_or_default();
    text.split(';').map(str::trim).filter(|folder| !folder.is_empty()).map(|folder| format!("{folder:?}")).collect::<Vec<_>>().join(", ")
}

/// `RECOMP_NORMAL_EXITS`, from `recompNormalExits` in `port.json`: exit codes
/// besides 0 that the game gives when the player quits, separated by spaces
/// (Extreme Assault's German 1.0.1 program quits with 39). The runtime shows
/// no error message for them.
fn normal_exits() -> String {
    let text = std::env::var("RECOMP_NORMAL_EXITS").unwrap_or_default();
    text.split_whitespace().map(|code| code.parse::<i32>().unwrap_or_else(|_| panic!("recompNormalExits: {code} isn't a number")).to_string()).collect::<Vec<_>>().join(", ")
}

/// `RECOMP_CD_TRACKS`, from `recompCdTracks` in `port.json`: where each of
/// the CD's tracks starts, as minute:second:frame like a `.cue` sheet's
/// `INDEX 01`, then where the disc ends, separated by spaces. Written out as
/// sectors.
fn cd_tracks() -> String {
    let text = std::env::var("RECOMP_CD_TRACKS").unwrap_or_default();
    let sectors = text.split_whitespace().map(|place| {
        let parts: Vec<u32> = place.split(':').map(|part| part.parse().unwrap_or_else(|_| panic!("recompCdTracks: {place} isn't mm:ss:ff"))).collect();
        assert!(parts.len() == 3 && parts[1] < 60 && parts[2] < 75, "recompCdTracks: {place} isn't mm:ss:ff");
        (parts[0] * 60 + parts[1]) * 75 + parts[2]
    });
    let sectors: Vec<u32> = sectors.collect();
    assert!(sectors.windows(2).all(|pair| pair[0] < pair[1]), "recompCdTracks must rise");
    sectors.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
}

/// The Windows resources linked into the exe: the icon, and version information
/// (name, version, where it comes from), which Windows shows in the file's
/// Properties and which virus scanners look for. An exe without it looks anonymous.
fn resources(game: &str, title: &str, version: &str) -> String {
    let quote = |text: &str| text.replace('"', "\"\"");
    let numbers: Vec<u16> = version.split('-').next().unwrap_or("0").split('.').map(|n| n.parse().unwrap_or(0)).chain(std::iter::repeat(0)).take(4).collect();
    let numbers = numbers.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
    let repo = std::env::var("RECOMP_REPO").ok().map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    let company = repo.as_deref().and_then(|r| r.split('/').next()).unwrap_or("Rust recompilation");
    let comments = repo.as_deref().map_or(String::new(), |r| format!("\n      VALUE \"Comments\", \"https://github.com/{r}\""));
    let name = quote(&format!("{title} - Rust"));
    format!(
        r#"1 ICON "icon.ico"

1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "{company}"
      VALUE "FileDescription", "{name}"
      VALUE "ProductName", "{name}"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
      VALUE "InternalName", "{game}-rust"
      VALUE "OriginalFilename", "{game}-rust.exe"
      VALUE "LegalCopyright", "{legal}"{comments}
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        company = quote(company),
        version = quote(version),
        legal = quote(&format!("Port: see LICENSE. {title} belongs to its rights holders; no game data is included.")),
    )
}

/// Cargo wants three numbers, so `0.5-beta` becomes `0.5.0-beta`.
fn cargo_version(version: &str) -> String {
    let (numbers, label) = version.split_once('-').map_or((version, None), |(n, l)| (n, Some(l)));
    let mut parts: Vec<&str> = numbers.split('.').collect();
    parts.resize(3, "0");
    let numbers = parts[..3].join(".");
    label.map_or(numbers.clone(), |label| format!("{numbers}-{label}"))
}

/// The generated repo's README. The repo is public: it holds the translated
/// code, the runtime, the recompiler and the build, so anyone can build the
/// release themselves or regenerate the code from their own copy of the game.
fn readme(game: &str, info: &Info) -> String {
    let title = &info.title;
    let needs = &info.needs;
    // Hand-written sections about this game, such as its launcher's rows.
    let sections = std::fs::read_to_string("/generated/release/readme-sections.md").map(|text| format!("{}\n\n", text.trim_end())).unwrap_or_default();
    // `recompRepo` from `port.json`, such as `owner/name` on GitHub.
    let repo = std::env::var("RECOMP_REPO").ok().filter(|r| !r.trim().is_empty()).unwrap_or("<owner>/<repo>".into());
    let repo = repo.trim();
    format!(r#"# {title}, recompiled

A native Windows and Linux version of {title}, made by translating the game's original DOS programs statically into Rust, on a new runtime built on SDL3. The version is in `VERSION`, and releases are at https://github.com/{repo}/releases.

The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**No game data is included.** You need {needs}. The program reads the game's files from your copy when it starts, and checks every program file by SHA-256 before it runs.

{sections}## Why the source is here

So you don't have to trust a download. Everything that makes the release is in this repository:

- `programs/`: the game's code, translated to Rust by the recompiler, a folder for each program, and `src/`, which starts them. Don't edit them by hand: they're regenerated.
- `mods/`: hand-written Rust that replaces some of the game's functions (see below).
- `runtime/`: the hand-written runtime: the CPU state, the DOS functions the game calls, video, sound and input on SDL3, and the launcher.
- `recompiler/`: the static recompiler that wrote `programs/` and `src/`.
- `build/`, `build.sh`, `regenerate.sh`: the Docker build for the release, and the check that the code matches your game.
- `.github/workflows/build.yml`: GitHub builds the release from a tagged commit, with build provenance.
- `CHANGELOG.md`: what changed in each version, and `changes.sh`, which shows the full diff between two versions.

## Building

You need Docker, and nothing else.

    ./build.sh

This builds an image with pinned tools (Rust, MinGW, SDL3, appimagetool), then the Windows zip and the Linux AppImage, into `dist/`.

## Checking the code against your game

    ./regenerate.sh /path/to/your/game [/another/folder ...]

This builds the recompiler, runs it on your copy of the game with the settings in `recomp.json`, and compares the result with the rest of this repository. The game has a program for each of its versions, and you will have only some of them. The script finds each program by its SHA-256 in the folders you give it, subfolders included (the installed game, an unpacked disc, the files of a patch), checks every one it finds against its folder in `programs/`, and lists the others as not checked. No difference means the code of the programs you have is exactly what the recompiler makes from them.

## Checking a release

Release files built by GitHub carry a provenance attestation. With the GitHub CLI:

    gh attestation verify <file> --repo {repo}

It tells you which workflow run and which commit built the file.

## Comparing versions

Each version has a tag `v<version>`, such as `v0.5-beta`.

    ./changes.sh 0.5-beta 0.6-beta > changes.diff

This lists the changelog entries, the commits and the files that changed, then the diff of everything written by hand: the runtime, the mods, the recompiler and the build. The translated code in `programs/` is only summarised, with a line for each program, because a regeneration rewrites much of it. Add `--code` for its full diff.

## Mods

Each `.rs` file in `mods/` is hand-written Rust, and a `pub fn f_XXXXXXXX(cpu: &mut Cpu)` in one replaces the game's function at that address everywhere. The translated original stays callable as `o_XXXXXXXX`. Start a mod file with `use crate::code::*;` and `use recomp_runtime::Cpu;`. A line `//! launcher: LABEL` gives the mod an On/Off row in the launcher (`launcher-off:` for one that starts off, `launcher-advanced:` for one on the advanced page), and its functions then begin with `if !host::mod_enabled(cpu, "FILE") {{ return o_XXXXXXXX(cpu); }}`.

## Licence

The recompiler, the runtime, the mods and the build scripts are under the MIT licence in `LICENSE`.

MIDI music is played by [rustysynth](https://github.com/sinshu/rustysynth) (MIT) with the GeneralUser GS sound bank v2.0.3 by S. Christian Collins (https://www.schristiancollins.com), which is built into the program. Its licence is in `runtime/assets/GeneralUser-GS-LICENSE.txt`.

The launcher's text is drawn in two bitmap fonts that are built into the program: Unscii-16 by Viznut (https://github.com/viznut/unscii, public domain; see `host/assets/Unscii-LICENSE.txt`) and Spleen by Frederic Cambus (https://github.com/fcambus/spleen, BSD 2-Clause; its licence is in `host/assets/Spleen-LICENSE.txt`).

The code in `programs/` is translated from the program files of the original game, including the Watcom C runtime they come with. That code belongs to its rights holders, so no licence is granted for it here. This project isn't affiliated with or endorsed by them. Please buy the game.

Generated for `{game}` by the recompiler in `recompiler/`.
"#)
}

/// `recompSwitches` from `port.json`, as Rust: each is a command-line switch, the
/// guest address the runtime sets to 1 when the player gives it, and the label
/// the launcher shows, which follows the address. An address of `-` means the
/// game reads the switch itself: it goes on the game's command line (0 here).
fn switches() -> String {
    let text = std::env::var("RECOMP_SWITCHES").unwrap_or_default();
    let pairs = text.split(';').filter_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        let (address, label) = value.trim().split_once(' ').unwrap_or((value.trim(), name.trim()));
        let address = if address == "-" { 0 } else { u32::from_str_radix(address, 16).ok()? };
        Some(format!("(\"{}\", {address:#x}, \"{}\")", name.trim(), label.trim().replace('"', "'")))
    });
    pairs.collect::<Vec<_>>().join(", ")
}

/// `recompRenderers` or `recompLanguages` from `port.json`, as Rust: each entry is the game's
/// switch that picks a renderer or language, then the label the launcher shows, such as
/// `-3dfx Glide`. The first is the default. `RECOMP_RENDERERS` and `RECOMP_LANGUAGES` hold
/// them separated by semicolons.
fn choices(variable: &str) -> String {
    let text = std::env::var(variable).unwrap_or_default();
    let entries = text.split(';').filter(|entry| !entry.trim().is_empty()).map(|entry| {
        let (switch, label) = entry.trim().split_once(' ').unwrap_or((entry.trim(), entry.trim()));
        format!("(\"{}\", \"{}\")", switch.replace('"', ""), label.trim().replace('"', "'"))
    });
    entries.collect::<Vec<_>>().join(", ")
}

/// `recompRegistry` from `port.json`, as Rust: each entry is `KEY\NAME=TEXT`, a
/// registry string the game finds as if its installer had written it, such as
/// the folder it was installed to. `RECOMP_REGISTRY` holds them separated by
/// semicolons.
fn registry() -> String {
    let text = std::env::var("RECOMP_REGISTRY").unwrap_or_default();
    let entries = text.split(';').filter_map(|entry| {
        let (name, value) = entry.split_once('=')?;
        Some(format!("({:?}, {:?})", name.trim(), value))
    });
    entries.collect::<Vec<_>>().join(", ")
}

/// `recompMusic` from `port.json`, as Rust: each entry is a file prefix for CD
/// tracks, such as `music/Track`, optionally followed by `ADDRESS=VALUE`, the
/// guest value that must hold for it to be used. `RECOMP_MUSIC` holds them
/// separated by semicolons.
fn music() -> String {
    let text = std::env::var("RECOMP_MUSIC").unwrap_or_default();
    let entries = text.split(';').filter(|entry| !entry.trim().is_empty()).map(|entry| {
        let mut words = entry.split_whitespace();
        let prefix = words.next().unwrap_or_default();
        let (address, value) = words
            .next()
            .and_then(|condition| condition.split_once('='))
            .and_then(|(address, value)| Some((u32::from_str_radix(address, 16).ok()?, value.parse::<u32>().ok()?)))
            .unwrap_or((0, 0));
        format!("(\"{}\", {address:#x}, {value})", prefix.replace('"', ""))
    });
    entries.collect::<Vec<_>>().join(", ")
}

/// Hand-written Rust in the generated repo's `mods/` folder, which the
/// recompiler never writes. Each `.rs` file there becomes a module, and every
/// `pub fn f_XXXXXXXX` in one replaces the game's function at that address:
/// direct calls, jumps and the table for indirect calls all reach it, and the
/// translated original stays callable as `o_XXXXXXXX`. Returns the files and the
/// replaced addresses.
///
/// A file with a line `//! launcher: LABEL` gets an On/Off row in the launcher,
/// on by default, or off by default with `//! launcher-off: LABEL`. With
/// `//! launcher-advanced: LABEL` the row is on by default and sits on the
/// launcher's advanced page, for what most players should leave alone. Its
/// functions then check `host::mod_enabled(cpu, "FILE")` and hand over to the
/// original when the player turned it off. A file without one is always on.
fn find_mods(folder: &Path) -> Result<(Vec<Mod>, BTreeSet<u32>), String> {
    let mut files = Vec::new();
    let mut overrides = BTreeSet::new();
    let Ok(entries) = std::fs::read_dir(folder) else { return Ok((files, overrides)) };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(stem) = name.strip_suffix(".rs") else { continue };
        if stem == "mod" || !stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("mods/{name}: name a mod file in lower case letters, digits and _, not mod.rs"));
        }
        let text = std::fs::read_to_string(entry.path()).map_err(|error| format!("mods/{name}: {error}"))?;
        let mut launcher = None;
        let mut functions = Vec::new();
        for line in text.lines() {
            if let Some(label) = line.trim().strip_prefix("//! launcher:") {
                launcher = Some((label.trim().replace('"', "'"), true, false));
            } else if let Some(label) = line.trim().strip_prefix("//! launcher-off:") {
                launcher = Some((label.trim().replace('"', "'"), false, false));
            } else if let Some(label) = line.trim().strip_prefix("//! launcher-advanced:") {
                launcher = Some((label.trim().replace('"', "'"), true, true));
            }
            let Some(rest) = line.trim_start().strip_prefix("pub fn f_") else { continue };
            let Some(address) = rest.get(..8).and_then(|hex| u32::from_str_radix(hex, 16).ok()) else { continue };
            if !overrides.insert(address) {
                return Err(format!("mods/{name}: f_{address:08x} is replaced twice"));
            }
            functions.push(address);
        }
        files.push(Mod { file: stem.to_string(), launcher, functions });
    }
    files.sort_by(|a, b| a.file.cmp(&b.file));
    Ok((files, overrides))
}

/// A file in `mods/`, and its launcher row, if it has one: the label, the
/// default, and whether it's on the advanced page.
struct Mod {
    file: String,
    launcher: Option<(String, bool, bool)>,
    /// The game's functions it replaces.
    functions: Vec<u32>,
}

/// One program's generated code: its crate's name, its modules and its files.
struct Program {
    slug: String,
    modules: Vec<usize>,
    chunks: Vec<String>,
    /// The player doesn't have the file (`NAME|-=SHA256`): nothing is written.
    absent: bool,
}

/// The crate's name for a program file: `XA_3DFX.EXE@1.1` is `xa_3dfx_1_1`. A
/// file named twice, as two versions of one program, tells them apart by its tag.
fn program_slug(name: &str) -> String {
    let (path, tag) = name.split_once('@').unwrap_or((name, ""));
    let stem = path.rsplit('/').next().unwrap_or(path).split('.').next().unwrap_or(path).to_lowercase();
    let stem = if tag.is_empty() { stem } else { format!("{stem}_{tag}") };
    stem.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

/// A `loader::Module` line of the repository's `src/main.rs`.
struct Published {
    file: String,
    sha256: String,
    base: u32,
    /// Its fingerprint, empty in a repository written before there was one.
    code: String,
    pointers: String,
    program: bool,
}

/// What `src/main.rs` says about each file, for the ones the player doesn't have.
fn published_modules(text: &str) -> Vec<Published> {
    fn field<'a>(line: &'a str, key: &str, end: char) -> Option<&'a str> {
        let rest = &line[line.find(key)? + key.len()..];
        Some(rest[..rest.find(end)?].trim_matches('"'))
    }
    text.lines()
        .filter(|line| line.trim_start().starts_with("loader::Module {"))
        .filter_map(|line| {
            Some(Published {
                file: field(line, "file: ", ',')?.to_string(),
                sha256: field(line, "sha256: ", ',')?.to_string(),
                base: u32::from_str_radix(field(line, "base: 0x", ',')?, 16).ok()?,
                code: field(line, "code: ", ',').unwrap_or_default().to_string(),
                pointers: field(line, "pointers: ", ',').unwrap_or_default().to_string(),
                program: field(line, "program: ", ',')? == "true",
            })
        })
        .collect()
}

/// The mods the launcher offers, as Rust: file name, label, whether it starts
/// on, and whether its row is on the advanced page.
fn launcher_mods(mods: &[Mod]) -> String {
    let rows = mods.iter().filter_map(|m| m.launcher.as_ref().map(|(label, on, advanced)| format!("(\"{}\", \"{label}\", {on}, {advanced})", m.file)));
    rows.collect::<Vec<_>>().join(", ")
}

/// A program crate's `src/mods.rs`, which pulls in its mod files from the
/// repo's `mods/`, three folders up.
fn mods_module(mods: &[&Mod]) -> String {
    let mut text = String::from("//! Written by the recompiler: the hand-written files in `mods/` for this program.\n#![allow(warnings)]\n\n");
    for file in mods.iter().map(|m| &m.file) {
        let _ = writeln!(text, "#[path = \"../../../mods/{file}.rs\"]\npub mod {file};\npub use {file}::*;");
    }
    text
}

fn hex_bytes(text: &str) -> Option<Vec<u8>> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok()).collect()
}

/// Fixes a bug in the code that's translated, from `recompPatches` in `port.json`.
/// Each is "file address old-bytes new-bytes", and `RECOMP_PATCHES` holds them
/// separated by semicolons. The game's own files aren't changed.
fn apply_patches(name: &str, image: &mut pe::Image) -> Result<(), String> {
    let patches = std::env::var("RECOMP_PATCHES").unwrap_or_default();
    for patch in patches.split(';').filter(|patch| !patch.trim().is_empty()) {
        let parts: Vec<&str> = patch.split_whitespace().collect();
        let [file, address, old, new] = parts[..] else { return Err(format!("can't read the patch {patch}")) };
        if !file.eq_ignore_ascii_case(name) {
            continue;
        }
        let at = u32::from_str_radix(address, 16).map_err(|_| format!("bad address in {patch}"))?;
        let (old, new) = hex_bytes(old).zip(hex_bytes(new)).ok_or(format!("bad bytes in {patch}"))?;
        if old.len() != new.len() {
            return Err(format!("the patch at {address} changes the code's length"));
        }
        let start = (at - image.base) as usize;
        if image.memory.get(start..start + old.len()) != Some(&old[..]) {
            return Err(format!("the code at {address} isn't what the patch expects"));
        }
        image.memory[start..start + new.len()].copy_from_slice(&new);
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let game = arguments.next().unwrap_or_default();
    let info = Info { title: arguments.next().unwrap_or_default(), needs: arguments.next().unwrap_or_default(), command: arguments.next().unwrap_or_default() };
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for argument in arguments {
        let (path, expected) = argument.rsplit_once('=').unwrap_or((&argument, ""));
        // `NAME|PATH` reads the file from PATH and names it NAME, its place in
        // the player's game folder, for a program kept elsewhere here.
        let (name, path) = match path.split_once('|') {
            Some((name, path)) => (name.to_string(), path),
            None => (path.strip_prefix("/game/").unwrap_or(path).to_string(), path),
        };
        if path == "-" {
            files.push((name, expected.to_string(), None));
            continue;
        }
        match check_file(path, expected) {
            Ok(file) => files.push((name, expected.to_string(), Some(file))),
            Err(problem) => problems.push(format!("  {name} {problem}")),
        }
    }
    if !problems.is_empty() {
        eprintln!("Can't recompile {game}, because these files don't match the build it was made for:");
        eprintln!("{}", problems.join("\n"));
        eprintln!("\nUse the unmodified files from the release named in the port's README.");
        return ExitCode::FAILURE;
    }

    let (mods, overrides) = match find_mods(Path::new("/generated/mods")) {
        Ok(found) => found,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::FAILURE;
        }
    };
    // Callbacks from a timer came on another thread, which loops must make up for.
    let timers = files.iter().filter_map(|(_, _, file)| pe::Image::parse(file.as_ref()?)).any(|image| image.imports.iter().any(|import| import.name.as_deref() == Some("timeSetEvent")));
    lift::POLLS.store(timers, std::sync::atomic::Ordering::Relaxed);
    let mut stats = lift::Stats::default();
    let mut modules = Vec::new();
    let mut programs: Vec<Program> = Vec::new();
    let mut dos_programs = 0;
    let absent_files = files.iter().any(|(_, _, file)| file.is_none());
    // Where the repository says each file is, for the ones the player lacks.
    let published = if absent_files { published_modules(&std::fs::read_to_string("/src/src/main.rs").unwrap_or_default()) } else { Vec::new() };
    for (index, (name, sha256, file)) in files.iter().enumerate() {
        let Some(file) = file else {
            let Some(entry) = published.iter().find(|entry| entry.file == *name && entry.sha256 == *sha256) else {
                eprintln!("{name} isn't in src/main.rs of this repository, so it can't be left out of the check");
                return ExitCode::FAILURE;
            };
            // The base a present file would get: DOS programs count up from
            // the first, whether or not they're here.
            let base = if entry.program && (le::LOAD_BASE..FIRST_DLL_BASE).contains(&entry.base) {
                dos_programs += 1;
                le::LOAD_BASE + (dos_programs - 1) * DOS_SPACING
            } else {
                entry.base
            };
            if entry.program || programs.is_empty() {
                programs.push(Program { slug: program_slug(name), modules: Vec::new(), chunks: Vec::new(), absent: true });
            }
            programs.last_mut().unwrap().modules.push(modules.len());
            let fingerprint = (entry.code.clone(), entry.pointers.clone());
            modules.push(Module { file: name.clone(), base, sha256: sha256.clone(), fingerprint, functions: Vec::new(), program: entry.program });
            println!("{name}: not checked, there is no such file in the folders given");
            continue;
        };
        let Some(mut image) = pe::Image::parse_any(file) else {
            eprintln!("{name}: neither a 32-bit Windows program nor a DOS/4GW one");
            return ExitCode::FAILURE;
        };
        // A Windows program stays where it is, because it has no relocations.
        // DOS programs all load at the same place, so each one after the
        // first moves up, to keep their code addresses apart in the table.
        let base = if image.is_dll {
            FIRST_DLL_BASE + index as u32 * DLL_SPACING
        } else if image.is_dos() {
            dos_programs += 1;
            le::LOAD_BASE + (dos_programs - 1) * DOS_SPACING
        } else {
            image.base
        };
        image.rebase(base);
        // Of the file as the player has it, before any patch.
        let fingerprint = image.fingerprint();
        if let Err(problem) = apply_patches(name, &mut image) {
            eprintln!("{name}: {problem}");
            return ExitCode::FAILURE;
        }
        lift::SEGMENTS.store(image.is_dos(), std::sync::atomic::Ordering::Relaxed);
        // A DOS program's timer and keyboard handlers run at safe points in
        // its loops, as Windows timer callbacks do.
        lift::POLLS.store(timers || image.is_dos(), std::sync::atomic::Ordering::Relaxed);
        let report = discover::discover(&image);
        print_report(name, &image, &report);
        let all: HashSet<u32> = report.functions.iter().copied().collect();
        let functions: Vec<u32> = report.functions.iter().chain(&report.entries).copied().collect();
        // A program starts a crate of its own, and its DLLs go in with it.
        if !image.is_dll || programs.is_empty() {
            programs.push(Program { slug: program_slug(name), modules: Vec::new(), chunks: Vec::new(), absent: false });
        }
        let program = programs.last_mut().unwrap();
        // Functions that share code are translated together, once (see
        // `lift::regions`). A file holds about FUNCTIONS_PER_FILE functions.
        let regions = lift::regions(&functions, &report, &all, &overrides);
        let shared: Vec<&Vec<u32>> = regions.iter().filter(|r| r.len() > 1).collect();
        println!(
            "{name}: {} regions, {} of them shared by {} functions, the largest by {}",
            regions.len(),
            shared.len(),
            shared.iter().map(|r| r.len()).sum::<usize>(),
            shared.iter().map(|r| r.len()).max().unwrap_or(0)
        );
        let header = "#![allow(warnings)]\nuse recomp_runtime::Cpu;\nuse super::*;\n\n";
        let mut text = String::from(header);
        let mut in_file = 0;
        for region in &regions {
            if region.len() == 1 {
                text.push_str(&lift::lift_function(region[0], &report, &all, overrides.contains(&region[0]), &mut stats));
            } else {
                text.push_str(&lift::lift_region(region, &report, &all, &mut stats));
            }
            in_file += region.len();
            if in_file >= FUNCTIONS_PER_FILE {
                program.chunks.push(std::mem::replace(&mut text, String::from(header)));
                in_file = 0;
            }
        }
        if in_file > 0 {
            program.chunks.push(text);
        }
        program.modules.push(modules.len());
        modules.push(Module { file: name.clone(), base, sha256: sha256.clone(), fingerprint, functions, program: !image.is_dll });
    }
    let known: HashSet<u32> = modules.iter().flat_map(|m| m.functions.iter().copied()).collect();
    let unknown: Vec<String> = overrides.iter().filter(|a| !known.contains(a)).map(|a| format!("f_{a:08x}")).collect();
    // A mod may replace a function of a program that isn't here.
    if !unknown.is_empty() && !absent_files {
        eprintln!("mods/ replaces {}, which no file has as a function", unknown.join(", "));
        return ExitCode::FAILURE;
    }
    if !overrides.is_empty() {
        println!("== mods replace {} functions", overrides.len());
    }

    let missing: Vec<String> = stats.missing.iter().map(|(name, count)| format!("{name}: {count}")).collect();
    let _ = std::fs::write("/out/untranslated.txt", missing.join("\n"));
    // For `regenerate.sh`: which programs were translated and which only named.
    let list: String = programs.iter().map(|p| format!("{} {}\n", p.slug, if p.absent { "absent" } else { "present" })).collect();
    let _ = std::fs::write("/out/programs.txt", list);
    if let Err(error) = write_crate(&game, &info, &modules, &programs, &mods) {
        eprintln!("Couldn't write the generated crate: {error}");
        return ExitCode::FAILURE;
    }
    println!("== wrote {} source files for {} programs", programs.iter().map(|p| p.chunks.len()).sum::<usize>(), programs.len());
    ExitCode::SUCCESS
}

fn print_report(name: &str, image: &pe::Image, report: &discover::Report) {
    let covered: usize = report.instructions.values().map(|i| i.len()).sum();
    let percent = covered as f64 * 100.0 / image.code_bytes() as f64;
    println!(
        "{name}: {percent:.1}% of code, {} instructions, {} functions ({} unreached), {} jump tables, {} unresolved jumps, {} false starts",
        report.instructions.len(),
        report.functions.len(),
        report.unreached,
        report.jump_tables.len(),
        report.unresolved_jumps.len(),
        report.invalid.len()
    );
}

