//! Git sync for the folder in the sidebar: file states in the tree and, at
//! the bottom of the Files tab, the repository's branch, what isn't sent
//! yet, a Sync button and whether it syncs by itself. A folder that isn't
//! synced offers to set that up. Syncing is Washi's own (libgit2, see
//! `washi_shared::git`): no `git` command is needed, though a repository set
//! up with git is picked up with its settings.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use washi_shared::direction::Mirror as _;
use washi_shared::git::{self, Hub, RepoSync};

/// Syncing by itself: when the folder opens or the window comes back, if
/// the last sync is older than this.
const SYNC_ON_RETURN: Duration = Duration::from_secs(2 * 60);
/// After a save, once saving has stopped for this long.
const SYNC_AFTER_SAVE: Duration = Duration::from_secs(10);
/// And every so often, for what other devices sent.
const SYNC_EVERY: Duration = Duration::from_secs(5 * 60);

/// What the panel asks its window to do.
pub enum GitPanelEvent {
    /// Set syncing up (see [`crate::sync_setup::SetupKind`]).
    Setup(crate::sync_setup::SetupKind),
    /// Show a file changed on both sides with the copy of the other side's
    /// version beside it.
    OpenConflict { file: PathBuf, copy: PathBuf },
}

impl EventEmitter<GitPanelEvent> for GitPanel {}

pub struct GitPanel {
    /// The sidebar's folder.
    root: Option<PathBuf>,
    /// The top folder of the repository it is in, once looked up.
    repo: Option<PathBuf>,
    /// The lookup finished.
    looked: bool,
    message: Entity<TextareaState>,
    /// The message was used by a sync that is running: empty it when that
    /// sync worked.
    message_sent: bool,
    /// Empty the message box at the next render (it needs the window).
    clear_message: bool,
    lookup: Option<Task<()>>,
    after_save: Option<Task<()>>,
    _ticks: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl GitPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let message = cx.new(|cx| TextareaState::new(window, cx).placeholder(t("git.message")).auto_grow(1, 4));
        let subscriptions = vec![
            cx.subscribe_in(&message, window, |this, _, event: &InputEvent, _, cx| {
                if let InputEvent::PressEnter { shift: false, secondary: false } = event {
                    this.sync_now(cx);
                }
            }),
            cx.observe_global::<Hub>(|this, cx| {
                if this.message_sent
                    && let Some(repo) = this.repo_state(cx)
                    && !repo.busy
                {
                    this.message_sent = false;
                    this.clear_message = repo.last.as_ref().is_some_and(|r| !r.is_error());
                }
                cx.notify();
            }),
            cx.observe_global::<crate::git_sync::Quitting>(|_, cx| cx.notify()),
        ];
        // Every minute: "synced N min ago" moves on, and a sync is due now
        // and then.
        let ticks = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(60)).await;
                if this.update(cx, |this, cx| this.sync_if_due(SYNC_EVERY, cx)).is_err() {
                    break;
                }
            }
        });
        Self {
            root: None,
            repo: None,
            looked: false,
            message,
            message_sent: false,
            clear_message: false,
            lookup: None,
            after_save: None,
            _ticks: ticks,
            _subscriptions: subscriptions,
        }
    }

    /// The sidebar's folder changed: find its repository, if any.
    pub fn set_root(&mut self, root: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.root == root {
            return;
        }
        self.root = root.clone();
        self.repo = None;
        self.looked = false;
        self.after_save = None;
        cx.notify();
        let Some(root) = root else { return };
        self.look_up(root, false, cx);
    }

    /// Finds the repository `root` is in and reads its state; then syncs
    /// (`sync_now`), or syncs when it is due.
    fn look_up(&mut self, root: PathBuf, sync_now: bool, cx: &mut Context<Self>) {
        self.lookup = Some(cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move {
                    let top = gitsync::discover(&root)?;
                    let status = gitsync::status(&top).ok();
                    let autosync = gitsync::autosync(&top).unwrap_or(false);
                    Some((top, status, autosync))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.looked = true;
                if let Some((top, status, autosync)) = found {
                    git::set_state(&top, status, autosync, cx);
                    this.repo = Some(top.clone());
                    if sync_now {
                        git::sync(top, false, None, cx);
                    } else {
                        this.sync_if_due(SYNC_ON_RETURN, cx);
                    }
                }
                cx.notify();
            });
        }));
    }

    /// The folder was set up to sync (or cloned) here: look again and sync.
    pub fn connected(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.root.clone() else { return };
        self.look_up(root, true, cx);
    }

    /// Signed in for the repository: try again.
    pub fn signed_in(&mut self, cx: &mut Context<Self>) {
        if let Some(repo) = self.repo.clone() {
            git::sync(repo, false, None, cx);
        }
    }

    fn repo_state<'a>(&self, cx: &'a App) -> Option<&'a RepoSync> {
        Hub::get(cx).repo(self.repo.as_deref()?)
    }

    /// Re-read the status (files changed, the window came back).
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if let Some(repo) = self.repo.clone() {
            git::refresh(repo, cx);
        }
    }

    /// The window came to the front.
    pub fn activated(&mut self, cx: &mut Context<Self>) {
        self.refresh(cx);
        self.sync_if_due(SYNC_ON_RETURN, cx);
    }

    /// A file was saved: sync once saving stops for a moment.
    pub fn saved(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.refresh(cx);
        let Some(repo) = self.repo.clone() else { return };
        if !path.starts_with(&repo) || !self.repo_state(cx).is_some_and(|r| r.autosync) {
            return;
        }
        self.after_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SYNC_AFTER_SAVE).await;
            let _ = this.update(cx, |this, cx| this.sync_if_due(Duration::ZERO, cx));
        }));
    }

    /// Sync by itself when the repository does that, can sync, and the last
    /// sync is older than `age`.
    fn sync_if_due(&mut self, age: Duration, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        let Some(state) = self.repo_state(cx) else { return };
        let ready = state.autosync
            && !state.busy
            && state.status.as_ref().is_some_and(|s| s.has_remote && !s.in_progress && !s.lfs)
            && state.last.as_ref().is_none_or(|r| r.at.elapsed() >= age);
        if ready {
            git::sync(repo, true, None, cx);
        }
        // "Synced N min ago" moves on.
        cx.notify();
    }

    /// The Sync button (or ↩ in the message box).
    pub fn sync_now(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        let message = self.message.read(cx).value().trim().to_string();
        let message = (!message.is_empty()).then_some(message);
        let used = message.is_some();
        if git::sync(repo, false, message, cx) {
            self.message_sent = used;
        }
    }

    /// What clicking the status bar's sync label does: sign in after a
    /// sign-in error, set up a folder that isn't synced, otherwise sync.
    pub fn status_clicked(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.root.clone() else { return };
        let Some(repo) = self.repo.clone() else {
            cx.emit(GitPanelEvent::Setup(crate::sync_setup::SetupKind::Connect(root)));
            return;
        };
        let state = self.repo_state(cx);
        if state.and_then(|s| s.status.as_ref()).is_some_and(|s| !s.has_remote) {
            cx.emit(GitPanelEvent::Setup(crate::sync_setup::SetupKind::Connect(repo)));
        } else if state.and_then(|s| s.last.as_ref()).is_some_and(|r| matches!(r.result, Err(gitsync::Error::Auth))) {
            self.sign_in(cx);
        } else {
            self.sync_now(cx);
        }
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        let Some(url) = gitsync::remote_url(&repo) else { return };
        cx.emit(GitPanelEvent::Setup(crate::sync_setup::SetupKind::SignIn { root: repo, url }));
    }

    fn set_autosync(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        git::set_autosync(repo, on, cx);
        if on {
            self.sync_if_due(Duration::ZERO, cx);
        }
    }

    /// The letter and color of a file in the tree.
    pub fn marker_of(&self, path: &Path, cx: &App) -> Option<(&'static str, Hsla)> {
        let theme = cx.theme();
        if gitsync::conflict_original(path).is_some() {
            return Some(("!", theme.danger));
        }
        let status = self.repo_state(cx)?.status.as_ref()?;
        let rel = path.strip_prefix(self.repo.as_deref()?).ok()?;
        let i = status.changes.binary_search_by(|(p, _)| p.as_path().cmp(rel)).ok()?;
        Some(match status.changes[i].1 {
            gitsync::Change::Modified => ("M", theme.warning),
            gitsync::Change::New => ("U", theme.success),
            gitsync::Change::Deleted => ("D", theme.danger),
        })
    }

    /// Whether a file under `dir` changed.
    pub fn dir_has_changes(&self, dir: &Path, cx: &App) -> bool {
        let Some(status) = self.repo_state(cx).and_then(|r| r.status.as_ref()) else { return false };
        let Some(rel) = self.repo.as_deref().and_then(|repo| dir.strip_prefix(repo).ok()) else { return false };
        let i = status.changes.partition_point(|(p, _)| p.as_path() < rel);
        status.changes.get(i).is_some_and(|(p, _)| p.starts_with(rel))
    }

    /// The status bar's sync label: (text, is an error). `None` outside a
    /// repository.
    pub fn status_label(&self, cx: &App) -> Option<(String, bool)> {
        if cx.global::<crate::git_sync::Quitting>().0 {
            return Some((t("git.status.quitting").to_string(), false));
        }
        let state = self.repo_state(cx)?;
        if state.busy {
            return Some((t("git.busy.sync").to_string(), false));
        }
        let status = state.status.as_ref()?;
        if !status.has_remote {
            return None;
        }
        if let Some(report) = &state.last {
            return Some(match &report.result {
                Err(gitsync::Error::Auth) => (t("git.status.sign_in").to_string(), true),
                Err(gitsync::Error::Network(_)) => (t("git.status.offline").to_string(), true),
                Err(_) => (t("git.status.failed").to_string(), true),
                Ok(_) => {
                    let minutes = report.at.elapsed().as_secs() / 60;
                    let text = match minutes {
                        0 => t("git.status.synced_now").to_string(),
                        1..60 => tf("git.status.synced_ago", &[("minutes", &minutes)]),
                        _ => t("git.status.synced").to_string(),
                    };
                    (text, false)
                }
            });
        }
        if !status.is_clean() {
            return Some((tf("git.changes", &[("count", &status.total())]), false));
        }
        // Committed (by git, or a sync that couldn't push) but not sent.
        (status.ahead > 0).then(|| (format!("↑{}", status.ahead), false))
    }

    /// The copies made for files changed on both sides by the last sync,
    /// still there: (file, copy).
    fn copies(&self, state: &RepoSync) -> Vec<(PathBuf, PathBuf)> {
        match state.last.as_ref().map(|r| &r.result) {
            Some(Ok(outcome)) => outcome.copies.iter().filter(|(_, copy)| copy.exists()).cloned().collect(),
            _ => Vec::new(),
        }
    }
}

fn button(
    id: &'static str,
    icon: Option<IconName>,
    label: String,
    disabled: bool,
    theme: &gpui_kit::component::Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .row_dir()
        .flex_1()
        .min_w_0()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .h(px(26.))
        .px(px(8.))
        .rounded(px(6.))
        .text_size(px(12.))
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .when(disabled, |d| d.opacity(0.5))
        .when(!disabled, |d| d.cursor_pointer().hover(|s| s.opacity(0.9)))
        .children(icon.map(|i| Icon::new(i).size(px(13.)).flex_none()))
        .child(div().min_w_0().truncate().child(label))
}

fn link(id: impl Into<ElementId>, label: String, theme: &gpui_kit::component::Theme) -> Stateful<Div> {
    div().id(id.into()).text_size(px(12.)).text_color(theme.link).cursor_pointer().hover(|s| s.underline()).child(label)
}

impl Render for GitPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        if std::mem::take(&mut self.clear_message) {
            self.message.update(cx, |m, cx| m.set_value("", window, cx));
        }
        let panel = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .flex_none()
            .mx(px(8.))
            .mb(px(8.))
            .p(px(8.))
            .rounded(px(10.))
            .bg(theme.tab_bar_segmented);
        let Some(root) = self.root.clone().filter(|_| self.looked) else {
            return div().into_any_element();
        };
        let muted = |text: String| div().text_size(px(11.5)).text_color(theme.muted_foreground).child(text);

        // Not in a repository: offer to sync the folder.
        let Some(repo) = self.repo.clone() else {
            return panel
                .child(muted(t("git.not_synced").to_string()))
                .child(link("git-connect", t("git.connect").to_string(), &theme).on_click(cx.listener(move |_, _, _, cx| {
                    cx.emit(GitPanelEvent::Setup(crate::sync_setup::SetupKind::Connect(root.clone())));
                })))
                .into_any_element();
        };
        let Some(state) = Hub::get(cx).repo(&repo).cloned() else {
            return div().into_any_element();
        };
        let Some(status) = state.status.clone() else {
            return div().into_any_element();
        };

        let mut title = status.branch.clone().unwrap_or_else(|| t("git.detached").to_string());
        if repo != root
            && let Some(name) = repo.file_name()
        {
            title = format!("{title} · {}", name.to_string_lossy());
        }
        let header = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(6.))
            .text_size(px(12.))
            .child(Icon::new(IconName::GitBranch).size(px(13.)).text_color(theme.muted_foreground))
            .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(title))
            .when(status.ahead > 0, |d| {
                d.child(
                    div()
                        .id("git-ahead")
                        .flex_none()
                        .text_size(px(11.))
                        .text_color(theme.muted_foreground)
                        .tooltip(crate::tip::tip(tf("git.ahead", &[("count", &status.ahead)]), None))
                        .child(format!("↑{}", status.ahead)),
                )
            });
        let mut panel = panel.child(header);

        if status.lfs {
            return panel
                .child(div().text_size(px(11.5)).text_color(theme.warning).child(t("git.error.lfs")))
                .into_any_element();
        }
        if status.in_progress {
            return panel
                .child(div().text_size(px(11.5)).text_color(theme.warning).child(t("git.error.in_progress")))
                .into_any_element();
        }
        if !status.has_remote {
            return panel
                .child(muted(t("git.not_synced").to_string()))
                .child(link("git-connect", t("git.connect").to_string(), &theme).on_click(cx.listener(move |_, _, _, cx| {
                    cx.emit(GitPanelEvent::Setup(crate::sync_setup::SetupKind::Connect(repo.clone())));
                })))
                .into_any_element();
        }

        let busy = state.busy;
        if !status.is_clean() {
            panel = panel.child(muted(tf("git.changes", &[("count", &status.total())]))).child(
                div()
                    .rounded(px(7.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .px(px(6.))
                    .py(px(2.))
                    .child(Textarea::new(&self.message).appearance(false).text_size(px(12.))),
            );
        }
        let label = if busy { t("git.busy.sync") } else { t("git.sync") };
        panel = panel.child(
            div().flex().child(
                button("git-sync", Some(IconName::RefreshCw), label.to_string(), busy, &theme)
                    .on_click(cx.listener(|this, _, _, cx| this.sync_now(cx))),
            ),
        );
        panel = panel.child(
            div()
                .flex()
                .row_dir()
                .items_center()
                .gap(px(6.))
                .child(
                    Switch::new("git-auto")
                        .small()
                        .checked(state.autosync)
                        .on_click(cx.listener(|this, on: &bool, _, cx| this.set_autosync(*on, cx))),
                )
                .child(div().flex_1().min_w_0().text_size(px(11.5)).child(t("git.auto"))),
        );

        if !busy && let Some(report) = &state.last {
            let error = report.is_error();
            panel = panel.child(
                div()
                    .text_size(px(11.5))
                    .text_color(if error { theme.danger } else { theme.muted_foreground })
                    .child(report.text.clone()),
            );
            if matches!(report.result, Err(gitsync::Error::Auth)) {
                panel = panel.child(
                    link("git-sign-in", t("git.sign_in").to_string(), &theme).on_click(cx.listener(|this, _, _, cx| this.sign_in(cx))),
                );
            }
        }
        let copies = self.copies(&state);
        if !copies.is_empty() {
            panel = panel.child(muted(t("git.kept_both").to_string()));
            for (i, (file, copy)) in copies.into_iter().enumerate() {
                let name = file.strip_prefix(&repo).unwrap_or(&file).display().to_string();
                panel = panel.child(
                    div()
                        .id(("git-conflict", i))
                        .flex()
                        .row_dir()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(12.))
                        .cursor_pointer()
                        .rounded(px(5.))
                        .hover(|s| s.bg(theme.secondary_hover))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.emit(GitPanelEvent::OpenConflict { file: file.clone(), copy: copy.clone() });
                        }))
                        .child(div().flex_none().font_weight(FontWeight::SEMIBOLD).text_color(theme.danger).child("!"))
                        .child(div().flex_1().min_w_0().truncate().child(name)),
                );
            }
        }
        panel.into_any_element()
    }
}
