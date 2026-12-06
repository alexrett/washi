//! Where notes sync: the iCloud Drive folder (iOS syncs it by itself) and
//! a git repository (cloned and synced through `washi_shared::git`, the
//! same code as the desktop's). The git token and the SSH key are kept in
//! the Keychain (the Keystore on Android).

use std::path::{Path, PathBuf};

use gpui_kit::*;
use l10n::t;
use washi_shared::git::{self, Account, Authors, GitHost, Hub, secrets};

use crate::settings::{GitAuth, GitRepo, Prefs, Storage};

/// What the phone keeps for git sync: in `mobile.json`.
struct MobileHost;

impl GitHost for MobileHost {
    fn account(&self, cx: &App) -> Option<Account> {
        Prefs::get(cx).mobile.github.clone()
    }

    fn set_account(&self, account: Option<Account>, cx: &mut App) {
        Prefs::update(cx, |_, mobile| mobile.github = account);
    }

    fn ssh_public_key(&self, cx: &App) -> Option<String> {
        Prefs::get(cx).mobile.ssh_public_key.clone()
    }

    fn set_ssh_public_key(&self, key: Option<String>, cx: &mut App) {
        Prefs::update(cx, |_, mobile| mobile.ssh_public_key = key);
    }

    fn known_hosts(&self) -> PathBuf {
        crate::settings::support_dir().join("known_hosts")
    }

    fn key_comment(&self) -> String {
        if cfg!(target_os = "android") { "washi@android" } else { "washi@iphone" }.into()
    }

    fn system(&self) -> bool {
        false
    }

    fn authors(&self, _root: &Path, cx: &App) -> Authors {
        let repo = Prefs::get(cx).mobile.git.clone().unwrap_or_default();
        let pick = |given: &str, default: &str| if given.trim().is_empty() { default.to_string() } else { given.to_string() };
        Authors {
            chosen: Some(gitsync::Author {
                name: pick(&repo.author_name, "Washi"),
                email: pick(&repo.author_email, "washi@localhost"),
            }),
            fallback: None,
        }
    }
}

#[derive(Default)]
pub struct SyncState {
    /// The iCloud Documents folder: `None` until looked up, then whether
    /// there is one.
    icloud: Option<Option<PathBuf>>,
}

impl Global for SyncState {}

impl SyncState {
    pub fn busy(cx: &App) -> bool {
        Hub::any_busy(cx)
    }

    /// Show `message` once, as a toast.
    pub fn say(cx: &mut App, message: impl Into<String>) {
        Hub::say(cx, message);
    }

    /// The message to show once.
    pub fn take_message(cx: &mut App) -> Option<String> {
        Hub::take_message(cx)
    }
}

pub fn init(cx: &mut App) {
    cx.set_global(SyncState::default());
    git::init(MobileHost, cx);
    // The container can take a moment to set up: off the main thread.
    let task = cx.background_executor().spawn(async { crate::ios::icloud_documents() });
    cx.spawn(async move |cx| {
        let dir = task.await;
        cx.update(|cx| {
            cx.global_mut::<SyncState>().icloud = Some(dir);
            cx.refresh_windows();
        });
    })
    .detach();
}

/// The iCloud Documents folder, when iCloud is on and set up.
pub fn icloud_dir(cx: &App) -> Option<PathBuf> {
    cx.global::<SyncState>().icloud.clone().flatten()
}

/// Whether the iCloud lookup has finished.
pub fn icloud_known(cx: &App) -> bool {
    cx.global::<SyncState>().icloud.is_some()
}

/// What the last clone or sync said, or how far a clone has come.
pub fn status_text(cx: &App) -> Option<String> {
    let hub = Hub::get(cx);
    hub.setup.clone().or(hub.last.clone())
}

/// Keep the token for `repo`.
pub fn save_token(repo: &GitRepo, token: &str, cx: &mut App) -> Task<anyhow::Result<()>> {
    secrets::save_token(&repo.url, &repo.username, token, cx)
}

/// Whether the app has an SSH key.
pub fn has_ssh_key(cx: &App) -> bool {
    secrets::has_ssh_key(cx)
}

/// Make a new SSH key and keep it.
pub fn create_ssh_key(cx: &mut App) {
    secrets::create_ssh_key(cx).detach();
}

/// Keep a private key the user pasted. Returns `false` when it isn't one.
pub fn import_ssh_key(private_key: &str, passphrase: &str, cx: &mut App) -> bool {
    secrets::import_ssh_key(private_key, passphrase, cx).map(Task::detach).is_some()
}

/// Forget the SSH key.
pub fn delete_ssh_key(cx: &mut App) {
    secrets::delete_ssh_key(cx);
}

/// Clone `repo` into its folder in Documents and keep the notes there.
/// `token` is a new token to keep for it (token login); `None` uses what the
/// Keychain has.
pub fn clone(repo: GitRepo, token: Option<String>, cx: &mut App) {
    if Hub::any_busy(cx) || repo.folder.is_empty() {
        return;
    }
    let dest = crate::settings::local_dir().join(&repo.folder);
    let login = token.filter(|_| repo.auth == GitAuth::Token).map(|token| (repo.username.clone(), token));
    let branch = (!repo.branch.trim().is_empty()).then(|| repo.branch.trim().to_string());
    let url = repo.url.clone();
    git::clone(
        url,
        branch,
        dest,
        login,
        move |result, cx| {
            let text = match result {
                Ok(()) => {
                    Prefs::update(cx, |_, mobile| {
                        mobile.git = Some(repo.clone());
                        mobile.storage = Storage::Git;
                    });
                    t("mobile.git.cloned").to_string()
                }
                Err(e) => git::error_text(&e),
            };
            cx.global_mut::<Hub>().last = Some(text.clone());
            Hub::say(cx, text);
            cx.refresh_windows();
        },
        cx,
    );
}

/// Commit what changed, pull, merge and push.
pub fn sync_now(cx: &mut App) {
    run_sync(false, cx);
}

/// Sync when notes are kept in git and auto sync is on.
pub fn sync_if_auto(cx: &mut App) {
    let prefs = Prefs::get(cx);
    if prefs.mobile.storage == Storage::Git && prefs.mobile.git.as_ref().is_some_and(|g| g.auto_sync) {
        run_sync(true, cx);
    }
}

fn run_sync(auto: bool, cx: &mut App) {
    if Hub::get(cx).setup.is_some() {
        return;
    }
    if let Some(dir) = Prefs::get(cx).git_dir() {
        git::sync(dir, auto, None, cx);
    }
}

/// Forget the repository (its folder stays, as plain notes).
pub fn disconnect(cx: &mut App) {
    let repo = Prefs::get(cx).mobile.git.clone();
    if let Some(repo) = repo {
        secrets::forget_token(&repo.url, cx);
    }
    Prefs::update(cx, |_, mobile| {
        mobile.git = None;
        if mobile.storage == Storage::Git {
            mobile.storage = Storage::Local;
        }
    });
    Hub::clear_last(cx);
}
