//! What a player sees around a recompiled game, in one copy for every runtime
//! (user, 2026-12-11, after 2026-11-21: "shouldn't this be a basic launcher
//! functionality?"). Plan and what is still in each runtime's own `launcher.rs`:
//! `docs/runtime-layers-plan.md`.
//!
//! Standard library only. Nothing here knows the guest's CPU, SDL's functions
//! or a game: a runtime passes in what it knows (the title, a folder) and logs
//! what a function returns for it to log. `platform` only names SDL's library
//! files, for the runtime to open.

pub mod file_dates;
pub mod folder_names;
pub mod font;
mod font_data;
pub mod platform;
pub mod screen;
pub mod settings;
pub mod sound;
pub mod tabs;
