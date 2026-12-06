//! Signing in to GitHub and finding or making a repository.
//!
//! Sign-in is GitHub's device flow: the app shows a short code, the user
//! enters it on github.com, and the app waits for the token. The token is
//! kept as a secret ([`secrets::GITHUB`]); it lists repositories, creates
//! one, and is the password git uses for GitHub repositories.

use std::time::Duration;

use gitsync::github::{self, DeviceCode, Repo, SignIn};
use gpui_kit::*;
use l10n::{t, tf};

use super::{Account, GITHUB_CLIENT_ID, host, secrets};

#[derive(Default)]
pub struct GitHubState {
    /// The code to enter on GitHub, while signing in.
    pub code: Option<DeviceCode>,
    /// The account's repositories, once loaded.
    pub repos: Option<Vec<Repo>>,
    /// Signing in, loading the repositories, or creating one.
    pub loading: bool,
    /// What went wrong last.
    pub error: Option<String>,
    /// Bumped to stop a sign-in that is waiting.
    attempt: u64,
}

impl Global for GitHubState {}

pub fn state(cx: &App) -> &GitHubState {
    cx.global::<GitHubState>()
}

/// The account signed in to.
pub fn account(cx: &App) -> Option<Account> {
    host(cx).account(cx)
}

fn update(cx: &mut App, f: impl FnOnce(&mut GitHubState)) {
    f(cx.global_mut::<GitHubState>());
    cx.refresh_windows();
}

pub fn error_text(error: &github::Error) -> String {
    match error {
        github::Error::Auth => t("git.github.error.auth").to_string(),
        github::Error::Network(_) => t("git.github.error.network").to_string(),
        github::Error::Refused(message) => message.clone(),
    }
}

/// Ask GitHub for a code and wait until the user enters it; then keep the
/// token and load the repositories.
pub fn sign_in(cx: &mut App) {
    let attempt = {
        let state = cx.global_mut::<GitHubState>();
        state.attempt += 1;
        state.error = None;
        state.loading = true;
        state.attempt
    };
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        let started = cx.background_executor().spawn(async { github::start_sign_in(GITHUB_CLIENT_ID) }).await;
        let code = match started {
            Ok(code) => code,
            Err(e) => {
                cx.update(|cx| {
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
        cx.update(|cx| {
            update(cx, |s| {
                s.loading = false;
                s.code = Some(code);
            })
        });
        let token = loop {
            cx.background_executor().timer(Duration::from_secs(interval)).await;
            if cx.update(|cx| state(cx).attempt != attempt) {
                return;
            }
            if std::time::Instant::now() > deadline {
                break Err(t("git.github.error.expired").to_string());
            }
            let device_code = device_code.clone();
            let polled =
                cx.background_executor().spawn(async move { github::poll_sign_in(GITHUB_CLIENT_ID, &device_code) }).await;
            match polled {
                Ok(SignIn::Pending) => {}
                Ok(SignIn::SlowDown { interval: next }) => interval = next.max(interval + 5),
                Ok(SignIn::Token(token)) => break Ok(token),
                Ok(SignIn::Denied) => break Err(t("git.github.error.denied").to_string()),
                Ok(SignIn::Expired) => break Err(t("git.github.error.expired").to_string()),
                // A dropped connection while the user is in the browser: try again.
                Err(github::Error::Network(_)) => {}
                Err(e) => break Err(error_text(&e)),
            }
        };
        let token = match token {
            Ok(token) => token,
            Err(message) => {
                cx.update(|cx| {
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
                let write = cx.update(|cx| cx.write_credentials(secrets::GITHUB, &user.login, token.as_bytes()));
                write.await.map(|()| user).map_err(|e| super::hub::keyring_error(e).to_string())
            }
            Err(e) => Err(error_text(&e)),
        };
        cx.update(|cx| match user {
            Ok(user) => {
                let account = Account {
                    login: user.login.clone(),
                    id: user.id,
                    name: user.display_name(),
                    email: user.noreply_email(),
                };
                host(cx).set_account(Some(account), cx);
                update(cx, |s| s.code = None);
                load_repos(cx);
            }
            Err(message) => update(cx, |s| {
                s.code = None;
                s.error = Some(message);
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

/// Forget the account (repositories already set up keep syncing with the
/// tokens kept for them).
pub fn sign_out(cx: &mut App) {
    cx.delete_credentials(secrets::GITHUB).detach();
    host(cx).set_account(None, cx);
    update(cx, |s| {
        s.repos = None;
        s.error = None;
    });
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
        let result = match secrets::github_token(cx).await {
            Some(token) => cx.background_executor().spawn(async move { github::repos(&token) }).await,
            None => Err(github::Error::Auth),
        };
        cx.update(|cx| {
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

/// Make a repository on the account (private or not), then hand it to
/// `then`.
pub fn create_repo(name: String, private: bool, then: impl FnOnce(Repo, &mut App) + 'static, cx: &mut App) {
    let name = name.trim().replace(' ', "-");
    if name.is_empty() || state(cx).loading {
        return;
    }
    update(cx, |s| {
        s.loading = true;
        s.error = None;
    });
    cx.spawn(async move |cx| {
        let result = match secrets::github_token(cx).await {
            Some(token) => cx.background_executor().spawn(async move { github::create_repo(&token, &name, private) }).await,
            None => Err(github::Error::Auth),
        };
        cx.update(|cx| {
            update(cx, |s| s.loading = false);
            match result {
                Ok(repo) => {
                    update(cx, |s| {
                        if let Some(repos) = s.repos.as_mut() {
                            repos.insert(0, repo.clone());
                        }
                    });
                    then(repo, cx);
                }
                Err(e) => update(cx, |s| s.error = Some(error_text(&e))),
            }
        });
    })
    .detach();
}

/// Where to enter the code.
pub fn code_hint(code: &DeviceCode) -> String {
    tf("git.github.enter_code", &[("url", &code.verification_uri.trim_start_matches("https://"))])
}
