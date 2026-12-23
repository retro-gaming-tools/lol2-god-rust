//! Written by the recompiler: the hand-written files in `mods/` for this program.
#![allow(warnings)]

#[path = "../../../mods/edges.rs"]
pub mod edges;
pub use edges::*;
#[path = "../../../mods/glide.rs"]
pub mod glide;
pub use glide::*;
#[path = "../../../mods/player_view.rs"]
pub mod player_view;
pub use player_view::*;
#[path = "../../../mods/sound.rs"]
pub mod sound;
pub use sound::*;
#[path = "../../../mods/stick_look.rs"]
pub mod stick_look;
pub use stick_look::*;
#[path = "../../../mods/typing.rs"]
pub mod typing;
pub use typing::*;
#[path = "../../../mods/widescreen.rs"]
pub mod widescreen;
pub use widescreen::*;
