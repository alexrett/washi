//! Signing in to GitHub and picking (or making) the repository for notes.
//!
//! Sign-in is GitHub's device flow: the app shows a short code, the user
//! enters it on github.com, and the app waits for the token. The token is
//! kept in the Keychain; it lists repositories, creates one, and is the
//! password git uses for the chosen repository.

use std::time::Duration;

use gitsync::github::{self, DeviceCode, Repo, SignIn};
use gpui_kit::*;
use l10n::{t, tf};

use crate::settings::{GitAuth, GitHubAccount, GitRepo, Prefs};

/// The Washi OAuth app on GitHub (public; the device flow needs no secret).
const CLIENT_ID: &str = "Ov23li8tSHOjuR3rM4MO";

/// The Keychain entry for the GitHub token.
const KEYCHAIN: &str = "washi-github";

#[derive(Default)]
pub struct GitHubState {
    /// The code to enter on GitHub, while signing in.
    pub code: Option<DeviceCode>,
    /// The account's repositories, once loaded.
    pub repos: Option<Vec<Repo>>,
    /// Loading the repositories, or creating one.
    pub loading: bool,
    /// What went wrong last, for the page.
    pub error: Option<String>,
    /// Bumped to stop a sign-in that is waiting.
    attempt: u64,
}

impl Global for GitHubState {}

pub fn init(cx: &mut App) {
    cx.set_global(GitHubState::default());
}

pub fn state(cx: &App) -> &GitHubState {
    cx.global::<GitHubState>()
}

fn update(cx: &mut App, f: impl FnOnce(&mut GitHubState)) {
    f(cx.global_mut::<GitHubState>());
    cx.refresh_windows();
}

fn error_text(error: &github::Error) -> String {
    match error {
        github::Error::Auth => t("mobile.github.error.auth").to_string(),
        github::Error::Network(_) => t("mobile.github.error.network").to_string(),
        github::Error::Refused(message) => message.clone(),
    }
}

/// Ask GitHub for a code and wait until the user enters it.
pub fn sign_in(cx: &mut App) {
    if CLIENT_ID.is_empty() {
        update(cx, |s| s.error = Some(t("mobile.github.error.not_set_up").to_string()));
        return;
    }
    let attempt = {
        let state = cx.global_mut::<GitHubState>();
        state.attempt += 1;
        state.error = None;
        state.loading = true;
        state.attempt
    };
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        let started = cx.background_executor().spawn(async { github::start_sign_in(CLIENT_ID) }).await;
        let code = match started {
            Ok(code) => code,
            Err(e) => {
                let _ = cx.update(|cx| {
                    update(cx, |s| {
                        s.loading = false;
                        s.error = Some(error_text(&e));
                    })
                });
                return;
            }
        };
        let device_code = code.device_code.clone();
        let mut interval = code.interval.max(5);
        let deadline = std::time::Instant::now() + Duration::from_secs(code.expires_in);
        let _ = cx.update(|cx| {
            update(cx, |s| {
                s.loading = false;
                s.code = Some(code);
            })
        });
        let token = loop {
            cx.background_executor().timer(Duration::from_secs(interval)).await;
            let current = cx.update(|cx| state(cx).attempt == attempt);
            if !current {
                return;
            }
            if std::time::Instant::now() > deadline {
                break Err(t("mobile.github.error.expired").to_string());
            }
            let device_code = device_code.clone();
            let polled = cx.background_executor().spawn(async move { github::poll_sign_in(CLIENT_ID, &device_code) }).await;
            match polled {
                Ok(SignIn::Pending) => {}
                Ok(SignIn::SlowDown { interval: next }) => interval = next.max(interval + 5),
                Ok(SignIn::Token(token)) => break Ok(token),
                Ok(SignIn::Denied) => break Err(t("mobile.github.error.denied").to_string()),
                Ok(SignIn::Expired) => break Err(t("mobile.github.error.expired").to_string()),
                // A dropped connection while the user is in Safari: try again.
                Err(github::Error::Network(_)) => {}
                Err(e) => break Err(error_text(&e)),
            }
        };
        let token = match token {
            Ok(token) => token,
            Err(message) => {
                let _ = cx.update(|cx| {
                    update(cx, |s| {
                        s.code = None;
                        s.error = Some(message);
                    })
                });
                return;
            }
        };
        let fetch = token.clone();
        let user = cx.background_executor().spawn(async move { github::user(&fetch) }).await;
        let user = match user {
            Ok(user) => {
                // The repository list reads the token back: keep it first.
                let write = cx.update(|cx| cx.write_credentials(KEYCHAIN, &user.login, token.as_bytes()));
                write.await.map(|()| user).map_err(|_| github::Error::Auth)
            }
            Err(e) => Err(e),
        };
        let _ = cx.update(|cx| match user {
            Ok(user) => {
                let account = GitHubAccount {
                    login: user.login.clone(),
                    id: user.id,
                    name: user.display_name(),
                    email: user.noreply_email(),
                };
                Prefs::update(cx, |_, mobile| mobile.github = Some(account));
                update(cx, |s| s.code = None);
                load_repos(cx);
            }
            Err(e) => update(cx, |s| {
                s.code = None;
                s.error = Some(error_text(&e));
            }),
        });
    })
    .detach();
}

/// Stop waiting for the code.
pub fn cancel_sign_in(cx: &mut App) {
    update(cx, |s| {
        s.attempt += 1;
        s.code = None;
        s.loading = false;
    });
}

/// Forget the account (repositories already set up keep syncing).
pub fn sign_out(cx: &mut App) {
    cx.delete_credentials(KEYCHAIN).detach();
    Prefs::update(cx, |_, mobile| mobile.github = None);
    update(cx, |s| {
        s.repos = None;
        s.error = None;
    });
}

async fn token(cx: &mut AsyncApp) -> Option<String> {
    let task = cx.update(|cx| cx.read_credentials(KEYCHAIN));
    let (_, bytes) = task.await.ok()??;
    String::from_utf8(bytes).ok().filter(|t| !t.is_empty())
}

/// Load the account's repositories.
pub fn load_repos(cx: &mut App) {
    if state(cx).loading {
        return;
    }
    update(cx, |s| {
        s.loading = true;
        s.error = None;
    });
    cx.spawn(async move |cx| {
        let result = match token(cx).await {
            Some(token) => cx.background_executor().spawn(async move { github::repos(&token) }).await,
            None => Err(github::Error::Auth),
        };
        let _ = cx.update(|cx| {
            update(cx, |s| {
                s.loading = false;
                match result {
                    Ok(repos) => s.repos = Some(repos),
                    Err(e) => s.error = Some(error_text(&e)),
                }
            })
        });
    })
    .detach();
}

/// Clone `repo` and keep the notes there.
pub fn use_repo(repo: Repo, cx: &mut App) {
    cx.spawn(async move |cx| {
        let Some(token) = token(cx).await else {
            let _ = cx.update(|cx| update(cx, |s| s.error = Some(t("mobile.github.error.auth").to_string())));
            return;
        };
        let _ = cx.update(|cx| {
            let Some(account) = Prefs::get(cx).mobile.github.clone() else { return };
            let git = GitRepo {
                url: repo.clone_url.clone(),
                auth: GitAuth::Token,
                github: Some(account.login.clone()),
                branch: String::new(),
                username: account.login.clone(),
                author_name: account.name.clone(),
                author_email: account.email.clone(),
                folder: crate::settings_view::free_folder(&repo.clone_url),
                auto_sync: true,
            };
            crate::sync::clone(git, Some(token), cx);
        });
    })
    .detach();
}

/// Make a repository on the account and use it.
pub fn create_repo(name: String, private: bool, cx: &mut App) {
    let name = name.trim().replace(' ', "-");
    if name.is_empty() || state(cx).loading {
        return;
    }
    update(cx, |s| {
        s.loading = true;
        s.error = None;
    });
    cx.spawn(async move |cx| {
        let result = match token(cx).await {
            Some(token) => cx.background_executor().spawn(async move { github::create_repo(&token, &name, private) }).await,
            None => Err(github::Error::Auth),
        };
        let _ = cx.update(|cx| {
            update(cx, |s| s.loading = false);
            match result {
                Ok(repo) => {
                    update(cx, |s| {
                        if let Some(repos) = s.repos.as_mut() {
                            repos.insert(0, repo.clone());
                        }
                    });
                    use_repo(repo, cx);
                }
                Err(e) => update(cx, |s| s.error = Some(error_text(&e))),
            }
        });
    })
    .detach();
}

/// The code, grouped as GitHub shows it, and where to enter it.
pub fn code_hint(code: &DeviceCode) -> String {
    tf("mobile.github.enter_code", &[("url", &code.verification_uri.trim_start_matches("https://"))])
}
