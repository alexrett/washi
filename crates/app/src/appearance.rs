//! Settings as an app-wide global, and applying them: theme (system, light,
//! dark or a theme from the themes folder), fonts and the UI language.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::{Theme, ThemeConfig, ThemeMode, ThemeRegistry, ThemeSet};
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
        markdown_editor::set_scripts(settings.superscript, settings.subscript);
        cx.set_global(AppSettings { settings, path });
        // Kept out of the registry: its folder watcher rebuilds the theme
        // list and would drop them.
        match serde_json::from_str::<ThemeSet>(BUILTIN_THEMES) {
            Ok(set) => {
                let mut themes = set.themes.into_iter().map(Rc::new);
                let (first, second) = (themes.next(), themes.next());
                if let (Some(a), Some(b)) = (first, second) {
                    let (dark, light) = if a.mode.is_dark() { (a, b) } else { (b, a) };
                    cx.set_global(BuiltinThemes { light, dark });
                }
            }
            Err(e) => eprintln!("washi: built-in themes: {e}"),
        }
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
        let language = this.settings.language.clone();
        change(&mut this.settings);
        markdown_editor::set_scripts(this.settings.superscript, this.settings.subscript);
        let language_changed = this.settings.language != language;
        this.settings = this.settings.clone().clamped();
        if let Err(e) = this.settings.save(&this.path) {
            eprintln!("washi: cannot save settings: {e}");
        }
        apply(None, cx);
        if language_changed {
            // Menus are built once per keymap change; rebuild them in the new language.
            crate::keys::Keymap::apply(cx);
        }
        cx.refresh_windows();
    }
}

/// Our light and dark themes: warm paper and warm graphite.
const BUILTIN_THEMES: &str = include_str!("../../../assets/themes/washi.json");
const LIGHT_THEME: &str = "Washi Light";
const DARK_THEME: &str = "Washi Dark";

struct BuiltinThemes {
    light: Rc<ThemeConfig>,
    dark: Rc<ThemeConfig>,
}

impl Global for BuiltinThemes {}

/// Names of themes found in the themes folder (not the built-in ones).
pub fn custom_themes(cx: &App) -> Vec<SharedString> {
    let registry = ThemeRegistry::global(cx);
    let defaults: Vec<&SharedString> = registry.default_themes().values().map(|t| &t.name).collect();
    registry
        .sorted_themes()
        .into_iter()
        .map(|t| t.name.clone())
        .filter(|name| !defaults.contains(&name) && name != LIGHT_THEME && name != DARK_THEME)
        .collect()
}

/// Apply theme and fonts. `system_dark` is the window appearance when known.
pub fn apply(system_dark: Option<bool>, cx: &mut App) {
    let settings = AppSettings::get(cx).clone();
    l10n::set_language(settings.language.as_deref());
    // gpui-kit's own few texts (the settings search box) know fewer languages.
    gpui_kit::component::set_locale(match l10n::language() {
        "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        code @ ("ja" | "pt-BR" | "ru" | "it") => code,
        _ => "en",
    });
    let registry = ThemeRegistry::global(cx);
    let (light, dark) = match cx.try_global::<BuiltinThemes>() {
        Some(builtin) => (builtin.light.clone(), builtin.dark.clone()),
        None => (registry.default_light_theme().clone(), registry.default_dark_theme().clone()),
    };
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
    scale_code(cx);
}

/// Code blocks take the theme's monospace size in pixels, which the
/// document's rem scope cannot reach: keep it in step with the document's
/// text size and zoom (13 px at 16 px text, 100%).
fn scale_code(cx: &mut App) {
    let size = AppSettings::get(cx).font_size * 13. / 16. * zoom(cx);
    Theme::global_mut(cx).mono_font_size = px(size);
    Theme::sync_base(cx);
}

/// Document zoom (⌘+ / ⌘− / ⌘0), 1.0 = actual size. App-wide: the
/// actions are handled at the app level, so they work from any window.
pub struct Zoom(f32);

impl Global for Zoom {}

const ZOOM_STEP: f32 = 1.1;
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 3.0;

pub fn zoom(cx: &App) -> f32 {
    cx.try_global::<Zoom>().map_or(1., |z| z.0)
}

/// Handle ⌘+ / ⌘− / ⌘0.
pub fn init_zoom_actions(cx: &mut App) {
    use crate::actions::{ZoomIn, ZoomOut, ZoomReset};
    cx.on_action(|_: &ZoomIn, cx| set_zoom(zoom(cx) * ZOOM_STEP, cx));
    cx.on_action(|_: &ZoomOut, cx| set_zoom(zoom(cx) / ZOOM_STEP, cx));
    cx.on_action(|_: &ZoomReset, cx| set_zoom(1., cx));
}

/// Zoom the documents: the workspace gives the editor area a rem size of
/// its own (tabs and the sidebar keep theirs). Not `window.set_rem_size`:
/// the kit's root view resets that from the theme on every frame.
pub fn set_zoom(zoom: f32, cx: &mut App) {
    // Snap to whole percents so steps there and back land on 100%.
    let zoom = (zoom.clamp(ZOOM_MIN, ZOOM_MAX) * 100.).round() / 100.;
    cx.set_global(Zoom(zoom));
    scale_code(cx);
    cx.refresh_windows();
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
