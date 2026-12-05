//! Git for the folder in the sidebar: file states in the tree and, at the
//! bottom of the Files tab, the branch with commit / pull / push / sync, so
//! notes kept in a repository stay in one place on every Mac. Everything
//! runs the `git` command (see the `git` crate) on a background thread.

use washi_shared::direction::Mirror as _;
use std::path::{Path, PathBuf};

use git::{Error, FileState, Operation, Repo, Status};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Commit,
    Pull,
    Push,
    Sync,
    Continue,
    Abort,
}

pub struct GitPanel {
    root: Option<PathBuf>,
    repo: Option<Repo>,
    status: Option<Status>,
    busy: Option<Op>,
    /// The last operation's result: (text, is an error).
    note: Option<(String, bool)>,
    message: Entity<TextareaState>,
    /// Empty the message box at the next render (it needs the window).
    clear_message: bool,
    refresh_task: Option<Task<()>>,
    op_task: Option<Task<()>>,
    _subscription: Subscription,
}

impl GitPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let message = cx.new(|cx| TextareaState::new(window, cx).placeholder(t("git.message")).auto_grow(1, 4));
        let subscription = cx.subscribe_in(&message, window, |this, _, event: &InputEvent, _, cx| {
            if let InputEvent::PressEnter { shift: false, secondary: false } = event {
                this.run(Op::Commit, cx);
            }
        });
        Self {
            root: None,
            repo: None,
            status: None,
            busy: None,
            note: None,
            message,
            clear_message: false,
            refresh_task: None,
            op_task: None,
            _subscription: subscription,
        }
    }

    /// The sidebar's folder changed: find its repository, if any.
    pub fn set_root(&mut self, root: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.root == root {
            return;
        }
        self.root = root.clone();
        self.repo = None;
        self.status = None;
        self.note = None;
        let Some(root) = root else {
            cx.notify();
            return;
        };
        self.refresh_task = Some(cx.spawn(async move |this, cx| {
            let found = cx.background_spawn(async move { Repo::discover(&root).map(|r| (r.status().ok(), r)) }).await;
            let _ = this.update(cx, |this, cx| {
                if let Some((status, repo)) = found {
                    this.repo = Some(repo);
                    this.status = status;
                }
                cx.notify();
            });
        }));
    }

    /// Re-read the status (files changed, a save, the window came back).
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        if self.busy.is_some() {
            return;
        }
        self.refresh_task = Some(cx.spawn(async move |this, cx| {
            // Let a burst of file events settle.
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
            let status = cx.background_spawn(async move { repo.status() }).await;
            let _ = this.update(cx, |this, cx| {
                if let Ok(status) = status
                    && this.status.as_ref() != Some(&status)
                {
                    this.status = Some(status);
                    cx.notify();
                }
            });
        }));
    }

    pub fn state_of(&self, path: &Path) -> Option<FileState> {
        self.status.as_ref()?.state_of(path)
    }

    pub fn dir_has_changes(&self, dir: &Path) -> bool {
        self.status.as_ref().is_some_and(|s| s.dir_has_changes(dir))
    }

    fn run(&mut self, op: Op, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        if self.busy.is_some() {
            return;
        }
        let typed = self.message.read(cx).value().trim().to_string();
        let message = if typed.is_empty() {
            self.status.as_ref().map(git::default_commit_message).unwrap_or_default()
        } else {
            typed
        };
        self.busy = Some(op);
        self.note = None;
        cx.notify();
        self.op_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let result = match op {
                        Op::Commit => repo.commit_all(&message),
                        Op::Pull => repo.pull(),
                        Op::Push => repo.push(),
                        Op::Sync => repo.sync(&message),
                        Op::Continue => repo.continue_operation(),
                        Op::Abort => repo.abort_operation(),
                    };
                    (result, repo.status())
                })
                .await;
            let _ = this.update(cx, |this, cx| this.finish(op, result, cx));
        }));
    }

    fn finish(
        &mut self,
        op: Op,
        (result, status): (Result<git::Outcome, Error>, Result<Status, Error>),
        cx: &mut Context<Self>,
    ) {
        self.busy = None;
        if let Ok(status) = status {
            self.status = Some(status);
        }
        self.note = Some(match result {
            Ok(outcome) => {
                if matches!(op, Op::Commit | Op::Sync) && outcome.changed {
                    self.clear_message = true;
                }
                let key = match (op, outcome.changed) {
                    (Op::Commit, true) => "git.done.committed",
                    (Op::Commit, false) => "git.done.nothing_to_commit",
                    (Op::Pull, true) => "git.done.pulled",
                    (Op::Pull, false) => "git.done.up_to_date",
                    (Op::Push, true) => "git.done.pushed",
                    (Op::Push, false) => "git.done.nothing_to_push",
                    (Op::Sync, _) => "git.done.synced",
                    (Op::Continue, _) => "git.done.continued",
                    (Op::Abort, _) => "git.done.aborted",
                };
                (t(key).to_string(), false)
            }
            Err(Error::Conflict { files }) => (tf("git.error.conflict", &[("count", &files.len())]), true),
            Err(Error::InProgress(_)) => (t("git.error.in_progress").to_string(), true),
            Err(Error::Auth(detail)) => (format!("{} {detail}", t("git.error.auth")), true),
            Err(Error::Network(detail)) => (format!("{} {detail}", t("git.error.network")), true),
            Err(Error::NotFound) => (t("git.error.not_found").to_string(), true),
            Err(Error::Failed(detail)) => (detail, true),
        });
        cx.notify();
    }

    fn operation_label(op: Operation) -> &'static str {
        match op {
            Operation::Rebase => t("git.op.rebase"),
            Operation::Merge => t("git.op.merge"),
            Operation::CherryPick => t("git.op.cherry_pick"),
            Operation::Revert => t("git.op.revert"),
        }
    }
}

fn button(
    id: &'static str,
    icon: Option<IconName>,
    label: Option<&'static str>,
    primary: bool,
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
        .when(primary, |d| d.bg(theme.primary).text_color(theme.primary_foreground))
        .when(!primary, |d| d.border_1().border_color(theme.border).bg(theme.background))
        .when(disabled, |d| d.opacity(0.5))
        .when(!disabled, |d| {
            d.cursor_pointer().hover(move |s| if primary { s.opacity(0.9) } else { s.bg(theme.secondary_hover) })
        })
        .children(icon.map(|i| Icon::new(i).size(px(13.)).flex_none()))
        .children(label.map(|l| div().min_w_0().truncate().child(l)))
}

/// A small borderless icon button for the branch line.
fn icon_button(id: &'static str, icon: IconName, disabled: bool, theme: &gpui_kit::component::Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .p(px(4.))
        .rounded(px(6.))
        .text_color(theme.muted_foreground)
        .when(disabled, |d| d.opacity(0.5))
        .when(!disabled, |d| d.cursor_pointer().hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground)))
        .child(Icon::new(icon).size(px(13.)))
}

impl Render for GitPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        if std::mem::take(&mut self.clear_message) {
            self.message.update(cx, |m, cx| m.set_value("", window, cx));
        }
        let Some(status) = self.status.clone() else {
            return div().into_any_element();
        };
        let busy = self.busy.is_some();
        let changes = status.files.len();
        let branch = status.branch.clone().unwrap_or_else(|| t("git.detached").to_string());
        let mut sync_state = String::new();
        if status.ahead > 0 {
            sync_state.push_str(&format!("↑{} ", status.ahead));
        }
        if status.behind > 0 {
            sync_state.push_str(&format!("↓{}", status.behind));
        }

        let remote = status.has_remote && status.operation.is_none();
        let header = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(6.))
            .text_size(px(12.))
            .child(Icon::new(IconName::GitBranch).size(px(13.)).text_color(theme.muted_foreground))
            .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(branch))
            .when(!sync_state.is_empty(), |d| {
                d.child(div().flex_none().text_size(px(11.)).text_color(theme.muted_foreground).child(sync_state))
            })
            .when(remote, |d| {
                d.child(
                    icon_button("git-pull", IconName::ArrowDown, busy, &theme)
                        .tooltip(crate::tip::tip(t("git.pull"), None))
                        .on_click(cx.listener(|this, _, _, cx| this.run(Op::Pull, cx))),
                )
                .child(
                    icon_button("git-push", IconName::ArrowUp, busy, &theme)
                        .tooltip(crate::tip::tip(t("git.push"), None))
                        .on_click(cx.listener(|this, _, _, cx| this.run(Op::Push, cx))),
                )
            });

        let mut panel = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .flex_none()
            .mx(px(8.))
            .mb(px(8.))
            .p(px(8.))
            .rounded(px(10.))
            .bg(theme.tab_bar_segmented)
            .child(header);

        if let Some(operation) = status.operation {
            let conflicts = status.conflicts().len();
            panel = panel.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.warning)
                    .child(tf(
                        "git.stopped",
                        &[("operation", &Self::operation_label(operation)), ("count", &conflicts)],
                    )),
            );
            panel = panel.child(
                div()
                    .flex()
                    .row_dir()
                    .gap(px(6.))
                    .child(
                        button("git-continue", None, Some(t("git.continue")), true, busy, &theme)
                            .on_click(cx.listener(|this, _, _, cx| this.run(Op::Continue, cx))),
                    )
                    .child(
                        button("git-abort", None, Some(t("git.abort")), false, busy, &theme)
                            .on_click(cx.listener(|this, _, _, cx| this.run(Op::Abort, cx))),
                    ),
            );
        } else {
            if changes > 0 {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme.muted_foreground)
                        .child(tf("git.changes", &[("count", &changes)])),
                );
                // The message box, with the commit button inside it.
                let commit = div()
                    .id("git-commit")
                    .flex_none()
                    .p(px(4.))
                    .rounded(px(6.))
                    .text_color(theme.muted_foreground)
                    .when(busy, |d| d.opacity(0.5))
                    .when(!busy, |d| {
                        d.cursor_pointer().hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground))
                    })
                    .on_click(cx.listener(|this, _, _, cx| this.run(Op::Commit, cx)))
                    .child(Icon::new(IconName::Check).size(px(14.)));
                panel = panel.child(
                    div()
                        .flex()
                        .row_dir()
                        .items_end()
                        .gap(px(2.))
                        .rounded(px(7.))
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.background)
                        .pad_s(px(6.))
                        .pad_e(px(3.))
                        .py(px(2.))
                        .child(div().flex_1().min_w_0().child(Textarea::new(&self.message).appearance(false).text_size(px(12.))))
                        .child(commit),
                );
            }
            if status.has_remote {
                panel = panel.child(
                    div().flex().child(
                        button("git-sync", Some(IconName::RefreshCw), Some(t("git.sync")), true, busy, &theme)
                            .on_click(cx.listener(|this, _, _, cx| this.run(Op::Sync, cx))),
                    ),
                );
            } else if changes > 0 {
                panel = panel.child(
                    div().flex().child(
                        button("git-commit-wide", Some(IconName::Check), Some(t("git.commit")), true, busy, &theme)
                            .on_click(cx.listener(|this, _, _, cx| this.run(Op::Commit, cx))),
                    ),
                );
            }
        }

        if let Some(op) = self.busy {
            let key = match op {
                Op::Commit => "git.busy.commit",
                Op::Pull => "git.busy.pull",
                Op::Push => "git.busy.push",
                Op::Sync => "git.busy.sync",
                Op::Continue | Op::Abort => "git.busy.other",
            };
            panel = panel.child(div().text_size(px(11.5)).text_color(theme.muted_foreground).child(t(key)));
        } else if let Some((note, error)) = self.note.as_ref().filter(|_| status.operation.is_none()) {
            panel = panel.child(
                div()
                    .text_size(px(11.5))
                    .text_color(if *error { theme.danger } else { theme.muted_foreground })
                    .child(note.clone()),
            );
        }
        panel.into_any_element()
    }
}

/// A file's letter and color in the tree.
pub fn marker(state: FileState, theme: &gpui_kit::component::Theme) -> (&'static str, Hsla) {
    match state {
        FileState::Modified => ("M", theme.warning),
        FileState::Added => ("A", theme.success),
        FileState::Untracked => ("U", theme.success),
        FileState::Renamed => ("R", theme.info),
        FileState::Deleted => ("D", theme.danger),
        FileState::Conflicted => ("!", theme.danger),
    }
}
