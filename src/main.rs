#![windows_subsystem = "windows"]

use recomp_runtime::{loader, GuestFn};

static MODULES: &[loader::Module] = &[
    loader::Module { file: "LOLG.DAT", base: 0x1000000, sha256: "b27a35341c6e877e40b1540b6482748e7a750c605fefe6452431b18a5d766775", code: "6a233b8d9075fec0147b2c1cb181ea394ae4d5122e18f942ea4f145984556511", pointers: "2b396df42aa36210d5f9bc7db3a3d85fae7ff23f083d48a03aec46427dd9cb98", program: true, name: "GOG release, patch 1.30 (English)" },
];

/// Each program's functions, from its own crate.
static TABLES: &[&[(u32, GuestFn)]] = &[
    lol2_code_lolg::TABLE,
];

static GAME: loader::Game = loader::Game {
    title: "Lands of Lore II",
    version: include_str!("../VERSION").trim_ascii(),
    needs: "Lands of Lore II: Guardians of Destiny, the GOG release (English, DOS version 1.30) or the four original CDs with patch 1.30 (English, French or German)",
    command: "LOLG.DAT -CD .",
    switches: &[],
    renderers: &[],
    languages: &[],
    mods: &[],
    modules: MODULES,
    tables: TABLES,
    icon: include_bytes!("../icon.rgba"),
    music: &[],
    registry: &[],
    cd: "",
    install: &[],
    cd_tracks: &[],
    normal_exits: &[],
};

fn main() {
    loader::run(&GAME);
}
