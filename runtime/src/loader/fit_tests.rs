//! Which other releases of a program the translated code fits (a made-up
//! program, no game data). From Z's runtime (2026-12-05).

use super::{best_fitting, fit, Fit, Module};
use crate::pe::Image;
use sha2::{Digest, Sha256};

const BASE: u32 = 0x40_0000;
/// Where the file holds its code and data; in memory they're at 0x401000 and
/// 0x402000.
const CODE: usize = 0x400;
const DATA: usize = 0x600;
const FUNCTION: u32 = BASE + 0x1000;

fn put(file: &mut [u8], at: usize, value: u32) {
    file[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// A Windows program without relocations, with a pointer to its code and a
/// text in its data.
fn program() -> Vec<u8> {
    let mut file = vec![0u8; 0x800];
    file[..2].copy_from_slice(b"MZ");
    put(&mut file, 0x3c, 0x40);
    file[0x40..0x44].copy_from_slice(b"PE\0\0");
    put(&mut file, 0x44, 0x14c | 2 << 16);
    put(&mut file, 0x54, 224 | 0x102 << 16);
    let optional = 0x58;
    put(&mut file, optional + 16, 0x1000);
    put(&mut file, optional + 28, BASE);
    put(&mut file, optional + 56, 0x3000);
    put(&mut file, optional + 60, 0x400);
    for (index, (rva, at, flags)) in [(0x1000, CODE, 0x6000_0020), (0x2000, DATA, 0xc000_0040)].into_iter().enumerate() {
        let section = optional + 224 + index * 40;
        put(&mut file, section + 8, 0x200);
        put(&mut file, section + 12, rva);
        put(&mut file, section + 16, 0x200);
        put(&mut file, section + 20, at as u32);
        put(&mut file, section + 36, flags);
    }
    file[CODE] = 0xc3;
    put(&mut file, DATA + 8, FUNCTION);
    file[DATA + 0x20..DATA + 0x27].copy_from_slice(b"Welcome");
    file
}

fn hash(file: &[u8]) -> String {
    Sha256::digest(file).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn leaked(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The module the recompiler would write for this file.
fn translated(file: &[u8]) -> Module {
    let (code, pointers) = Image::parse_any(file).unwrap().fingerprint();
    Module { file: "GAME.EXE", base: BASE, sha256: leaked(hash(file)), code: leaked(code), pointers: leaked(pointers), program: true, name: "" }
}

/// The verdict on the program after a change.
fn changed(change: impl FnOnce(&mut Vec<u8>)) -> Fit {
    let module = translated(&program());
    let mut other = program();
    change(&mut other);
    fit(&module, &other, &hash(&other))
}

#[test]
fn the_translated_release_is_supported_and_a_translation_untested() {
    assert_eq!(changed(|_| {}), Fit::Supported);
    // Another text, another build time in the header.
    assert_eq!(changed(|file| file[DATA + 0x20..DATA + 0x27].copy_from_slice(b"Bonjour")), Fit::Untested);
    assert_eq!(changed(|file| put(file, 0x48, 12345)), Fit::Untested);
}

#[test]
fn other_code_doesnt_fit() {
    assert_eq!(changed(|file| file[CODE + 1] = 0x90), Fit::Different("its code differs"));
}

#[test]
fn data_naming_other_places_in_the_code_doesnt_fit() {
    let different = Fit::Different("its data names other places in the code");
    assert_eq!(changed(|file| put(file, DATA + 8, FUNCTION + 4)), different);
    assert_eq!(changed(|file| put(file, DATA + 8, 0)), different);
    // At any byte, as the recompiler looks for them.
    assert_eq!(changed(|file| put(file, DATA + 0x41, FUNCTION)), different);
}

#[test]
fn a_program_that_names_its_pointers_is_judged_by_them() {
    // As a DOS program's fixups do: only those places count.
    let judged = |file: &[u8]| {
        let mut image = Image::parse_any(file).unwrap();
        image.relocated = vec![BASE + 0x2008];
        image.fingerprint()
    };
    let mut other = program();
    put(&mut other, DATA + 0x40, FUNCTION);
    assert_eq!(judged(&other), judged(&program()));
    put(&mut other, DATA + 8, FUNCTION + 4);
    assert_ne!(judged(&other), judged(&program()));
}

#[test]
fn a_broken_file_doesnt_fit() {
    let unread = Fit::Different("not a program this can read");
    assert_eq!(changed(|file| file.truncate(0x500)), unread);
    assert_eq!(changed(|file| file.truncate(1)), unread);
    assert_eq!(changed(|file| file.fill(0)), unread);
}

#[test]
fn a_port_without_a_fingerprint_takes_only_its_own_release() {
    let file = program();
    let module = Module { code: "", pointers: "", ..translated(&file) };
    assert_eq!(fit(&module, &file, &hash(&file)), Fit::Supported);
    let mut other = program();
    put(&mut other, 0x48, 12345);
    assert_eq!(fit(&module, &other, &hash(&other)), Fit::Different("the port has no fingerprint of its code"));
}

#[test]
fn a_supported_program_counts_before_an_untested_one() {
    // Two versions of one program, as XA.EXE and XA.EXE@1.1.
    let modules: &'static [Module] = Box::leak(Box::new([translated(&program()), Module { file: "GAME.EXE@1.1", ..translated(&program()) }]));
    let programs = || vec![&modules[0..1], &modules[1..2]];
    let verdicts = |first: Fit, second: Fit| move |module: &Module| if module.file == "GAME.EXE" { first } else { second };
    let files = |found: Vec<&'static [Module]>| found.iter().map(|program| program[0].file).collect::<Vec<_>>();
    assert_eq!(files(best_fitting(programs(), verdicts(Fit::Untested, Fit::Supported))), ["GAME.EXE@1.1"]);
    assert_eq!(files(best_fitting(programs(), verdicts(Fit::Untested, Fit::Different("no")))), ["GAME.EXE"]);
    assert_eq!(files(best_fitting(programs(), verdicts(Fit::Untested, Fit::Untested))), ["GAME.EXE", "GAME.EXE@1.1"]);
    assert!(best_fitting(programs(), verdicts(Fit::Different("no"), Fit::Different("no"))).is_empty());
}
