//! Signing in to GitHub and picking (or making) the repository for notes.
//! The sign-in itself is `washi_shared::git::github`, shared with the
//! desktop; here the picked repository becomes the phone's notes.

use gitsync::github::Repo;
use gpui_kit::*;
use l10n::t;
use washi_shared::git::{github as shared, secrets};

pub use shared::{cancel_sign_in, code_hint, load_repos, sign_in, sign_out, state};

use crate::settings::{GitAuth, GitRepo, Prefs};

/// Clone `repo` and keep the notes there.
pub fn use_repo(repo: Repo, cx: &mut App) {
    cx.spawn(async move |cx| {
        let Some(token) = secrets::github_token(cx).await else {
            cx.update(|cx| {
                cx.global_mut::<shared::GitHubState>().error = Some(t("git.github.error.auth").to_string());
                cx.refresh_windows();
            });
            return;
        };
        cx.update(|cx| {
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
    shared::create_repo(name, private, use_repo, cx);
}
