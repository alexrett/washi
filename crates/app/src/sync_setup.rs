//! Setting git sync up, as a card over the window (like Quick Open): clone
//! a repository, sync the window's folder with one, or sign in again after
//! the server refused. The steps are the phone's: GitHub (sign in, then
//! pick or create a repository) or another server (its address and a token
//! or an SSH key). What git and ssh on this computer are set up with is
//! used as well, so a token or key here is often not needed.

use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use washi_shared::direction::Mirror as _;
use washi_shared::git::{self, Hub, github, secrets};

/// What the card sets up.
#[derive(Clone, Debug, PartialEq)]
pub enum SetupKind {
    /// File → Clone Repository…
    Clone,
    /// Sync this folder with a repository.
    Connect(PathBuf),
    /// Sign in again for the repository at `root`, whose remote is `url`.
    SignIn { root: PathBuf, url: String },
}

pub enum SetupEvent {
    Dismiss,
    /// Cloned into this folder: open it.
    Cloned(PathBuf),
    /// The folder syncs with a repository now: sync it.
    Connected,
    /// Signed in: sync again.
    SignedIn,
}

impl EventEmitter<SetupEvent> for SyncSetup {}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// GitHub or another server.
    Source,
    GitHub,
    Other,
    /// Where the clone goes.
    Destination,
}

pub struct SyncSetup {
    kind: SetupKind,
    step: Step,
    /// The repository chosen for a clone, and the login to keep for it.
    url: String,
    login: git::Login,
    /// The clone goes in a new folder here.
    parent: PathBuf,
    filter: Entity<InputState>,
    /// The name of a new GitHub repository.
    new_name: Entity<InputState>,
    private: bool,
    /// The form for a new GitHub repository shows.
    creating: bool,
    url_input: Entity<InputState>,
    username: Entity<InputState>,
    token: Entity<InputState>,
    passphrase: Entity<InputState>,
    folder_name: Entity<InputState>,
    /// A name to put in `folder_name` at the next render (it needs the
    /// window).
    pending_folder_name: Option<String>,
    /// What went wrong last.
    error: Option<String>,
    /// Signing in to GitHub was started here: (a code has shown).
    signing_in: Option<bool>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl SyncSetup {
    pub fn new(kind: SetupKind, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = |placeholder: &'static str, masked: bool, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| InputState::new(window, cx).placeholder(t(placeholder)).masked(masked))
        };
        let filter = input("git.github.filter", false, window, cx);
        let new_name = input("git.github.new_name", false, window, cx);
        let url_input = input("git.url_placeholder", false, window, cx);
        let username = input("git.username_placeholder", false, window, cx);
        let token = input("git.setup.token_placeholder", true, window, cx);
        let passphrase = input("git.ssh_passphrase_placeholder", true, window, cx);
        let folder_name = input("git.github.new_name", false, window, cx);
        let mut subscriptions = vec![
            cx.observe_global::<github::GitHubState>(|this, cx| this.github_changed(cx)),
            cx.observe_global::<Hub>(|_, cx| cx.notify()),
        ];
        for field in [&filter, &url_input, &new_name, &folder_name] {
            subscriptions.push(cx.subscribe(field, |_, _, event: &InputEvent, cx| {
                if let InputEvent::Change = event {
                    cx.notify();
                }
            }));
        }
        for field in [&url_input, &username, &token, &passphrase, &folder_name, &new_name] {
            subscriptions.push(cx.subscribe(field, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.go_on(cx);
                }
            }));
        }

        let step = match &kind {
            SetupKind::SignIn { url, .. } if git::is_github(url) && !gitsync::is_ssh_url(url) => Step::GitHub,
            SetupKind::SignIn { .. } => Step::Other,
            _ => Step::Source,
        };
        if let SetupKind::SignIn { url, .. } = &kind {
            url_input.update(cx, |i, cx| i.set_value(url.clone(), window, cx));
        }
        if let SetupKind::Connect(root) = &kind {
            let name = repo_name(root);
            new_name.update(cx, |i, cx| i.set_value(name, window, cx));
        }
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            kind,
            step,
            url: String::new(),
            login: None,
            parent: default_parent(),
            filter,
            new_name,
            private: true,
            creating: false,
            url_input,
            username,
            token,
            passphrase,
            folder_name,
            pending_folder_name: None,
            error: None,
            signing_in: None,
            focus,
            _subscriptions: subscriptions,
        }
    }

    fn github_changed(&mut self, cx: &mut Context<Self>) {
        let state = github::state(cx);
        let (code, loading, failed) = (state.code.is_some(), state.loading, state.error.is_some());
        if let Some(saw_code) = self.signing_in {
            if code {
                self.signing_in = Some(true);
            } else if saw_code && failed && !loading {
                // Expired or declined: the error shows, the button again.
                self.signing_in = None;
            } else if saw_code && !failed && github::account(cx).is_some() {
                // The code went away and the account is kept: signed in.
                self.signing_in = None;
                if let SetupKind::SignIn { url, .. } = self.kind.clone() {
                    // A token kept for this address would win over the new one.
                    secrets::forget_token(&url, cx);
                    cx.emit(SetupEvent::SignedIn);
                }
            }
        }
        cx.notify();
    }

    /// Whether a clone or connection is running (the card stays then).
    fn working(cx: &App) -> bool {
        Hub::get(cx).setup.is_some()
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        if Self::working(cx) {
            return;
        }
        if github::state(cx).code.is_some() {
            github::cancel_sign_in(cx);
        }
        cx.emit(SetupEvent::Dismiss);
    }

    fn back(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        self.step = match self.step {
            Step::Destination if self.login.is_some() || !git::is_github(&self.url) => Step::Other,
            Step::Destination => Step::GitHub,
            _ => Step::Source,
        };
        cx.notify();
    }

    fn open_step(&mut self, step: Step, cx: &mut Context<Self>) {
        self.step = step;
        self.error = None;
        if step == Step::GitHub {
            let state = github::state(cx);
            if github::account(cx).is_some() && state.repos.is_none() && !state.loading {
                github::load_repos(cx);
            }
        }
        cx.notify();
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        if github::state(cx).loading {
            return;
        }
        self.signing_in = Some(false);
        github::sign_in(cx);
    }

    /// ↩ in a field, or the step's main button.
    fn go_on(&mut self, cx: &mut Context<Self>) {
        match self.step {
            Step::Other => self.other_server(cx),
            Step::Destination => self.clone_now(cx),
            Step::GitHub if self.creating || matches!(self.kind, SetupKind::Connect(_)) => self.create_repo(cx),
            _ => {}
        }
    }

    /// A repository was chosen (`url`, logging in with `login`).
    fn use_repo(&mut self, url: String, login: git::Login, cx: &mut Context<Self>) {
        self.error = None;
        match self.kind.clone() {
            SetupKind::Clone => {
                self.url = url;
                self.login = login;
                self.step = Step::Destination;
                self.suggest_folder_name(cx);
            }
            SetupKind::Connect(root) => {
                let this = cx.entity().downgrade();
                git::connect(
                    root,
                    url,
                    login,
                    move |result, cx| {
                        let _ = this.update(cx, |this, cx| match result {
                            Ok(()) => cx.emit(SetupEvent::Connected),
                            Err(e) => {
                                this.error = Some(git::error_text(&e));
                                cx.notify();
                            }
                        });
                    },
                    cx,
                );
            }
            SetupKind::SignIn { .. } => {}
        }
        cx.notify();
    }

    fn suggest_folder_name(&mut self, cx: &mut Context<Self>) {
        let name = git::free_folder(&self.parent, &self.url);
        self.pending_folder_name = Some(name);
        cx.notify();
    }

    fn create_repo(&mut self, cx: &mut Context<Self>) {
        let name = self.new_name.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        let this = cx.entity().downgrade();
        github::create_repo(
            name,
            self.private,
            move |repo, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.creating = false;
                    this.use_repo(repo.clone_url, None, cx);
                });
            },
            cx,
        );
    }

    /// Another server: its address, with a token for HTTPS.
    fn other_server(&mut self, cx: &mut Context<Self>) {
        let url = self.url_input.read(cx).value().trim().to_string();
        if url.is_empty() {
            return;
        }
        let token = self.token.read(cx).value().trim().to_string();
        let login = (!gitsync::is_ssh_url(&url) && !token.is_empty()).then(|| {
            let username = self.username.read(cx).value().trim().to_string();
            (if username.is_empty() { "git".to_string() } else { username }, token)
        });
        if let SetupKind::SignIn { .. } = self.kind {
            let Some((username, token)) = login else {
                // SSH, or git on this computer signs in: try again as it is.
                cx.emit(SetupEvent::SignedIn);
                return;
            };
            let save = secrets::save_token(&url, &username, &token, cx);
            cx.spawn(async move |this, cx| {
                let result = save.await;
                let _ = this.update(cx, |this, cx| match result {
                    Ok(()) => cx.emit(SetupEvent::SignedIn),
                    Err(e) => {
                        this.error = Some(tf("git.error.keyring", &[("error", &e)]));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        self.use_repo(url, login, cx);
    }

    fn choose_parent(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t("git.setup.choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = paths.await else { return };
            let Some(parent) = paths.pop() else { return };
            let _ = this.update(cx, |this, cx| {
                this.parent = parent;
                this.suggest_folder_name(cx);
            });
        })
        .detach();
    }

    fn clone_now(&mut self, cx: &mut Context<Self>) {
        let name = self.folder_name.read(cx).value().trim().to_string();
        if name.is_empty() || Self::working(cx) {
            return;
        }
        let dest = self.parent.join(&name);
        let taken = dest.exists() && std::fs::read_dir(&dest).map_or(true, |mut d| d.next().is_some());
        if taken {
            self.error = Some(tf("git.setup.folder_taken", &[("name", &name)]));
            cx.notify();
            return;
        }
        self.error = None;
        let this = cx.entity().downgrade();
        let opened = dest.clone();
        git::clone(
            self.url.clone(),
            None,
            dest,
            self.login.clone(),
            move |result, cx| {
                let _ = this.update(cx, |this, cx| match result {
                    Ok(()) => cx.emit(SetupEvent::Cloned(opened)),
                    Err(e) => {
                        this.error = Some(git::error_text(&e));
                        cx.notify();
                    }
                });
            },
            cx,
        );
        cx.notify();
    }

    fn paste_ssh_key(&mut self, cx: &mut Context<Self>) {
        let text = cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default();
        let passphrase = self.passphrase.read(cx).value().to_string();
        match secrets::import_ssh_key(&text, &passphrase, cx) {
            Some(task) => self.watch_key_task(task, cx),
            None => self.error = Some(t("git.ssh_not_key").to_string()),
        }
        cx.notify();
    }

    fn create_ssh_key(&mut self, cx: &mut Context<Self>) {
        let task = secrets::create_ssh_key(cx);
        self.watch_key_task(task, cx);
    }

    /// The system's store may refuse the key (Windows: too large).
    fn watch_key_task(&mut self, task: Task<anyhow::Result<()>>, cx: &mut Context<Self>) {
        self.error = None;
        cx.spawn(async move |this, cx| {
            if let Err(e) = task.await {
                let _ = this.update(cx, |this, cx| {
                    this.error = Some(tf("git.error.keyring", &[("error", &e)]));
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

/// `~/Documents` (else the home folder): where clones go unless chosen.
fn default_parent() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let documents = home.join("Documents");
    if documents.is_dir() { documents } else { home }
}

/// A GitHub repository name for the folder `root`: letters, digits, `.`,
/// `-` and `_`.
fn repo_name(root: &Path) -> String {
    let name = root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_') {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() || out.chars().all(|c| c == '.') { "notes".into() } else { out }
}

/// `path` with the home folder as `~`.
fn tilde(path: &Path) -> String {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    match home.and_then(|home| path.strip_prefix(&home).ok().map(Path::to_path_buf)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

type Theme = gpui_kit::component::Theme;

fn primary_button(id: impl Into<ElementId>, label: String, disabled: bool, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .row_dir()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .h(px(30.))
        .px(px(14.))
        .rounded(px(7.))
        .text_size(px(13.))
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .when(disabled, |d| d.opacity(0.5))
        .when(!disabled, |d| d.cursor_pointer().hover(|s| s.opacity(0.9)))
        .child(label)
}

fn plain_button(id: impl Into<ElementId>, label: String, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.))
        .px(px(12.))
        .rounded(px(7.))
        .text_size(px(13.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .cursor_pointer()
        .hover(|s| s.bg(theme.secondary_hover))
        .child(label)
}

fn link(id: impl Into<ElementId>, label: String, theme: &Theme) -> Stateful<Div> {
    div().id(id.into()).text_size(px(12.5)).text_color(theme.link).cursor_pointer().hover(|s| s.underline()).child(label)
}

fn note(text: impl Into<SharedString>, theme: &Theme) -> Div {
    div().text_size(px(12.)).text_color(theme.muted_foreground).child(text.into())
}

fn field(label: &'static str, input: &Entity<InputState>, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().text_size(px(12.)).text_color(theme.muted_foreground).child(t(label)))
        .child(Input::new(input).small())
}

/// A choice on the first step.
fn choice(id: &'static str, icon: IconName, title: String, detail: String, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .row_dir()
        .items_center()
        .gap(px(10.))
        .p(px(10.))
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border)
        .cursor_pointer()
        .hover(|s| s.bg(theme.secondary_hover))
        .child(Icon::new(icon).size(px(18.)).flex_none().text_color(theme.muted_foreground))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child(title))
                .child(div().text_size(px(12.)).text_color(theme.muted_foreground).child(detail)),
        )
        .child(Icon::new(crate::forward_chevron()).size(px(14.)).flex_none().text_color(theme.muted_foreground))
}

impl SyncSetup {
    fn title(&self) -> String {
        match &self.kind {
            SetupKind::Clone => t("git.setup.clone_title").to_string(),
            SetupKind::Connect(root) => {
                let name = root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                tf("git.setup.connect_title", &[("folder", &name)])
            }
            SetupKind::SignIn { url, .. } => {
                tf("git.setup.sign_in_title", &[("host", &git::host_of(url).unwrap_or_else(|| git::short_url(url)))])
            }
        }
    }

    fn render_source(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let github_detail = match github::account(cx) {
            Some(account) => tf("git.setup.signed_in", &[("login", &account.login)]),
            None => t("git.github.note").to_string(),
        };
        let mut out = Vec::new();
        if let SetupKind::Connect(_) = self.kind {
            out.push(note(t("git.setup.connect_note"), &theme).into_any_element());
        }
        out.push(
            choice("setup-github", IconName::Github, "GitHub".into(), github_detail, &theme)
                .on_click(cx.listener(|this, _, _, cx| this.open_step(Step::GitHub, cx)))
                .into_any_element(),
        );
        out.push(
            choice("setup-other", IconName::Globe, t("git.other").to_string(), t("git.other_note").to_string(), &theme)
                .on_click(cx.listener(|this, _, _, cx| this.open_step(Step::Other, cx)))
                .into_any_element(),
        );
        out
    }

    fn render_github(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let state = github::state(cx);
        let (code, loading, error, repos) = (state.code.clone(), state.loading, state.error.clone(), state.repos.clone());
        let account = github::account(cx);
        let sign_in_again = matches!(self.kind, SetupKind::SignIn { .. }) && self.signing_in.is_none();
        let mut out = Vec::new();
        if let Some(error) = error {
            out.push(div().text_size(px(12.)).text_color(theme.danger).child(error).into_any_element());
        }

        if let Some(code) = code {
            let user_code = code.user_code.clone();
            let url = code.verification_uri.clone();
            out.push(note(github::code_hint(&code), &theme).into_any_element());
            out.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .py(px(10.))
                    .child(
                        div()
                            .text_size(px(28.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(theme.mono_font_family.clone())
                            .child(user_code.clone()),
                    )
                    .child(note(t("git.github.waiting"), &theme))
                    .into_any_element(),
            );
            out.push(
                div()
                    .flex()
                    .row_dir()
                    .gap(px(8.))
                    .justify_center()
                    .child(primary_button("github-open", t("git.github.copy_open").to_string(), false, &theme).on_click(
                        cx.listener(move |_, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(user_code.clone()));
                            cx.open_url(&url);
                        }),
                    ))
                    .child(
                        plain_button("github-cancel", t("dialog.cancel").to_string(), &theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.signing_in = None;
                                github::cancel_sign_in(cx);
                            })),
                    )
                    .into_any_element(),
            );
            return out;
        }

        let Some(account) = account.filter(|_| !sign_in_again) else {
            let label = if loading { t("git.connecting") } else { t("git.github.sign_in") };
            out.push(note(t("git.github.note"), &theme).into_any_element());
            out.push(
                div()
                    .flex()
                    .child(
                        primary_button("github-sign-in", label.to_string(), loading, &theme)
                            .on_click(cx.listener(|this, _, _, cx| this.sign_in(cx))),
                    )
                    .into_any_element(),
            );
            return out;
        };

        out.push(
            div()
                .flex()
                .row_dir()
                .items_center()
                .gap(px(8.))
                .text_size(px(12.5))
                .child(Icon::new(IconName::Github).size(px(14.)))
                .child(div().flex_1().min_w_0().truncate().child(tf("git.setup.signed_in", &[("login", &account.login)])))
                .child(link("github-sign-out", t("git.github.sign_out").to_string(), &theme).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.creating = false;
                        github::sign_out(cx);
                    },
                )))
                .into_any_element(),
        );
        if let SetupKind::SignIn { .. } = self.kind {
            return out;
        }

        // A new repository: the main choice when syncing a folder.
        let connect = matches!(self.kind, SetupKind::Connect(_));
        if connect || self.creating {
            out.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(theme.border)
                    .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child(t("git.github.new")))
                    .child(field("git.github.new_name", &self.new_name, &theme))
                    .child(
                        div()
                            .flex()
                            .row_dir()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                Switch::new("github-private")
                                    .small()
                                    .checked(self.private)
                                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                                        this.private = *on;
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1().text_size(px(12.5)).child(t("git.github.private")))
                            .child(
                                primary_button("github-create", t("git.github.create").to_string(), loading, &theme)
                                    .on_click(cx.listener(|this, _, _, cx| this.create_repo(cx))),
                            ),
                    )
                    .into_any_element(),
            );
        }

        let heading = if connect { t("git.setup.or_pick") } else { t("git.github.pick") };
        out.push(
            div()
                .flex()
                .row_dir()
                .items_center()
                .gap(px(8.))
                .child(div().flex_1().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child(heading))
                .when(!connect && !self.creating, |d| {
                    d.child(link("github-new", t("git.github.new").to_string(), &theme).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.creating = true;
                            cx.notify();
                        },
                    )))
                })
                .into_any_element(),
        );
        out.push(Input::new(&self.filter).small().into_any_element());
        let query = self.filter.read(cx).value().trim().to_lowercase();
        match repos {
            None if loading => out.push(note(t("git.github.loading"), &theme).into_any_element()),
            None => out.push(
                link("github-retry", t("git.github.retry").to_string(), &theme)
                    .on_click(cx.listener(|_, _, _, cx| github::load_repos(cx)))
                    .into_any_element(),
            ),
            Some(repos) if repos.is_empty() => out.push(note(t("git.github.empty"), &theme).into_any_element()),
            Some(repos) => {
                let mut list = div().id("github-repos").flex().flex_col().max_h(px(240.)).overflow_y_scroll();
                for (i, repo) in repos.into_iter().filter(|r| r.full_name.to_lowercase().contains(&query)).enumerate() {
                    let url = repo.clone_url.clone();
                    list = list.child(
                        div()
                            .id(("github-repo", i))
                            .flex()
                            .row_dir()
                            .items_center()
                            .gap(px(8.))
                            .px(px(8.))
                            .py(px(5.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.secondary_hover))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !Self::working(cx) {
                                    this.use_repo(url.clone(), None, cx);
                                }
                            }))
                            .child(div().flex_1().min_w_0().truncate().text_size(px(13.)).child(repo.full_name.clone()))
                            .when(repo.private, |d| {
                                d.child(Icon::new(IconName::Lock).size(px(12.)).flex_none().text_color(theme.muted_foreground))
                            }),
                    );
                }
                out.push(list.into_any_element());
            }
        }
        out
    }

    fn render_other(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let url = self.url_input.read(cx).value().trim().to_string();
        let ssh = gitsync::is_ssh_url(&url);
        let mut out = Vec::new();
        match &self.kind {
            SetupKind::SignIn { url, .. } => {
                out.push(note(git::short_url(url), &theme).font_family(theme.mono_font_family.clone()).into_any_element());
            }
            _ => {
                out.push(note(t("git.other_note"), &theme).into_any_element());
                out.push(field("git.url", &self.url_input, &theme).into_any_element());
            }
        }
        if ssh {
            out.push(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child(t("git.ssh")).into_any_element());
            match secrets::ssh_public_key(cx) {
                Some(public) => {
                    out.push(note(t("git.ssh_note"), &theme).into_any_element());
                    out.push(
                        div()
                            .p(px(8.))
                            .rounded(px(6.))
                            .bg(theme.secondary)
                            .text_size(px(11.))
                            .font_family(theme.mono_font_family.clone())
                            .line_clamp(3)
                            .child(public.clone())
                            .into_any_element(),
                    );
                    out.push(
                        div()
                            .flex()
                            .row_dir()
                            .gap(px(8.))
                            .child(plain_button("ssh-copy", t("git.ssh_copy").to_string(), &theme).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(public.clone()));
                                    this.error = None;
                                    cx.notify();
                                },
                            )))
                            .child(
                                plain_button("ssh-delete", t("git.ssh_delete").to_string(), &theme)
                                    .on_click(cx.listener(|_, _, _, cx| secrets::delete_ssh_key(cx))),
                            )
                            .into_any_element(),
                    );
                }
                None => {
                    out.push(field("git.ssh_passphrase", &self.passphrase, &theme).into_any_element());
                    out.push(
                        div()
                            .flex()
                            .row_dir()
                            .gap(px(8.))
                            .child(
                                plain_button("ssh-create", t("git.ssh_create").to_string(), &theme)
                                    .on_click(cx.listener(|this, _, _, cx| this.create_ssh_key(cx))),
                            )
                            .child(
                                plain_button("ssh-paste", t("git.ssh_paste").to_string(), &theme)
                                    .on_click(cx.listener(|this, _, _, cx| this.paste_ssh_key(cx))),
                            )
                            .into_any_element(),
                    );
                }
            }
            out.push(note(t("git.setup.ssh_system"), &theme).into_any_element());
        } else {
            out.push(field("git.username", &self.username, &theme).into_any_element());
            out.push(field("git.token", &self.token, &theme).into_any_element());
            out.push(note(t("git.setup.token_note"), &theme).into_any_element());
        }
        let label = match self.kind {
            SetupKind::SignIn { .. } => t("git.setup.save"),
            SetupKind::Connect(_) => t("git.setup.connect"),
            SetupKind::Clone => t("git.setup.continue"),
        };
        let disabled = url.is_empty() || Self::working(cx);
        out.push(
            div()
                .flex()
                .justify_end()
                .child(
                    primary_button("other-continue", label.to_string(), disabled, &theme)
                        .on_click(cx.listener(|this, _, _, cx| this.other_server(cx))),
                )
                .into_any_element(),
        );
        out
    }

    fn render_destination(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        if let Some(name) = self.pending_folder_name.take() {
            self.folder_name.update(cx, |i, cx| i.set_value(name, window, cx));
        }
        let working = Self::working(cx);
        vec![
            note(git::short_url(&self.url), &theme).font_family(theme.mono_font_family.clone()).into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(12.)).text_color(theme.muted_foreground).child(t("git.setup.where")))
                .child(
                    div()
                        .flex()
                        .row_dir()
                        .items_center()
                        .gap(px(8.))
                        .child(Icon::new(IconName::Folder).size(px(14.)).flex_none().text_color(theme.muted_foreground))
                        .child(div().flex_1().min_w_0().truncate().text_size(px(13.)).child(tilde(&self.parent)))
                        .child(
                            link("setup-choose", t("git.setup.choose").to_string(), &theme)
                                .on_click(cx.listener(|this, _, _, cx| this.choose_parent(cx))),
                        ),
                )
                .into_any_element(),
            field("git.github.new_name", &self.folder_name, &theme).into_any_element(),
            div()
                .flex()
                .justify_end()
                .child(
                    primary_button("setup-clone", t("git.setup.clone").to_string(), working, &theme)
                        .on_click(cx.listener(|this, _, _, cx| this.clone_now(cx))),
                )
                .into_any_element(),
        ]
    }
}

impl Render for SyncSetup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let body = match self.step {
            Step::Source => self.render_source(cx),
            Step::GitHub => self.render_github(cx),
            Step::Other => self.render_other(cx),
            Step::Destination => self.render_destination(window, cx),
        };
        let working = Self::working(cx);
        let progress = Hub::get(cx).setup.clone();
        let can_go_back = !working
            && match self.kind {
                SetupKind::SignIn { .. } => false,
                _ => self.step != Step::Source,
            };
        let header = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .py(px(10.))
            .border_b_1()
            .border_color(theme.border)
            .when(can_go_back, |d| {
                d.child(
                    div()
                        .id("setup-back")
                        .flex_none()
                        .p(px(3.))
                        .rounded(px(5.))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.secondary_hover))
                        .tooltip(crate::tip::tip(t("git.setup.back"), None))
                        .on_click(cx.listener(|this, _, _, cx| this.back(cx)))
                        .child(Icon::new(crate::back_chevron()).size(px(14.))),
                )
            })
            .child(div().flex_1().min_w_0().truncate().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(self.title()))
            .when(!working, |d| {
                d.child(
                    div()
                        .id("setup-close")
                        .flex_none()
                        .p(px(3.))
                        .rounded(px(5.))
                        .cursor_pointer()
                        .text_color(theme.muted_foreground)
                        .hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground))
                        .on_click(cx.listener(|this, _, _, cx| this.dismiss(cx)))
                        .child(Icon::new(IconName::Close).size(px(14.))),
                )
            });
        let max_h = (window.viewport_size().height - px(120.)).max(px(200.));
        div()
            .id("sync-setup")
            .occlude()
            .track_focus(&self.focus)
            .w(px(520.))
            .max_h(max_h)
            .flex()
            .flex_col()
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .shadow_lg()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    this.dismiss(cx);
                    cx.stop_propagation();
                }
            }))
            .child(header)
            .child(
                div()
                    .id("sync-setup-body")
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .p(px(14.))
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(body)
                    .children(progress.map(|p| note(p, &theme)))
                    .children(
                        self.error
                            .clone()
                            .filter(|_| !working)
                            .map(|e| div().text_size(px(12.)).text_color(theme.danger).child(e)),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    // Not `super::*`: GPUI's `test` attribute would come along.
    use std::path::Path;

    use super::repo_name;

    #[test]
    fn repository_names_from_folders() {
        assert_eq!(repo_name(Path::new("/u/My Notes")), "My-Notes");
        assert_eq!(repo_name(Path::new("/u/notes.wiki")), "notes.wiki");
        assert_eq!(repo_name(Path::new("/u/Заметки")), "notes");
        assert_eq!(repo_name(Path::new("/u/Работа 2026")), "2026");
        assert_eq!(repo_name(Path::new("/u/--a  b--")), "a-b");
    }
}
