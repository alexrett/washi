//! Washi's own themes: warm paper (light) and warm graphite (dark).

use std::rc::Rc;

use gpui_kit::component::{ThemeConfig, ThemeSet};

pub const LIGHT_THEME: &str = "Washi Light";
pub const DARK_THEME: &str = "Washi Dark";

const BUILTIN_THEMES: &str = include_str!("../../../assets/themes/washi.json");

/// The light and dark theme, in that order.
pub fn builtin() -> Option<(Rc<ThemeConfig>, Rc<ThemeConfig>)> {
    let set = match serde_json::from_str::<ThemeSet>(BUILTIN_THEMES) {
        Ok(set) => set,
        Err(e) => {
            eprintln!("washi: built-in themes: {e}");
            return None;
        }
    };
    let mut themes = set.themes.into_iter().map(Rc::new);
    let (a, b) = (themes.next()?, themes.next()?);
    Some(if a.mode.is_dark() { (b, a) } else { (a, b) })
}
