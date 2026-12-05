//! GPUI pieces shared by Washi for Mac (`crates/app`) and for iPhone
//! (`crates/mobile`): where images come from, the HTTP client for web
//! images, completion of wiki links and emoji, the code language picker,
//! link and picture Markdown, and Washi's own light and dark themes.

pub mod code_lang;
pub mod complete;
pub mod direction;
pub mod http;
pub mod images;
pub mod markup;
pub mod themes;
