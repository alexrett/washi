//! Settings as an app-wide global, and applying them: theme (system, light,
//! dark or a theme from the themes folder) and fonts.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::{Theme, ThemeMode, ThemeRegistry};
use gpui_kit::*;
use note_core::settings::{Settings, THEME_DARK, THEME_LIGHT, THEME_SYSTEM};

pub struct AppSettings {
    pub settings: Settings,
    path: PathBuf,
}

impl Global for AppSettings {}

impl AppSettings {
    pub fn init(path: PathBuf, themes_dir: PathBuf, cx: &mut App) {
        let settings = Settings::load(&path);
        cx.set_global(AppSettings { settings, path });
        let _ = std::fs::create_dir_all(&themes_dir);
        // Custom themes: JSON theme sets in the folder, reloaded on change.
        let _ = ThemeRegistry::watch_dir(themes_dir, cx, |cx| apply(None, cx));
        apply(None, cx);
    }

    pub fn get(cx: &App) -> &Settings {
        &cx.global::<AppSettings>().settings
    }

    /// Change settings, save them and apply them everywhere.
    pub fn update(cx: &mut App, change: impl FnOnce(&mut Settings)) {
        let this = cx.global_mut::<AppSettings>();
        change(&mut this.settings);
        this.settings = this.settings.clone().clamped();
        if let Err(e) = this.settings.save(&this.path) {
            eprintln!("note-writer: cannot save settings: {e}");
        }
        apply(None, cx);
        cx.refresh_windows();
    }
}

/// Names of themes found in the themes folder (not the built-in two).
pub fn custom_themes(cx: &App) -> Vec<SharedString> {
    let registry = ThemeRegistry::global(cx);
    let defaults: Vec<&SharedString> = registry.default_themes().values().map(|t| &t.name).collect();
    registry
        .sorted_themes()
        .into_iter()
        .map(|t| t.name.clone())
        .filter(|name| !defaults.contains(&name))
        .collect()
}

/// Apply theme and fonts. `system_dark` is the window appearance when known.
pub fn apply(system_dark: Option<bool>, cx: &mut App) {
    let settings = AppSettings::get(cx).clone();
    let registry = ThemeRegistry::global(cx);
    let (light, dark) = (
        registry.default_light_theme().clone(),
        registry.default_dark_theme().clone(),
    );
    let custom = registry.themes().get(settings.theme.as_str()).cloned();
    let system_dark = system_dark.unwrap_or_else(|| {
        matches!(cx.window_appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark)
    });
    let mode = match settings.theme.as_str() {
        THEME_LIGHT => ThemeMode::Light,
        THEME_DARK => ThemeMode::Dark,
        THEME_SYSTEM => {
            if system_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            }
        }
        _ => match &custom {
            Some(config) => config.mode,
            None if system_dark => ThemeMode::Dark,
            None => ThemeMode::Light,
        },
    };
    {
        let theme = Theme::global_mut(cx);
        theme.light_theme = light;
        theme.dark_theme = dark;
        if let Some(config) = &custom {
            theme.apply_config(&Rc::clone(config));
        }
    }
    // `change` re-reads the light/dark configs for the mode; fonts go after.
    Theme::change(mode, None, cx);
    {
        // The text font applies to documents only (see workspace render);
        // code blocks read the theme's monospace font.
        let theme = Theme::global_mut(cx);
        if let Some(family) = &settings.mono_font_family {
            theme.mono_font_family = family.clone().into();
        }
    }
    Theme::sync_base(cx);
}

/// Font families installed on this Mac, for the settings dropdowns.
pub fn font_families(cx: &App) -> Vec<String> {
    let mut names: Vec<String> = cx
        .text_system()
        .all_font_names()
        .into_iter()
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}
