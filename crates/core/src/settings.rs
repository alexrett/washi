//! User settings, stored as `settings.json` next to the session.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::fsio::write_atomic;

/// `theme` values besides custom theme names.
pub const THEME_SYSTEM: &str = "system";
pub const THEME_LIGHT: &str = "light";
pub const THEME_DARK: &str = "dark";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// "system", "light", "dark" or the name of a theme from the themes folder.
    pub theme: String,
    /// Text font family; `None` is the system font.
    pub font_family: Option<String>,
    /// Font for code; `None` is the system monospace font.
    pub mono_font_family: Option<String>,
    /// Text size in points at 100 % zoom.
    pub font_size: f32,
    /// Width of the text column in em.
    pub content_width: f32,
    /// UI language code (see `l10n::LANGUAGES`); `None` follows the system.
    pub language: Option<String>,
    /// The assistant to use (`ai::Provider::id`); `None` picks the first found.
    pub ai_provider: Option<String>,
    /// A model per assistant kind ("claude", "codex", …); missing = the CLI's default.
    pub ai_models: std::collections::BTreeMap<String, String>,
    /// Offer to make Washi the default app for Markdown files; "Not Now"
    /// turns it off (Settings still has the button).
    pub offer_default_app: bool,
    /// How slides look unless the document says otherwise.
    pub slides: SlideSettings,
    /// Typing `(`, `[`, `{` or a quote adds its closing half.
    pub auto_pair: bool,
    /// `--` becomes —, `...` becomes …, and quotes curl.
    pub smart_punctuation: bool,
    /// The quotes smart punctuation types: "auto" (by language), "curly"
    /// (“ ”), "guillemets" (« »), "low" („ “) or "straight" (" ").
    pub quotes: String,
    /// `:smile:` becomes 😄, and typing `:sm` offers emoji.
    pub emoji_shortcodes: bool,
    /// Misspelled words underlined (the system's dictionaries).
    pub spell_check: bool,
    /// Line numbers beside code blocks.
    pub code_line_numbers: bool,
    /// `^x^` is superscript.
    pub superscript: bool,
    /// `~x~` is subscript (GitHub reads it as strikethrough, so off unless
    /// asked for).
    pub subscript: bool,
}

/// The opening and closing quote marks for `style`; `language` decides
/// "auto". `None`: straight quotes.
pub fn quote_marks(style: &str, language: &str) -> Option<(char, char)> {
    let style = if style == "auto" {
        let lang = language.split(['-', '_']).next().unwrap_or_default();
        match lang {
            "ru" | "uk" | "fr" | "es" | "it" | "pt" | "ca" | "el" | "nb" | "be" | "kk" | "ar" | "fa" | "vi" => "guillemets",
            "de" | "cs" | "sk" | "pl" | "ro" | "hr" | "hu" | "da" | "bg" | "lt" | "nl_be" => "low",
            _ => "curly",
        }
    } else {
        style
    };
    match style {
        "guillemets" => Some(('«', '»')),
        "low" => Some(('„', '“')),
        "straight" => None,
        _ => Some(('“', '”')),
    }
}

/// Defaults for slides; a deck's own directives win.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SlideSettings {
    /// "default", "gaia" or "uncover" (Marp's themes).
    pub theme: String,
    /// Dark slides (`invert` then makes a slide light).
    pub dark: bool,
    /// "16:9" or "4:3".
    pub size: String,
    /// Slide numbers.
    pub paginate: bool,
    /// Text on top of every slide; `{title}` is the document's name.
    pub header: String,
    /// Text at the bottom of every slide; `{title}` as in the header.
    pub footer: String,
    /// Slide font; `None` is the document font.
    pub font_family: Option<String>,
}

impl Default for SlideSettings {
    fn default() -> Self {
        Self {
            theme: "default".into(),
            dark: false,
            size: "16:9".into(),
            paginate: true,
            header: String::new(),
            footer: String::new(),
            font_family: None,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: THEME_SYSTEM.into(),
            font_family: None,
            mono_font_family: None,
            font_size: 16.0,
            content_width: 48.0,
            language: None,
            ai_provider: None,
            ai_models: Default::default(),
            offer_default_app: true,
            slides: SlideSettings::default(),
            auto_pair: true,
            smart_punctuation: true,
            quotes: "auto".into(),
            emoji_shortcodes: true,
            spell_check: true,
            code_line_numbers: false,
            superscript: true,
            subscript: false,
        }
    }
}

impl Settings {
    pub const FONT_SIZE_RANGE: (f32, f32) = (10.0, 32.0);
    pub const WIDTH_RANGE: (f32, f32) = (30.0, 120.0);

    /// `~/Library/Application Support/<app_id>/settings.json` on macOS.
    pub fn default_path(app_id: &str) -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join(app_id)
            .join("settings.json")
    }

    /// Read settings; a missing or broken file gives the defaults (a broken
    /// one is kept aside as `settings.json.bad`).
    pub fn load(path: &Path) -> Self {
        match std::fs::read(path) {
            Ok(bytes) => match serde_json::from_slice::<Settings>(&bytes) {
                Ok(settings) => settings.clamped(),
                Err(_) => {
                    let _ = std::fs::rename(path, path.with_extension("json.bad"));
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        write_atomic(path, &json)
    }

    /// Values forced into their sane ranges.
    pub fn clamped(mut self) -> Self {
        let (lo, hi) = Self::FONT_SIZE_RANGE;
        self.font_size = if self.font_size.is_finite() { self.font_size.clamp(lo, hi) } else { 16.0 };
        let (lo, hi) = Self::WIDTH_RANGE;
        self.content_width = if self.content_width.is_finite() { self.content_width.clamp(lo, hi) } else { 48.0 };
        if self.theme.trim().is_empty() {
            self.theme = THEME_SYSTEM.into();
        }
        self.font_family = self.font_family.filter(|f| !f.trim().is_empty());
        self.mono_font_family = self.mono_font_family.filter(|f| !f.trim().is_empty());
        self.slides.font_family = self.slides.font_family.filter(|f| !f.trim().is_empty());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_defaults() {
        let dir = std::env::temp_dir().join(format!("nw-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert_eq!(Settings::load(&path), Settings::default());
        let s = Settings {
            theme: "Solarized".into(),
            font_family: Some("Georgia".into()),
            font_size: 18.0,
            ..Default::default()
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        // Unknown and missing fields are fine; bad values are clamped.
        std::fs::write(&path, br#"{"font_size": 400, "extra": 1}"#).unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded.font_size, 32.0);
        assert_eq!(loaded.theme, THEME_SYSTEM);
        std::fs::write(&path, b"nonsense").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        assert!(dir.join("settings.json.bad").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
