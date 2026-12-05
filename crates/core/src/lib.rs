//! GUI-free core of Washi. Nothing here depends on GPUI, so it is
//! tested with plain `cargo test -p note-core`.

pub mod alert;
pub mod blocks;
pub mod emoji;
pub mod filekind;
pub mod fsio;
pub mod html;
pub mod keymap;
pub mod links;
pub mod merge;
pub mod paste;
pub mod paths;
pub mod preserve;
pub mod scripts;
pub mod search;
pub mod session;
pub mod settings;
pub mod stats;
