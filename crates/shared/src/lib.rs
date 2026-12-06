//! GPUI pieces shared by Washi for the desktop (`crates/app`) and for
//! phones (`crates/mobile`): where images come from, the HTTP client for web
//! images, completion of wiki links and emoji, the code language picker,
//! link and picture Markdown, Washi's own light and dark themes, and git
//! sync with signing in to GitHub.

pub mod code_lang;
pub mod complete;
pub mod direction;
pub mod git;
pub mod http;
pub mod images;
pub mod markup;
pub mod themes;
