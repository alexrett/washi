//! Git sync on the computer: what the app keeps for it (the GitHub account
//! and the public half of its SSH key, in `git.json`; the secrets are in the
//! system's keychain), and syncing before quitting. Syncing itself, GitHub
//! sign-in and the secrets are `washi_shared::git`, shared with the phone;
//! the folder's panel is `git_panel`, setting a folder up `sync_setup`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui_kit::*;
use serde::{Deserialize, Serialize};
use washi_shared::git::{self, Account, Authors, GitHost, Hub};

/// How long quitting waits for syncs to finish.
const QUIT_WAIT: Duration = Duration::from_secs(8);

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    account: Option<Account>,
    ssh_public_key: Option<String>,
}

/// `git.json` and what it holds.
struct Kept {
    path: PathBuf,
    stored: Stored,
}

impl Global for Kept {}

impl Kept {
    fn update(cx: &mut App, change: impl FnOnce(&mut Stored)) {
        let kept = cx.global_mut::<Kept>();
        change(&mut kept.stored);
        let json = serde_json::to_string_pretty(&kept.stored).unwrap_or_default();
        // Small: written right away, so two changes in a row land in order.
        let tmp = kept.path.with_extension("json.tmp");
        if let Err(e) = std::fs::write(&tmp, json).and_then(|()| std::fs::rename(&tmp, &kept.path)) {
            eprintln!("washi: cannot write {}: {e}", kept.path.display());
        }
        cx.refresh_windows();
    }
}

struct DesktopHost {
    known_hosts: PathBuf,
}

impl GitHost for DesktopHost {
    fn account(&self, cx: &App) -> Option<Account> {
        cx.global::<Kept>().stored.account.clone()
    }

    fn set_account(&self, account: Option<Account>, cx: &mut App) {
        Kept::update(cx, |s| s.account = account);
    }

    fn ssh_public_key(&self, cx: &App) -> Option<String> {
        cx.global::<Kept>().stored.ssh_public_key.clone()
    }

    fn set_ssh_public_key(&self, key: Option<String>, cx: &mut App) {
        Kept::update(cx, |s| s.ssh_public_key = key);
    }

    fn known_hosts(&self) -> PathBuf {
        self.known_hosts.clone()
    }

    fn key_comment(&self) -> String {
        format!("washi@{}", std::env::consts::OS)
    }

    fn system(&self) -> bool {
        true
    }

    /// git's own `user.name`/`user.email` first; without them the GitHub
    /// account's name and private address.
    fn authors(&self, _root: &Path, cx: &App) -> Authors {
        let fallback = self
            .account(cx)
            .map(|a| a.author())
            .unwrap_or_else(|| gitsync::Author { name: "Washi".into(), email: "washi@localhost".into() });
        Authors { chosen: None, fallback: Some(fallback) }
    }
}

/// Quitting waits for syncs to finish.
#[derive(Default)]
pub struct Quitting(pub bool);

impl Global for Quitting {}

pub fn init(data_dir: &Path, cx: &mut App) {
    let path = data_dir.join("git.json");
    let stored = std::fs::read_to_string(&path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    cx.set_global(Kept { path, stored });
    cx.set_global(Quitting::default());
    git::init(DesktopHost { known_hosts: data_dir.join("known_hosts") }, cx);
}

/// Whether `status` has something to send, and the repository can sync.
pub fn has_unsent(status: &gitsync::Status) -> bool {
    status.has_remote && !status.in_progress && !status.lfs && (!status.is_clean() || status.ahead > 0)
}

/// Quits, first syncing the repositories that sync by themselves and have
/// saved changes not sent yet (waiting [`QUIT_WAIT`] at most). Asked again
/// while waiting, quits right away.
pub fn quit(cx: &mut App) {
    if cx.global::<Quitting>().0 {
        cx.quit();
        return;
    }
    let pending: Vec<PathBuf> = Hub::get(cx)
        .repos()
        .filter(|(_, repo)| repo.autosync && repo.status.as_ref().is_some_and(has_unsent))
        .map(|(root, _)| root.to_path_buf())
        .collect();
    for root in pending {
        git::sync(root, false, None, cx);
    }
    if !Hub::any_busy(cx) {
        cx.quit();
        return;
    }
    cx.global_mut::<Quitting>().0 = true;
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        let deadline = Instant::now() + QUIT_WAIT;
        while Instant::now() < deadline && cx.update(|cx| Hub::any_busy(cx)) {
            cx.background_executor().timer(Duration::from_millis(100)).await;
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}
