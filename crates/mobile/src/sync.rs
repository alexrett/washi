//! Where notes sync: the iCloud Drive folder (iOS syncs it by itself) and
//! a git repository (cloned and synced here, through libgit2). The git
//! token and the SSH key are kept in the Keychain.

use std::path::PathBuf;

use gpui_kit::*;
use l10n::{t, tf};

use crate::settings::{GitAuth, GitRepo, Prefs, Storage};

#[derive(Default)]
pub struct SyncState {
    /// The iCloud Documents folder: `None` until looked up, then whether
    /// there is one.
    icloud: Option<Option<PathBuf>>,
    busy: bool,
    /// What the last clone or sync did, for the toast.
    message: Option<String>,
    /// Clone progress, for the settings page.
    pub progress: Option<String>,
    /// The last sync's result, kept for the settings page.
    pub last: Option<String>,
}

impl Global for SyncState {}

impl SyncState {
    pub fn busy(cx: &App) -> bool {
        cx.global::<SyncState>().busy
    }

    /// Show `message` once, as a toast.
    pub fn say(cx: &mut App, message: impl Into<String>) {
        cx.global_mut::<SyncState>().message = Some(message.into());
    }

    /// The message to show once.
    pub fn take_message(cx: &mut App) -> Option<String> {
        // Touching the global mutably notifies its observers again: only
        // when there is something to take.
        cx.global::<SyncState>().message.as_ref()?;
        cx.global_mut::<SyncState>().message.take()
    }
}

pub fn init(cx: &mut App) {
    cx.set_global(SyncState::default());
    // The container can take a moment to set up: off the main thread.
    let task = cx.background_executor().spawn(async { crate::ios::icloud_documents() });
    cx.spawn(async move |cx| {
        let dir = task.await;
        let _ = cx.update(|cx| {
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

fn finish(cx: &mut App, message: String, last: bool) {
    let state = cx.global_mut::<SyncState>();
    state.busy = false;
    state.progress = None;
    if last {
        state.last = Some(message.clone());
    }
    state.message = Some(message);
}

fn error_text(error: &gitsync::Error) -> String {
    log::warn!("git: {error}");
    match error {
        gitsync::Error::Auth => t("git.error.auth").to_string(),
        gitsync::Error::Network(_) => t("git.error.network").to_string(),
        gitsync::Error::NotFound => t("mobile.git.not_found").to_string(),
        gitsync::Error::HostKey(host) => tf("mobile.git.host_key", &[("host", host)]),
        other => tf("status.failed", &[("error", other)]),
    }
}

fn outcome_text(outcome: &gitsync::Outcome) -> String {
    if outcome.committed == 0 && outcome.pulled == 0 && outcome.pushed == 0 && outcome.conflicts.is_empty() {
        return t("git.done.up_to_date").to_string();
    }
    let mut text = tf("mobile.git.synced", &[("sent", &outcome.pushed), ("received", &outcome.pulled)]);
    if !outcome.conflicts.is_empty() {
        text.push_str(". ");
        text.push_str(&tf("mobile.git.conflicts", &[("count", &outcome.conflicts.len())]));
    }
    text
}

/// The Keychain entry for a repository's token.
fn keychain_url(repo: &GitRepo) -> String {
    format!("washi-git:{}", repo.url)
}

/// The Keychain entries for the app's SSH key and its passphrase.
const SSH_KEY: &str = "washi-ssh-key";
const SSH_PASSPHRASE: &str = "washi-ssh-passphrase";

/// Keep the token for `repo` in the Keychain.
pub fn save_token(repo: &GitRepo, token: &str, cx: &mut App) -> Task<anyhow::Result<()>> {
    cx.write_credentials(&keychain_url(repo), &repo.username, token.as_bytes())
}

/// Read a Keychain entry's secret as text.
async fn read_secret(url: &str, cx: &mut AsyncApp) -> String {
    let task = cx.update(|cx| cx.read_credentials(url));
    match task.await {
        Ok(Some((_, bytes))) => String::from_utf8(bytes).unwrap_or_default(),
        _ => String::new(),
    }
}

/// How to log in to `repo`, from the Keychain.
async fn credentials(repo: &GitRepo, cx: &mut AsyncApp) -> gitsync::Credentials {
    let known_hosts = Some(crate::settings::support_dir().join("known_hosts"));
    match repo.auth {
        GitAuth::Token => {
            let token = read_secret(&keychain_url(repo), cx).await;
            gitsync::Credentials { username: repo.username.clone(), token, ssh: None, known_hosts }
        }
        GitAuth::Ssh => {
            let private_key = read_secret(SSH_KEY, cx).await;
            let passphrase = read_secret(SSH_PASSPHRASE, cx).await;
            let ssh = (!private_key.is_empty()).then(|| gitsync::SshKey { private_key, public_key: String::new(), passphrase });
            gitsync::Credentials { ssh, known_hosts, ..Default::default() }
        }
    }
}

/// Whether the app has an SSH key.
pub fn has_ssh_key(cx: &App) -> bool {
    Prefs::get(cx).mobile.ssh_public_key.is_some()
}

/// Make a new SSH key and keep it.
pub fn create_ssh_key(cx: &mut App) {
    let comment = if cfg!(target_os = "android") { "washi@android" } else { "washi@iphone" };
    let key = gitsync::generate_ssh_key(comment);
    store_ssh_key(&key, cx);
}

/// Keep a private key the user pasted. Returns `false` when it isn't one.
pub fn import_ssh_key(private_key: &str, passphrase: &str, cx: &mut App) -> bool {
    if !gitsync::looks_like_private_key(private_key) {
        return false;
    }
    let private_key = format!("{}\n", private_key.trim());
    let public_key = gitsync::ssh_public_key(&private_key).unwrap_or_default();
    store_ssh_key(&gitsync::SshKey { private_key, public_key, passphrase: passphrase.to_string() }, cx);
    true
}

fn store_ssh_key(key: &gitsync::SshKey, cx: &mut App) {
    cx.write_credentials(SSH_KEY, "washi", key.private_key.as_bytes()).detach();
    if key.passphrase.is_empty() {
        cx.delete_credentials(SSH_PASSPHRASE).detach();
    } else {
        cx.write_credentials(SSH_PASSPHRASE, "washi", key.passphrase.as_bytes()).detach();
    }
    let public = key.public_key.clone();
    Prefs::update(cx, |_, mobile| mobile.ssh_public_key = Some(public));
}

/// Forget the SSH key.
pub fn delete_ssh_key(cx: &mut App) {
    cx.delete_credentials(SSH_KEY).detach();
    cx.delete_credentials(SSH_PASSPHRASE).detach();
    Prefs::update(cx, |_, mobile| mobile.ssh_public_key = None);
}

/// Clone `repo` into its folder in Documents and keep the notes there.
/// `token` is a new token to keep for it (token login); `None` uses what the
/// Keychain has.
pub fn clone(repo: GitRepo, token: Option<String>, cx: &mut App) {
    if SyncState::busy(cx) {
        return;
    }
    let Some(dest) = Some(crate::settings::local_dir().join(&repo.folder)).filter(|_| !repo.folder.is_empty()) else { return };
    {
        let state = cx.global_mut::<SyncState>();
        state.busy = true;
        state.progress = Some(t("mobile.git.connecting").to_string());
    }
    cx.refresh_windows();
    let save = token.as_ref().filter(|_| repo.auth == GitAuth::Token).map(|token| save_token(&repo, token, cx));
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<String>();
    let url = repo.url.clone();
    let branch = (!repo.branch.trim().is_empty()).then(|| repo.branch.trim().to_string());
    cx.spawn(async move |cx| {
        use futures::StreamExt as _;
        if let Some(save) = save {
            let _ = save.await;
        }
        let creds = credentials(&repo, cx).await;
        let job = cx.background_executor().spawn(async move {
            gitsync::clone(&url, branch.as_deref(), &dest, &creds, |progress| {
                let text = match progress {
                    gitsync::Progress::Receiving { objects, total, .. } if total > 0 => {
                        tf("mobile.git.receiving", &[("percent", &(objects * 100 / total))])
                    }
                    gitsync::Progress::CheckingOut { files, total } if total > 0 => {
                        tf("mobile.git.checking_out", &[("percent", &(files * 100 / total))])
                    }
                    _ => t("mobile.git.connecting").to_string(),
                };
                let _ = tx.unbounded_send(text);
            })
        });
        let progress = async {
            while let Some(text) = rx.next().await {
                let _ = cx.update(|cx| {
                    cx.global_mut::<SyncState>().progress = Some(text);
                    cx.refresh_windows();
                });
            }
        };
        let (result, ()) = futures::join!(job, progress);
        let _ = cx.update(|cx| {
            match result {
                Ok(()) => {
                    Prefs::update(cx, |_, mobile| {
                        mobile.git = Some(repo.clone());
                        mobile.storage = Storage::Git;
                    });
                    finish(cx, t("mobile.git.cloned").to_string(), true);
                }
                Err(e) => finish(cx, error_text(&e), true),
            }
            cx.refresh_windows();
        });
    })
    .detach();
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

/// Seconds to wait before trying an automatic sync again when the remote
/// couldn't be reached: right after the phone wakes up, the network takes a
/// moment to come back, and the first try fails.
const NETWORK_RETRIES: [u64; 3] = [2, 5, 10];

fn run_sync(auto: bool, cx: &mut App) {
    if SyncState::busy(cx) {
        return;
    }
    let prefs = Prefs::get(cx);
    let (Some(repo), Some(dir)) = (prefs.mobile.git.clone(), prefs.git_dir()) else { return };
    if !gitsync::is_repo(&dir) {
        return;
    }
    cx.global_mut::<SyncState>().busy = true;
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        let creds = credentials(&repo, cx).await;
        let author = gitsync::Author {
            name: if repo.author_name.trim().is_empty() { "Washi".into() } else { repo.author_name.clone() },
            email: if repo.author_email.trim().is_empty() { "washi@localhost".into() } else { repo.author_email.clone() },
        };
        let retries: &[u64] = if auto { &NETWORK_RETRIES } else { &[] };
        let mut tries = retries.iter();
        let result = loop {
            let (dir, creds, author) = (dir.clone(), creds.clone(), author.clone());
            let result = cx.background_executor().spawn(async move { gitsync::sync(&dir, &creds, &author) }).await;
            match (&result, tries.next()) {
                (Err(gitsync::Error::Network(_)), Some(&secs)) => {
                    cx.background_executor().timer(std::time::Duration::from_secs(secs)).await;
                }
                _ => break result,
            }
        };
        let _ = cx.update(|cx| {
            let text = match result {
                Ok(outcome) => outcome_text(&outcome),
                Err(e) => error_text(&e),
            };
            finish(cx, text, true);
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Forget the repository (its folder stays, as plain notes).
pub fn disconnect(cx: &mut App) {
    let repo = Prefs::get(cx).mobile.git.clone();
    if let Some(repo) = repo {
        cx.delete_credentials(&keychain_url(&repo)).detach();
    }
    Prefs::update(cx, |_, mobile| {
        mobile.git = None;
        if mobile.storage == Storage::Git {
            mobile.storage = Storage::Local;
        }
    });
    cx.global_mut::<SyncState>().last = None;
}

/// A folder name for a clone of `url`: its last path part.
pub fn folder_for(url: &str) -> String {
    let name = url.trim().trim_end_matches('/').trim_end_matches(".git").rsplit(['/', ':']).next().unwrap_or("notes");
    let name: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':')).collect();
    if name.is_empty() { "notes".into() } else { name }
}
