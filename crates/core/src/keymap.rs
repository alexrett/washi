//! User shortcut overrides, stored as `keymap.json`:
//!
//! ```json
//! {
//!   "washi::ToggleSidebar": "cmd-shift-l",
//!   "washi::ToggleTheme": null,
//!   "washi::Save": ["cmd-s", "f2"]
//! }
//! ```
//!
//! A string or a list replaces every default shortcut of that action;
//! `null` removes them. Actions not listed keep their defaults. Keystrokes
//! use GPUI's syntax (`cmd-shift-s`, `alt-up`, `f9`).

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::fsio::write_atomic;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Binding {
    One(String),
    Many(Vec<String>),
}

impl Binding {
    pub fn keystrokes(&self) -> Vec<String> {
        match self {
            Binding::One(k) => vec![k.clone()],
            Binding::Many(ks) => ks.clone(),
        }
    }
}

/// Action name → its shortcuts (`None`: no shortcut).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Overrides(pub BTreeMap<String, Option<Binding>>);

impl Overrides {
    /// Read the file; a missing file is no overrides, a broken one is kept
    /// aside as `keymap.json.bad` and ignored.
    pub fn load(path: &Path) -> Self {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice::<Self>(&bytes)
                .map(Self::renamed)
                .unwrap_or_else(|_| {
                    let _ = std::fs::rename(path, path.with_extension("json.bad"));
                    Self::default()
                }),
            Err(_) => Self::default(),
        }
    }

    /// Actions were `note_writer::…` before the app became Washi.
    fn renamed(self) -> Self {
        Self(
            self.0
                .into_iter()
                .map(|(name, binding)| match name.strip_prefix("note_writer::") {
                    Some(rest) => (format!("washi::{rest}"), binding),
                    None => (name, binding),
                })
                .collect(),
        )
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        write_atomic(path, &json)
    }

    /// The overriding shortcuts of `action`: `None` if not overridden,
    /// `Some(vec![])` if unbound.
    pub fn get(&self, action: &str) -> Option<Vec<String>> {
        self.0
            .get(action)
            .map(|b| b.as_ref().map(Binding::keystrokes).unwrap_or_default())
    }

    pub fn set(&mut self, action: &str, keystrokes: Vec<String>) {
        let binding = match keystrokes.len() {
            0 => None,
            1 => Some(Binding::One(keystrokes[0].clone())),
            _ => Some(Binding::Many(keystrokes)),
        };
        self.0.insert(action.to_string(), binding);
    }

    pub fn reset(&mut self, action: &str) {
        self.0.remove(action);
    }
}

/// Keystrokes bound to more than one of the given actions:
/// keystroke → the actions sharing it.
pub fn conflicts<'a>(
    bindings: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> HashMap<String, Vec<String>> {
    let mut by_key: HashMap<String, Vec<String>> = HashMap::new();
    for (action, key) in bindings {
        let actions = by_key.entry(normalize(key)).or_default();
        if !actions.iter().any(|a| a == action) {
            actions.push(action.to_string());
        }
    }
    by_key.retain(|_, actions| actions.len() > 1);
    by_key
}

/// Canonical modifier order, so `shift-cmd-s` equals `cmd-shift-s`.
pub fn normalize(keystroke: &str) -> String {
    keystroke
        .split_whitespace()
        .map(|chord| {
            let parts: Vec<&str> = chord.split('-').collect();
            // A trailing "-" key ("cmd--") leaves an empty last part.
            let (mods, key) = match parts.as_slice() {
                [mods @ .., "", ""] => (mods, "-"),
                [mods @ .., key] => (mods, *key),
                [] => (&[][..], ""),
            };
            let order = ["ctrl", "alt", "shift", "cmd", "fn"];
            let mut sorted: Vec<&str> = order.iter().copied().filter(|m| mods.contains(m)).collect();
            sorted.push(key);
            sorted.join("-")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A keystroke the way macOS menus show it: `cmd-shift-s` → `⇧⌘S`.
pub fn pretty(keystroke: &str) -> String {
    normalize(keystroke)
        .split(' ')
        .map(|chord| {
            let mut out = String::new();
            let parts: Vec<&str> = chord.split('-').collect();
            let (mods, key) = match parts.as_slice() {
                [mods @ .., "", ""] => (mods.to_vec(), "-"),
                [mods @ .., key] => (mods.to_vec(), *key),
                [] => (vec![], ""),
            };
            for m in mods {
                out.push_str(match m {
                    "ctrl" => "⌃",
                    "alt" => "⌥",
                    "shift" => "⇧",
                    "cmd" => "⌘",
                    "fn" => "fn ",
                    _ => "",
                });
            }
            out.push_str(&match key {
                "enter" => "↩".to_string(),
                "backspace" => "⌫".to_string(),
                "delete" => "⌦".to_string(),
                "escape" => "⎋".to_string(),
                "tab" => "⇥".to_string(),
                "space" => "Space".to_string(),
                "up" => "↑".to_string(),
                "down" => "↓".to_string(),
                "left" => "←".to_string(),
                "right" => "→".to_string(),
                k if k.len() > 1 => k.to_uppercase(),
                k => k.to_uppercase(),
            });
            out
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_round_trip() {
        let dir = std::env::temp_dir().join(format!("nw-keymap-{}", std::process::id()));
        let path = dir.join("keymap.json");
        assert_eq!(Overrides::load(&path), Overrides::default());
        let mut o = Overrides::default();
        o.set("washi::Save", vec!["cmd-s".into(), "f2".into()]);
        o.set("washi::ToggleTheme", vec![]);
        o.set("washi::ToggleSidebar", vec!["cmd-shift-l".into()]);
        o.save(&path).unwrap();
        let loaded = Overrides::load(&path);
        assert_eq!(loaded, o);
        assert_eq!(loaded.get("washi::Save"), Some(vec!["cmd-s".into(), "f2".into()]));
        assert_eq!(loaded.get("washi::ToggleTheme"), Some(vec![]));
        assert_eq!(loaded.get("washi::Open"), None);
        let json = std::fs::read_to_string(&path).unwrap();
        assert!(json.contains("\"washi::ToggleTheme\": null"), "{json}");
        // Written before the rename to Washi.
        std::fs::write(&path, r#"{"note_writer::Save": "f2"}"#).unwrap();
        assert_eq!(Overrides::load(&path).get("washi::Save"), Some(vec!["f2".into()]));
        std::fs::write(&path, "{ broken").unwrap();
        assert_eq!(Overrides::load(&path), Overrides::default());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn normalizes_and_prints() {
        assert_eq!(normalize("shift-cmd-s"), "shift-cmd-s");
        assert_eq!(normalize("cmd-shift-s"), "shift-cmd-s");
        assert_eq!(normalize("cmd--"), "cmd--");
        assert_eq!(pretty("cmd-shift-s"), "⇧⌘S");
        assert_eq!(pretty("alt-cmd-q"), "⌥⌘Q");
        assert_eq!(pretty("cmd--"), "⌘-");
        assert_eq!(pretty("f9"), "F9");
        assert_eq!(pretty("ctrl-tab"), "⌃⇥");
        assert_eq!(pretty("cmd-k cmd-s"), "⌘K ⌘S");
    }

    #[test]
    fn finds_conflicts() {
        let c = conflicts([
            ("a", "cmd-s"),
            ("b", "shift-cmd-x"),
            ("c", "cmd-shift-x"),
            ("a", "cmd-s"),
        ]);
        assert_eq!(c.len(), 1);
        assert_eq!(c["shift-cmd-x"], vec!["b", "c"]);
    }
}
