//! Settings: the desktop's (`note_core::settings::Settings`, in the same
//! JSON) plus where the notes live. Applying them: theme, language.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};
use gpui_kit::*;
use note_core::settings::{Settings, THEME_DARK, THEME_LIGHT};
use serde::{Deserialize, Serialize};

/// Where the notes are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Storage {
    /// The app's Documents folder (shown in the Files app).
    #[default]
    Local,
    /// The app's iCloud Drive folder.
    #[serde(rename = "icloud")]
    ICloud,
    /// A clone of a git repository, synced by hand or on open.
    Git,
}

/// How the app logs in to a repository.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GitAuth {
    /// HTTPS with a user name and an access token (kept in the Keychain).
    #[default]
    Token,
    /// SSH with the app's key (kept in the Keychain).
    Ssh,
}

/// A git repository the notes sync with. The token lives in the Keychain.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GitRepo {
    /// The repository's address: HTTPS, or SSH with [`GitAuth::Ssh`].
    pub url: String,
    pub auth: GitAuth,
    /// The GitHub account it was picked from, when it came from signing in
    /// to GitHub (the account's token is the repository's token).
    pub github: Option<String>,
    /// The branch; empty for the remote's default.
    pub branch: String,
    /// The user name for HTTPS; the token is the password.
    pub username: String,
    /// Commit author.
    pub author_name: String,
    pub author_email: String,
    /// The clone: a folder in Documents.
    pub folder: String,
    /// Sync when the app comes to the front and after leaving a note.
    pub auto_sync: bool,
}

/// What only the phone has.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MobilePrefs {
    pub storage: Storage,
    pub git: Option<GitRepo>,
    /// The GitHub account signed in to (its token is in the Keychain).
    pub github: Option<GitHubAccount>,
    /// The public half of the app's SSH key, when there is one (the private
    /// half is in the Keychain).
    pub ssh_public_key: Option<String>,
    /// On a foldable, the note list beside a note runs up to the fold
    /// instead of its usual width.
    pub list_at_fold: bool,
}

/// Who is signed in to GitHub.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GitHubAccount {
    pub login: String,
    pub id: u64,
    /// For commits: the profile name (or the login) and GitHub's private
    /// address.
    pub name: String,
    pub email: String,
}

pub struct Prefs {
    pub settings: Settings,
    pub mobile: MobilePrefs,
    dir: PathBuf,
}

impl Global for Prefs {}

/// `~/Library/Application Support` in the app's container.
pub fn support_dir() -> PathBuf {
    home().join("Library").join("Application Support")
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// `~/Documents` of the app's container: the Files app shows it.
pub fn local_dir() -> PathBuf {
    home().join("Documents")
}

impl Prefs {
    pub fn init(cx: &mut App) {
        let dir = support_dir();
        let path = dir.join("settings.json");
        let mut settings = Settings::load(&path);
        if !path.exists() {
            // A phone reads a little larger than a Mac.
            settings.font_size = 17.;
        }
        let mobile = std::fs::read(dir.join("mobile.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        markdown_editor::set_scripts(settings.superscript, settings.subscript);
        cx.set_global(Prefs { settings, mobile, dir });
        if let Some((light, dark)) = washi_shared::themes::builtin() {
            cx.set_global(BuiltinThemes { light, dark });
        }
    }

    pub fn get(cx: &App) -> &Prefs {
        cx.global::<Prefs>()
    }

    pub fn settings(cx: &App) -> &Settings {
        &cx.global::<Prefs>().settings
    }

    /// Change settings, save them and apply them.
    pub fn update(cx: &mut App, change: impl FnOnce(&mut Settings, &mut MobilePrefs)) {
        let this = cx.global_mut::<Prefs>();
        change(&mut this.settings, &mut this.mobile);
        this.settings = this.settings.clone().clamped();
        markdown_editor::set_scripts(this.settings.superscript, this.settings.subscript);
        if let Err(e) = this.settings.save(&this.dir.join("settings.json")) {
            eprintln!("washi: cannot save settings: {e}");
        }
        if let Ok(json) = serde_json::to_vec_pretty(&this.mobile) {
            let _ = note_core::fsio::write_atomic(&this.dir.join("mobile.json"), &json);
        }
        cx.refresh_windows();
    }

    /// The folder of the git clone, if a repository is set up.
    pub fn git_dir(&self) -> Option<PathBuf> {
        let git = self.mobile.git.as_ref()?;
        (!git.folder.is_empty()).then(|| local_dir().join(&git.folder))
    }
}

struct BuiltinThemes {
    light: Rc<ThemeConfig>,
    dark: Rc<ThemeConfig>,
}

impl Global for BuiltinThemes {}

/// Whether the page is dark now (the setting, or the system's look).
pub fn is_dark(window: &Window, cx: &App) -> bool {
    match Prefs::settings(cx).theme.as_str() {
        THEME_LIGHT => false,
        THEME_DARK => true,
        _ => matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark),
    }
}

/// Theme, code size and language from the settings.
pub fn apply(window: &mut Window, cx: &mut App) {
    let settings = Prefs::settings(cx).clone();
    l10n::set_language(settings.language.as_deref());
    // Arabic and Hebrew lay the interface out right to left: gpui-kit's
    // own components read its global, Washi's screens `ui::rtl`.
    washi_shared::direction::apply(l10n::language(), cx);
    gpui_kit::component::set_locale(match l10n::language() {
        "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        code @ ("ja" | "pt-BR" | "ru" | "it") => code,
        _ => "en",
    });
    let dark = is_dark(window, cx);
    if let Some(builtin) = cx.try_global::<BuiltinThemes>() {
        let (light, dark_theme) = (builtin.light.clone(), builtin.dark.clone());
        let theme = Theme::global_mut(cx);
        theme.light_theme = light;
        theme.dark_theme = dark_theme;
    }
    Theme::change(if dark { ThemeMode::Dark } else { ThemeMode::Light }, Some(window), cx);
    {
        let theme = Theme::global_mut(cx);
        if let Some(family) = &settings.mono_font_family {
            theme.mono_font_family = family.clone().into();
        }
        theme.mono_font_size = px(settings.font_size * 13. / 16.);
    }
    Theme::sync_base(cx);
    // The clock and battery must stand out against the page.
    #[cfg(target_os = "android")]
    gpui_android::set_light_system_bars(!dark);
    #[cfg(target_os = "ios")]
    gpui_ios::ios::set_status_bar_style(if dark {
        gpui_ios::StatusBarContentStyle::Light
    } else {
        gpui_ios::StatusBarContentStyle::Dark
    });
}
