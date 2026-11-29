//! GUI-free core of note-writer. Nothing here depends on GPUI, so it is
//! tested with plain `cargo test -p note-core`.

pub mod blocks;
pub mod fsio;
pub mod keymap;
pub mod paste;
pub mod paths;
pub mod preserve;
pub mod session;
pub mod settings;
