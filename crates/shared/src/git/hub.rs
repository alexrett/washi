//! Syncing, cloning and connecting, and what each repository's state is:
//! one [`Hub`] for the app, so every window showing a repository sees the
//! same and a repository never syncs twice at once.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui_kit::*;
use l10n::t;

use super::{error_text, host, outcome_text, progress_text, secrets};

/// Seconds to wait before trying an automatic sync again when the remote
/// couldn't be reached: right after waking up, the network takes a moment
/// to come back, and the first try fails.
const NETWORK_RETRIES: [u64; 3] = [2, 5, 10];

/// The state of git sync in the app.
#[derive(Default)]
pub struct Hub {
    repos: HashMap<PathBuf, RepoSync>,
    /// Progress of a clone or connection being set up.
    pub setup: Option<String>,
    /// What the last operation said, whichever repository it was.
    pub last: Option<String>,
    /// A message to show once (a toast).
    message: Option<String>,
}

impl Global for Hub {}

/// One repository (by its top folder).
#[derive(Default, Clone)]
pub struct RepoSync {
    /// A sync is running.
    pub busy: bool,
    /// The running sync started by itself (not from a button).
    pub auto: bool,
    /// How the last sync ended.
    pub last: Option<Report>,
    /// Uncommitted changes and where the branch stands, as last read.
    pub status: Option<gitsync::Status>,
    /// Washi syncs it by itself (`washi.autosync`; off unless said).
    pub autosync: bool,
}

/// How a sync ended.
#[derive(Clone, Debug)]
pub struct Report {
    pub at: Instant,
    pub result: Result<gitsync::Outcome, gitsync::Error>,
    /// The result as one sentence.
    pub text: String,
    pub auto: bool,
}

impl Report {
    pub fn is_error(&self) -> bool {
        self.result.is_err()
    }
}

impl Hub {
    pub fn get(cx: &App) -> &Hub {
        cx.global::<Hub>()
    }

    pub fn repo(&self, root: &Path) -> Option<&RepoSync> {
        self.repos.get(root)
    }

    /// Every repository seen so far, by its top folder.
    pub fn repos(&self) -> impl Iterator<Item = (&Path, &RepoSync)> {
        self.repos.iter().map(|(root, repo)| (root.as_path(), repo))
    }

    /// Whether `root` is syncing.
    pub fn busy(root: &Path, cx: &App) -> bool {
        Hub::get(cx).repos.get(root).is_some_and(|r| r.busy)
    }

    /// Whether anything is syncing or being set up.
    pub fn any_busy(cx: &App) -> bool {
        let hub = Hub::get(cx);
        hub.setup.is_some() || hub.repos.values().any(|r| r.busy)
    }

    /// Show `message` once, as a toast.
    pub fn say(cx: &mut App, message: impl Into<String>) {
        cx.global_mut::<Hub>().message = Some(message.into());
    }

    /// The message to show once.
    pub fn take_message(cx: &mut App) -> Option<String> {
        // Touching the global mutably notifies its observers again: only
        // when there is something to take.
        cx.global::<Hub>().message.as_ref()?;
        cx.global_mut::<Hub>().message.take()
    }

    /// Forget what the last operation said.
    pub fn clear_last(cx: &mut App) {
        if cx.global::<Hub>().last.is_some() {
            cx.global_mut::<Hub>().last = None;
        }
    }

    fn entry(&mut self, root: &Path) -> &mut RepoSync {
        self.repos.entry(root.to_path_buf()).or_default()
    }
}

fn update(cx: &mut App, f: impl FnOnce(&mut Hub)) {
    f(cx.global_mut::<Hub>());
    cx.refresh_windows();
}

/// Status reads in flight, by repository, and whether another was asked
/// for meanwhile. Apart from [`Hub`] so that keeping track doesn't wake
/// its observers.
#[derive(Default)]
struct Refreshing(HashMap<PathBuf, bool>);

impl Global for Refreshing {}

/// Reads `root`'s status (and whether it syncs by itself) again, in the
/// background (a read already running reads once more when it is done).
/// Observers of [`Hub`] hear of it only when something changed.
pub fn refresh(root: PathBuf, cx: &mut App) {
    if Hub::busy(&root, cx) {
        return; // the sync reads it when it is done
    }
    let refreshing = &mut cx.default_global::<Refreshing>().0;
    if let Some(again) = refreshing.get_mut(&root) {
        *again = true;
        return;
    }
    refreshing.insert(root.clone(), false);
    cx.spawn(async move |cx| {
        loop {
            let dir = root.clone();
            let (status, autosync) = cx
                .background_executor()
                .spawn(async move { (gitsync::status(&dir).ok(), gitsync::autosync(&dir).unwrap_or(false)) })
                .await;
            let again = cx.update(|cx| {
                set_state(&root, status, autosync, cx);
                let refreshing = &mut cx.default_global::<Refreshing>().0;
                let again = refreshing.get(&root).copied().unwrap_or(false);
                if again {
                    refreshing.insert(root.clone(), false);
                } else {
                    refreshing.remove(&root);
                }
                again
            });
            if !again {
                break;
            }
        }
    })
    .detach();
}

/// Keeps what was read of `root` (see [`refresh`]); observers hear of it
/// only when something changed.
pub fn set_state(root: &Path, status: Option<gitsync::Status>, autosync: bool, cx: &mut App) {
    let changed = Hub::get(cx).repos.get(root).is_none_or(|r| r.status != status || r.autosync != autosync);
    if changed {
        update(cx, |hub| {
            let repo = hub.entry(root);
            repo.status = status;
            repo.autosync = autosync;
        });
    }
}

/// Turns syncing by itself on or off for the repository at `root`.
pub fn set_autosync(root: PathBuf, on: bool, cx: &mut App) {
    update(cx, |hub| hub.entry(&root).autosync = on);
    cx.background_executor()
        .spawn(async move {
            if let Err(e) = gitsync::set_autosync(&root, on) {
                eprintln!("washi: cannot set washi.autosync in {}: {e}", root.display());
            }
        })
        .detach();
}

/// Commits what changed in the repository at `root`, brings in the
/// remote's commits and pushes. `auto`: started by itself (network errors
/// are retried a few times). `message`: the commit message, if the user
/// wrote one. Returns `false` when it didn't start (already syncing, or not
/// a repository).
pub fn sync(root: PathBuf, auto: bool, message: Option<String>, cx: &mut App) -> bool {
    if Hub::busy(&root, cx) || !gitsync::is_repo(&root) {
        return false;
    }
    let authors = host(cx).authors(&root, cx);
    update(cx, |hub| {
        let repo = hub.entry(&root);
        repo.busy = true;
        repo.auto = auto;
    });
    cx.spawn(async move |cx| {
        let dir = root.clone();
        let url = cx.background_executor().spawn(async move { gitsync::remote_url(&dir) }).await;
        let creds = match &url {
            Some(url) => secrets::credentials(url, cx).await,
            None => gitsync::Credentials::default(),
        };
        let retries: &[u64] = if auto { &NETWORK_RETRIES } else { &[] };
        let mut tries = retries.iter();
        let (result, status) = loop {
            let (dir, creds, authors, message) = (root.clone(), creds.clone(), authors.clone(), message.clone());
            let job = cx.background_executor().spawn(async move {
                let author = authors
                    .chosen
                    .or_else(|| gitsync::configured_author(&dir))
                    .or(authors.fallback)
                    .unwrap_or_default();
                let result = gitsync::sync_with_message(&dir, &creds, &author, message.as_deref());
                (result, gitsync::status(&dir).ok())
            });
            let (result, status) = job.await;
            match (&result, tries.next()) {
                (Err(gitsync::Error::Network(_)), Some(&secs)) => {
                    cx.background_executor().timer(Duration::from_secs(secs)).await;
                }
                _ => break (result, status),
            }
        };
        cx.update(|cx| {
            let text = match &result {
                Ok(outcome) => outcome_text(outcome),
                Err(e) => error_text(e),
            };
            update(cx, |hub| {
                hub.last = Some(text.clone());
                hub.message = Some(text.clone());
                let repo = hub.entry(&root);
                repo.busy = false;
                repo.auto = false;
                if status.is_some() {
                    repo.status = status;
                }
                repo.last = Some(Report { at: Instant::now(), result, text, auto });
            });
        });
    })
    .detach();
    true
}

/// A user name and token to keep for a repository before using it.
pub type Login = Option<(String, String)>;

/// Clones `url` into `dest` (empty or missing), keeping `login` for it
/// first. Progress goes to [`Hub::setup`]. The clone then syncs by itself
/// (`washi.autosync`). `done` gets the result.
pub fn clone(
    url: String,
    branch: Option<String>,
    dest: PathBuf,
    login: Login,
    done: impl FnOnce(Result<(), gitsync::Error>, &mut App) + 'static,
    cx: &mut App,
) {
    if cx.global::<Hub>().setup.is_some() {
        return;
    }
    update(cx, |hub| hub.setup = Some(t("git.connecting").to_string()));
    let save = login.map(|(user, token)| secrets::save_token(&url, &user, &token, cx));
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<String>();
    cx.spawn(async move |cx| {
        use futures::StreamExt as _;
        if let Some(save) = save
            && let Err(e) = save.await
        {
            finish_setup(Err(keyring_error(e)), done, cx);
            return;
        }
        let creds = secrets::credentials(&url, cx).await;
        let job = cx.background_executor().spawn(async move {
            let result = gitsync::clone(&url, branch.as_deref(), &dest, &creds, |progress| {
                let _ = tx.unbounded_send(progress_text(progress));
            });
            if result.is_ok() {
                let _ = gitsync::set_autosync(&dest, true);
            }
            result
        });
        let progress = async {
            while let Some(text) = rx.next().await {
                cx.update(|cx| update(cx, |hub| hub.setup = Some(text)));
            }
        };
        let (result, ()) = futures::join!(job, progress);
        finish_setup(result, done, cx);
    })
    .detach();
}

/// Sets the folder `root` up to sync with `url` (see [`gitsync::connect`]),
/// keeping `login` for it first; it then syncs by itself. `done` gets the
/// result; the first sync is the caller's to start.
pub fn connect(
    root: PathBuf,
    url: String,
    login: Login,
    done: impl FnOnce(Result<(), gitsync::Error>, &mut App) + 'static,
    cx: &mut App,
) {
    if cx.global::<Hub>().setup.is_some() {
        return;
    }
    update(cx, |hub| hub.setup = Some(t("git.connecting").to_string()));
    let save = login.map(|(user, token)| secrets::save_token(&url, &user, &token, cx));
    cx.spawn(async move |cx| {
        if let Some(save) = save
            && let Err(e) = save.await
        {
            finish_setup(Err(keyring_error(e)), done, cx);
            return;
        }
        let creds = secrets::credentials(&url, cx).await;
        let result = cx
            .background_executor()
            .spawn(async move {
                gitsync::connect(&root, &url, &creds)?;
                gitsync::set_autosync(&root, true)
            })
            .await;
        finish_setup(result, done, cx);
    })
    .detach();
}

fn finish_setup(
    result: Result<(), gitsync::Error>,
    done: impl FnOnce(Result<(), gitsync::Error>, &mut App) + 'static,
    cx: &mut AsyncApp,
) {
    cx.update(|cx| {
        update(cx, |hub| {
            hub.setup = None;
            if let Err(e) = &result {
                hub.last = Some(error_text(e));
            }
        });
        done(result, cx);
    });
}

/// The system's secret store refused (no keyring on Linux, a key too large
/// for Windows' Credential Manager).
pub(crate) fn keyring_error(e: anyhow::Error) -> gitsync::Error {
    gitsync::Error::Other(l10n::tf("git.error.keyring", &[("error", &e)]))
}
