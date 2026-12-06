//! The Settings screen, with its lists (language, font, quotes) and the
//! git pages: GitHub (sign in, pick or create a repository) and the manual
//! setup (any server, with an access token or an SSH key).

use crate::ui::Mirror as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use note_core::settings::{Settings, THEME_DARK, THEME_LIGHT, THEME_SYSTEM};

use crate::settings::{GitAuth, GitRepo, MobilePrefs, Prefs, Storage};
use crate::sync::SyncState;
use crate::ui::{self, ButtonKind};

pub enum SettingsEvent {
    Close,
    /// A setting changed: theme, language, typing…
    Changed,
}

impl EventEmitter<SettingsEvent> for SettingsView {}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Main,
    Language,
    Font,
    Quotes,
    /// GitHub, or the repository in use.
    Git,
    /// Any server, by address.
    GitManual,
}

impl Page {
    fn parent(self) -> Option<Page> {
        match self {
            Page::Main => None,
            Page::GitManual => Some(Page::Git),
            _ => Some(Page::Main),
        }
    }
}

struct GitForm {
    auth: GitAuth,
    url: Entity<InputState>,
    branch: Entity<InputState>,
    username: Entity<InputState>,
    token: Entity<InputState>,
    passphrase: Entity<InputState>,
    name: Entity<InputState>,
    email: Entity<InputState>,
    /// GitHub: the filter over the repositories and the new one's name.
    filter: Entity<InputState>,
    new_name: Entity<InputState>,
    /// The "new repository" rows are open.
    creating: bool,
    private: bool,
}

pub struct SettingsView {
    page: Page,
    git: Option<GitForm>,
    scroll: ScrollHandle,
}

const QUOTES: [&str; 5] = ["auto", "curly", "guillemets", "low", "straight"];

/// site/privacy.html, the same page the App Store and Google Play listings link to.
const PRIVACY_POLICY_URL: &str = "https://alexrett.github.io/washi/privacy/";
/// The public contact the store listings and the privacy policy give.
const CONTACT_URL: &str = "mailto:alex@malikov.tech?subject=Washi";

fn quotes_label(style: &str) -> String {
    match style {
        "auto" => t("settings.quotes.auto").to_string(),
        "straight" => t("settings.quotes.straight").to_string(),
        "curly" => "“ ”".into(),
        "guillemets" => "« »".into(),
        "low" => "„ “".into(),
        other => other.to_string(),
    }
}

impl SettingsView {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { page: Page::Main, git: None, scroll: ScrollHandle::new() }
    }

    fn change(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Settings, &mut MobilePrefs)) {
        Prefs::update(cx, f);
        cx.emit(SettingsEvent::Changed);
        cx.notify();
    }

    /// Show the Git page (the store screenshots' scene).
    pub fn open_git(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go(Page::Git, window, cx);
    }

    fn go(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(page, Page::Git | Page::GitManual) && self.git.is_none() {
            let repo = Prefs::get(cx).mobile.git.clone().unwrap_or_default();
            let field = |value: String, placeholder: &'static str, masked: bool, window: &mut Window, cx: &mut Context<Self>| {
                cx.new(|cx| InputState::new(window, cx).placeholder(t(placeholder)).masked(masked).default_value(value))
            };
            let auth = if repo.url.is_empty() { GitAuth::Token } else { repo.auth };
            self.git = Some(GitForm {
                auth,
                url: field(repo.url, url_placeholder(auth), false, window, cx),
                branch: field(repo.branch, "mobile.git.branch_placeholder", false, window, cx),
                username: field(repo.username, "mobile.git.username_placeholder", false, window, cx),
                token: field(String::new(), crate::ui::on_device("mobile.git.token_placeholder"), true, window, cx),
                passphrase: field(String::new(), "mobile.git.ssh_passphrase_placeholder", true, window, cx),
                name: field(repo.author_name, "mobile.git.author_placeholder", false, window, cx),
                email: field(repo.author_email, "mobile.git.email_placeholder", false, window, cx),
                filter: field(String::new(), "mobile.github.filter", false, window, cx),
                new_name: field("notes".into(), "mobile.github.new_name", false, window, cx),
                creating: false,
                private: true,
            });
        }
        if page == Page::Git {
            let prefs = Prefs::get(cx);
            let ready = prefs.git_dir().is_some_and(|d| gitsync::is_repo(&d));
            let github = crate::github::state(cx);
            if !ready && prefs.mobile.github.is_some() && github.repos.is_none() && !github.loading {
                crate::github::load_repos(cx);
            }
        }
        window.blur(cx);
        self.page = page;
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    /// Back to the notes, from any page.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.blur(cx);
        cx.emit(SettingsEvent::Close);
    }

    pub(crate) fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.blur(cx);
        match self.page.parent() {
            None => cx.emit(SettingsEvent::Close),
            Some(parent) => {
                self.page = parent;
                self.scroll.set_offset(point(px(0.), px(0.)));
                cx.notify();
            }
        }
    }

    /// The repository as the form has it, and a new token to keep.
    fn form_repo(&self, cx: &App) -> Option<(GitRepo, Option<String>)> {
        let form = self.git.as_ref()?;
        let value = |input: &Entity<InputState>| input.read(cx).value().trim().to_string();
        let url = value(&form.url);
        if url.is_empty() {
            return None;
        }
        let old = Prefs::get(cx).mobile.git.clone();
        let same = old.as_ref().filter(|o| o.url == url);
        let ssh = form.auth == GitAuth::Ssh;
        let repo = GitRepo {
            folder: same.map(|o| o.folder.clone()).unwrap_or_else(|| free_folder(&url)),
            github: same.and_then(|o| o.github.clone()).filter(|_| !ssh),
            auth: form.auth,
            url,
            branch: value(&form.branch),
            username: if ssh { String::new() } else { value(&form.username) },
            author_name: value(&form.name),
            author_email: value(&form.email),
            auto_sync: old.map(|o| o.auto_sync).unwrap_or(true),
        };
        let token = Some(value(&form.token)).filter(|t| !t.is_empty() && !ssh);
        Some((repo, token))
    }

    fn connect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.blur(cx);
        let Some((repo, token)) = self.form_repo(cx) else { return };
        if repo.auth == GitAuth::Ssh && !crate::sync::has_ssh_key(cx) {
            SyncState::say(cx, t("mobile.git.ssh_needed"));
            cx.notify();
            return;
        }
        let dir = crate::settings::local_dir().join(&repo.folder);
        // Already cloned here: keep it, with the new details.
        if gitsync::is_repo(&dir) {
            if let Some(token) = &token {
                crate::sync::save_token(&repo, token, cx).detach();
            }
            self.change(cx, |_, mobile| {
                mobile.git = Some(repo);
                mobile.storage = Storage::Git;
            });
            return;
        }
        crate::sync::clone(repo, token, cx);
        cx.notify();
    }

    fn set_auth(&mut self, auth: GitAuth, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.git.as_mut() else { return };
        form.auth = auth;
        let placeholder = t(url_placeholder(auth));
        form.url.update(cx, |input, cx| input.set_placeholder(placeholder, window, cx));
        cx.notify();
    }

    fn paste_ssh_key(&mut self, cx: &mut Context<Self>) {
        let text = crate::ios::pasteboard_text().unwrap_or_default();
        let passphrase = self.git.as_ref().map(|f| f.passphrase.read(cx).value().to_string()).unwrap_or_default();
        if !crate::sync::import_ssh_key(&text, &passphrase, cx) {
            SyncState::say(cx, t("mobile.git.ssh_not_key"));
        }
        cx.notify();
    }

    /// The main page's sections: storage, appearance, typing, Markdown,
    /// about. In a spread the row whose page is open on the right is marked.
    /// The main page. `fold`: the device folds, so the list can be set to
    /// run up to the fold.
    fn render_main(&mut self, spread: bool, fold: bool, cx: &mut Context<Self>) -> MainSections {
        let theme = cx.theme().clone();
        let open = spread.then_some(self.page);
        let mark = theme.primary.opacity(0.12);
        let prefs = Prefs::get(cx);
        let settings = prefs.settings.clone();
        let mobile = prefs.mobile.clone();
        let icloud = crate::sync::icloud_dir(cx);
        let icloud_known = crate::sync::icloud_known(cx);
        let git_ready = prefs.git_dir().is_some_and(|d| gitsync::is_repo(&d));
        let switch = |id: &'static str, on: bool, set: fn(&mut Settings, bool), cx: &mut Context<Self>| {
            Switch::new(id)
                .checked(on)
                .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                    let checked = *checked;
                    this.change(cx, |s, _| set(s, checked));
                }))
                .into_any_element()
        };
        // Where notes are kept.
        let storage_row = |id: &'static str, label: &'static str, storage: Storage, enabled: bool, cx: &mut Context<Self>| {
            ui::row(id, t(label), ui::check(mobile.storage == storage, &theme))
                .when(!enabled, |d| d.opacity(0.45))
                .when(enabled, |d| {
                    d.on_click(cx.listener(move |this, _, _, cx| {
                        this.change(cx, |_, m| m.storage = storage);
                    }))
                })
                .into_any_element()
        };
        // Android has no iCloud: the row isn't there at all.
        let has_icloud = cfg!(target_os = "ios");
        let icloud_footer = match (icloud_known, icloud.is_some()) {
            (true, false) if has_icloud => Some(t(crate::ui::on_device("mobile.icloud_unavailable")).into()),
            _ => None,
        };
        let storage = ui::section(
            Some(t("mobile.storage").into()),
            icloud_footer,
            [
                Some(storage_row("storage-local", crate::ui::on_device("mobile.storage.local"), Storage::Local, true, cx)),
                has_icloud.then(|| storage_row("storage-icloud", "mobile.storage.icloud", Storage::ICloud, icloud.is_some(), cx)),
                Some(ui::row(
                    "storage-git",
                    t("mobile.storage.git"),
                    Some(
                        div()
                            .flex()
                            .row_dir()
                            .items_center()
                            .gap(px(8.))
                            .children(ui::check(mobile.storage == Storage::Git, &theme))
                            .child(ui::disclosure(mobile.git.as_ref().map(|g| g.folder.clone()).unwrap_or_default(), &theme))
                            .into_any_element(),
                    ),
                )
                // The section's last row: the mark keeps its rounded corners.
                .when(matches!(open, Some(Page::Git | Page::GitManual)), |d| d.bg(mark).rounded_b(px(12.)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if git_ready && Prefs::get(cx).mobile.storage != Storage::Git {
                        this.change(cx, |_, m| m.storage = Storage::Git);
                    } else {
                        this.go(Page::Git, window, cx);
                    }
                }))
                .into_any_element()),
            ]
            .into_iter()
            .flatten()
            .collect(),
            &theme,
        );
        // Theme as three chips.
        let mut themes = div().flex().row_dir().gap(px(6.));
        for (id, value, label) in [
            ("theme-system", THEME_SYSTEM, "settings.theme.system"),
            ("theme-light", THEME_LIGHT, "settings.theme.light"),
            ("theme-dark", THEME_DARK, "settings.theme.dark"),
        ] {
            let on = settings.theme == value || (value == THEME_SYSTEM && ![THEME_LIGHT, THEME_DARK].contains(&settings.theme.as_str()));
            themes = themes.child(ui::chip(id, t(label), on, &theme).on_click(cx.listener(move |this, _, _, cx| {
                this.change(cx, |s, _| s.theme = value.into());
            })));
        }
        let size = settings.font_size;
        let stepper = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(4.))
            .child(ui::icon_button("size-down", "minus", theme.primary).on_click(cx.listener(move |this, _, _, cx| {
                this.change(cx, |s, _| s.font_size = (size - 1.).max(12.));
            })))
            .child(div().w(px(36.)).text_center().text_size(px(17.)).child(format!("{size:.0}")))
            .child(ui::icon_button("size-up", "plus", theme.primary).on_click(cx.listener(move |this, _, _, cx| {
                this.change(cx, |s, _| s.font_size = (size + 1.).min(28.));
            })))
            .into_any_element();
        let language = settings
            .language
            .as_deref()
            .and_then(|code| l10n::LANGUAGES.iter().find(|(c, _)| *c == code).map(|(_, name)| name.to_string()))
            .unwrap_or_else(|| t("settings.language.system").to_string());
        let font = settings.font_family.clone().unwrap_or_else(|| t("settings.font.system").to_string());
        let appearance = ui::section(
            Some(t("settings.group.appearance").into()),
            None,
            vec![
                // The three choices take the width: the label goes above them.
                div()
                    .id("theme")
                    .px(px(16.))
                    .py(px(10.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(div().text_size(px(17.)).child(t("settings.theme")))
                    .child(themes.flex_wrap())
                    .into_any_element(),
                ui::row("font-size", t("settings.font_size"), Some(stepper)).into_any_element(),
                ui::row("font", t("settings.font"), Some(ui::disclosure(font, &theme)))
                    .when(open == Some(Page::Font), |d| d.bg(mark))
                    .on_click(cx.listener(|this, _, window, cx| this.go(Page::Font, window, cx)))
                    .into_any_element(),
                ui::row("language", t("settings.language"), Some(ui::disclosure(language, &theme)))
                    .when(open == Some(Page::Language), |d| d.bg(mark).rounded_b(px(12.)))
                    .on_click(cx.listener(|this, _, window, cx| this.go(Page::Language, window, cx)))
                    .into_any_element(),
            ],
            &theme,
        );
        let typing = ui::section(
            Some(t("settings.group.typing").into()),
            Some(t("mobile.spell_note").into()),
            vec![
                ui::row("auto-pair", t("settings.auto_pair"), Some(switch("auto-pair-switch", settings.auto_pair, |s, v| s.auto_pair = v, cx))).into_any_element(),
                ui::row("smart", t("settings.smart_punctuation"), Some(switch("smart-switch", settings.smart_punctuation, |s, v| s.smart_punctuation = v, cx)))
                    .into_any_element(),
                ui::row("quotes", t("settings.quotes"), Some(ui::disclosure(quotes_label(&settings.quotes), &theme)))
                    .when(open == Some(Page::Quotes), |d| d.bg(mark))
                    .on_click(cx.listener(|this, _, window, cx| this.go(Page::Quotes, window, cx)))
                    .into_any_element(),
                ui::row("emoji", t("settings.emoji_shortcodes"), Some(switch("emoji-switch", settings.emoji_shortcodes, |s, v| s.emoji_shortcodes = v, cx)))
                    .into_any_element(),
                ui::row("spell", t("settings.spell_check"), Some(switch("spell-switch", settings.spell_check, |s, v| s.spell_check = v, cx))).into_any_element(),
            ],
            &theme,
        );
        let markdown = ui::section(
            Some(t("mobile.markdown").into()),
            Some(t("settings.subscript.description").into()),
            vec![
                ui::row("line-numbers", t("settings.code_line_numbers"), Some(switch("line-numbers-switch", settings.code_line_numbers, |s, v| s.code_line_numbers = v, cx)))
                    .into_any_element(),
                ui::row("sup", t("settings.superscript"), Some(switch("sup-switch", settings.superscript, |s, v| s.superscript = v, cx))).into_any_element(),
                ui::row("sub", t("settings.subscript"), Some(switch("sub-switch", settings.subscript, |s, v| s.subscript = v, cx))).into_any_element(),
            ],
            &theme,
        );
        let about = ui::section(
            None,
            None,
            vec![
                ui::row("version", t("mobile.version"), Some(div().text_color(theme.muted_foreground).child(env!("CARGO_PKG_VERSION")).into_any_element())).into_any_element(),
                // The App Store and Google Play both want the policy reachable inside the app.
                ui::row("privacy", t("mobile.privacy_policy"), Some(ui::disclosure("", &theme)))
                    .on_click(|_, _, cx| cx.open_url(PRIVACY_POLICY_URL))
                    .into_any_element(),
                ui::row("contact", t("mobile.contact"), Some(ui::disclosure("", &theme)))
                    .on_click(|_, _, cx| cx.open_url(CONTACT_URL))
                    .into_any_element(),
            ],
            &theme,
        );
        let layout = fold.then(|| {
            let switch = Switch::new("list-at-fold-switch").checked(mobile.list_at_fold).on_click(cx.listener(|this, checked: &bool, _, cx| {
                let checked = *checked;
                this.change(cx, |_, m| m.list_at_fold = checked);
            }));
            ui::section(
                None,
                Some(t("mobile.list_at_fold_note").into()),
                vec![ui::row("list-at-fold", t("mobile.list_at_fold"), Some(switch.into_any_element())).into_any_element()],
                &theme,
            )
            .into_any_element()
        });
        MainSections {
            storage: storage.into_any_element(),
            appearance: appearance.into_any_element(),
            layout,
            typing: typing.into_any_element(),
            markdown: markdown.into_any_element(),
            about: about.into_any_element(),
        }
    }

    fn render_choices(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let settings = Prefs::settings(cx).clone();
        let mut rows = Vec::new();
        match self.page {
            Page::Language => {
                rows.push(
                    ui::row("lang-system", t("settings.language.system"), ui::check(settings.language.is_none(), &theme))
                        .on_click(cx.listener(|this, _, _, cx| this.change(cx, |s, _| s.language = None)))
                        .into_any_element(),
                );
                for (i, (code, name)) in l10n::LANGUAGES.iter().enumerate() {
                    let code = *code;
                    rows.push(
                        ui::row(("lang", i), *name, ui::check(settings.language.as_deref() == Some(code), &theme))
                            .on_click(cx.listener(move |this, _, _, cx| this.change(cx, |s, _| s.language = Some(code.into()))))
                            .into_any_element(),
                    );
                }
            }
            Page::Font => {
                rows.push(
                    ui::row("font-system", t("settings.font.system"), ui::check(settings.font_family.is_none(), &theme))
                        .on_click(cx.listener(|this, _, _, cx| this.change(cx, |s, _| s.font_family = None)))
                        .into_any_element(),
                );
                let mut names: Vec<String> = cx.text_system().all_font_names().into_iter().filter(|n| !n.starts_with('.')).collect();
                names.sort_by_key(|n| n.to_lowercase());
                names.dedup();
                for (i, name) in names.into_iter().enumerate() {
                    let on = settings.font_family.as_deref() == Some(name.as_str());
                    let family = name.clone();
                    rows.push(
                        ui::row(("font", i), name.clone(), ui::check(on, &theme))
                            .font_family(SharedString::from(name))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let family = family.clone();
                                this.change(cx, |s, _| s.font_family = Some(family));
                            }))
                            .into_any_element(),
                    );
                }
            }
            Page::Quotes => {
                for (i, style) in QUOTES.iter().enumerate() {
                    let style = *style;
                    rows.push(
                        ui::row(("quotes", i), quotes_label(style), ui::check(settings.quotes == style, &theme))
                            .on_click(cx.listener(move |this, _, _, cx| this.change(cx, |s, _| s.quotes = style.into())))
                            .into_any_element(),
                    );
                }
            }
            _ => {}
        }
        vec![ui::section(None, None, rows, &theme).into_any_element()]
    }

    /// A labelled text field in a section.
    fn field(label: &'static str, input: &Entity<InputState>, theme: &gpui_kit::component::Theme) -> AnyElement {
        div()
            .px(px(16.))
            .py(px(8.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(div().text_size(px(13.)).text_color(theme.muted_foreground).child(t(label)))
            .child(Input::new(input).cleanable(true))
            .into_any_element()
    }

    /// A row that acts like a button: its label in the accent color.
    fn action(id: impl Into<ElementId>, icon: Option<&str>, label: impl Into<SharedString>, color: Hsla) -> Stateful<Div> {
        div()
            .id(id.into())
            .min_h(px(48.))
            .px(px(16.))
            .py(px(8.))
            .flex()
            .row_dir()
            .items_center()
            .gap(px(12.))
            .text_color(color)
            .children(icon.map(|name| ui::icon(name, 22., color)))
            .child(div().flex_1().min_w_0().text_size(px(17.)).child(label.into()))
    }

    /// What the last clone or sync said, or its progress.
    fn status_line(cx: &App) -> Option<AnyElement> {
        let theme = cx.theme();
        let state = cx.global::<SyncState>();
        let status = state.progress.clone().or(state.last.clone())?;
        Some(div().px(px(20.)).pt(px(16.)).text_size(px(15.)).text_color(theme.muted_foreground).child(status).into_any_element())
    }

    /// The Git page: the repository in use, or how to choose one.
    fn render_git(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let prefs = Prefs::get(cx);
        let ready = prefs.git_dir().is_some_and(|d| gitsync::is_repo(&d));
        match prefs.mobile.git.clone() {
            Some(repo) if ready => self.render_git_in_use(repo, cx),
            _ => self.render_git_choose(cx),
        }
    }

    fn render_git_in_use(&mut self, repo: GitRepo, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let active = Prefs::get(cx).mobile.storage == Storage::Git;
        let busy = SyncState::busy(cx);
        let value = |text: String| div().max_w(px(220.)).truncate().text_color(theme.muted_foreground).child(text).into_any_element();
        let login = match (&repo.github, repo.auth) {
            (Some(login), _) => tf("mobile.git.via_github", &[("login", login)]),
            (None, GitAuth::Ssh) => t("mobile.git.ssh").to_string(),
            (None, GitAuth::Token) => t("mobile.git.token").to_string(),
        };
        let address = repo.url.trim_start_matches("https://").trim_end_matches(".git").to_string();
        let auto = repo.auto_sync;
        let mut out = vec![
            ui::section(
                Some(t("mobile.git.repository").into()),
                None,
                vec![
                    ui::row("git-address", t("mobile.git.url"), Some(value(address))).into_any_element(),
                    ui::row("git-login", t("mobile.git.auth"), Some(value(login))).into_any_element(),
                    ui::row("git-folder", t("mobile.git.folder_label"), Some(value(repo.folder.clone()))).into_any_element(),
                ],
                &theme,
            )
            .into_any_element(),
            ui::section(
                None,
                Some(t("mobile.git.auto_sync_note").into()),
                vec![
                    ui::row(
                        "git-auto",
                        t("mobile.git.auto_sync"),
                        Some(
                            Switch::new("git-auto-switch")
                                .checked(auto)
                                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                    let checked = *checked;
                                    this.change(cx, |_, m| {
                                        if let Some(git) = m.git.as_mut() {
                                            git.auto_sync = checked;
                                        }
                                    });
                                }))
                                .into_any_element(),
                        ),
                    )
                    .into_any_element(),
                ],
                &theme,
            )
            .into_any_element(),
        ];
        out.extend(Self::status_line(cx));
        out.push(
            div()
                .px(px(16.))
                .pt(px(20.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    ui::wide_button("git-sync", if busy { t("git.busy.sync") } else { t("git.sync") }, ButtonKind::Primary, &theme)
                        .when(busy, |d| d.opacity(0.6))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            window.blur(cx);
                            if !active {
                                this.change(cx, |_, m| m.storage = Storage::Git);
                            }
                            crate::sync::sync_now(cx);
                        })),
                )
                .child(
                    ui::wide_button("git-edit", t("mobile.git.edit"), ButtonKind::Plain, &theme)
                        .on_click(cx.listener(|this, _, window, cx| this.go(Page::GitManual, window, cx))),
                )
                .child(
                    ui::wide_button("git-disconnect", t("mobile.git.disconnect"), ButtonKind::Danger, &theme).on_click(cx.listener(|this, _, _, cx| {
                        crate::sync::disconnect(cx);
                        cx.emit(SettingsEvent::Changed);
                        this.page = Page::Main;
                        cx.notify();
                    })),
                )
                .into_any_element(),
        );
        out
    }

    /// No repository yet: GitHub first, then any other server.
    fn render_git_choose(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let account = Prefs::get(cx).mobile.github.clone();
        let github = crate::github::state(cx);
        let code = github.code.clone();
        let loading = github.loading;
        let error = github.error.clone();
        let repos = github.repos.clone();
        let busy = SyncState::busy(cx);
        let mut out = Vec::new();

        match (&account, &code) {
            (_, Some(code)) => {
                let user_code = code.user_code.clone();
                let url = code.verification_uri.clone();
                out.push(
                    ui::section(
                        Some("GitHub".into()),
                        Some(crate::github::code_hint(code).into()),
                        vec![
                            div()
                                .id("github-code")
                                .py(px(18.))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.))
                                .child(div().text_size(px(34.)).font_weight(FontWeight::SEMIBOLD).font_family(theme.mono_font_family.clone()).child(user_code.clone()))
                                .child(div().text_size(px(15.)).text_color(theme.muted_foreground).child(t("mobile.github.waiting")))
                                .into_any_element(),
                            Self::action("github-open", Some("external-link"), t("mobile.github.copy_open"), theme.primary)
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    crate::ios::set_pasteboard(&user_code, None);
                                    cx.open_url(&url);
                                }))
                                .into_any_element(),
                            Self::action("github-cancel", None, t("dialog.cancel"), theme.foreground)
                                .on_click(cx.listener(|_, _, _, cx| crate::github::cancel_sign_in(cx)))
                                .into_any_element(),
                        ],
                        &theme,
                    )
                    .into_any_element(),
                );
            }
            (None, None) => {
                let label = if loading { t("mobile.git.connecting") } else { t("mobile.github.sign_in") };
                out.push(
                    ui::section(
                        Some("GitHub".into()),
                        Some(t("mobile.github.note").into()),
                        vec![Self::action("github-sign-in", Some("github"), label, theme.primary)
                            .when(loading, |d| d.opacity(0.6))
                            .on_click(cx.listener(|_, _, _, cx| {
                                if !crate::github::state(cx).loading {
                                    crate::github::sign_in(cx);
                                }
                            }))
                            .into_any_element()],
                        &theme,
                    )
                    .into_any_element(),
                );
            }
            (Some(account), None) => {
                out.push(
                    ui::section(
                        Some("GitHub".into()),
                        None,
                        vec![Self::action("github-account", Some("github"), format!("@{}", account.login), theme.foreground)
                            .child(
                                div()
                                    .id("github-sign-out")
                                    .text_color(theme.primary)
                                    .text_size(px(17.))
                                    .child(t("mobile.github.sign_out"))
                                    .on_click(cx.listener(|_, _, _, cx| crate::github::sign_out(cx))),
                            )
                            .into_any_element()],
                        &theme,
                    )
                    .into_any_element(),
                );
                out.push(self.render_github_repos(repos, loading || busy, cx));
            }
        }
        if let Some(error) = error {
            out.push(div().px(px(32.)).pt(px(8.)).text_size(px(13.)).text_color(theme.danger).child(error).into_any_element());
        }
        out.extend(Self::status_line(cx));
        out.push(
            ui::section(
                Some(t("mobile.git.other").into()),
                Some(t("mobile.git.manual_note").into()),
                vec![ui::row("git-manual", t("mobile.git.manual"), Some(ui::disclosure("", &theme)))
                    .on_click(cx.listener(|this, _, window, cx| this.go(Page::GitManual, window, cx)))
                    .into_any_element()],
                &theme,
            )
            .into_any_element(),
        );
        out
    }

    /// The account's repositories to pick from, and a new one.
    fn render_github_repos(&mut self, repos: Option<Vec<gitsync::github::Repo>>, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let Some(form) = self.git.as_ref() else { return div().into_any_element() };
        let mut rows = Vec::new();
        if form.creating {
            let private = form.private;
            rows.push(Self::field("mobile.github.new_name", &form.new_name, &theme));
            rows.push(
                ui::row(
                    "github-private",
                    t("mobile.github.private"),
                    Some(
                        Switch::new("github-private-switch")
                            .checked(private)
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                if let Some(form) = this.git.as_mut() {
                                    form.private = *checked;
                                }
                                cx.notify();
                            }))
                            .into_any_element(),
                    ),
                )
                .into_any_element(),
            );
            rows.push(
                Self::action("github-create", Some("plus"), t("mobile.github.create"), theme.primary)
                    .when(busy, |d| d.opacity(0.6))
                    .on_click(cx.listener(|this, _, window, cx| {
                        window.blur(cx);
                        if SyncState::busy(cx) {
                            return;
                        }
                        let Some(form) = this.git.as_ref() else { return };
                        let name = form.new_name.read(cx).value().to_string();
                        crate::github::create_repo(name, form.private, cx);
                    }))
                    .into_any_element(),
            );
        } else {
            rows.push(
                Self::action("github-new", Some("plus"), t("mobile.github.new"), theme.primary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(form) = this.git.as_mut() {
                            form.creating = true;
                        }
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        match repos {
            None if crate::github::state(cx).loading => {
                rows.push(ui::row("github-loading", t("mobile.github.loading"), None).text_color(theme.muted_foreground).into_any_element())
            }
            None => rows.push(
                Self::action("github-retry", Some("refresh-cw"), t("mobile.github.retry"), theme.primary)
                    .on_click(cx.listener(|_, _, _, cx| crate::github::load_repos(cx)))
                    .into_any_element(),
            ),
            Some(repos) if repos.is_empty() => {
                rows.push(ui::row("github-empty", t("mobile.github.empty"), None).text_color(theme.muted_foreground).into_any_element())
            }
            Some(repos) => {
                if repos.len() > 6 {
                    rows.push(div().px(px(16.)).py(px(8.)).child(Input::new(&form.filter).cleanable(true)).into_any_element());
                }
                let filter = form.filter.read(cx).value().trim().to_lowercase();
                for (i, repo) in repos.into_iter().filter(|r| filter.is_empty() || r.full_name.to_lowercase().contains(&filter)).enumerate() {
                    let lock = repo.private.then(|| ui::icon("lock", 18., theme.muted_foreground).into_any_element());
                    let description = repo.description.clone().filter(|d| !d.trim().is_empty());
                    rows.push(
                        div()
                            .id(("github-repo", i))
                            .min_h(px(48.))
                            .px(px(16.))
                            .py(px(8.))
                            .flex()
                            .row_dir()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(div().text_size(px(17.)).truncate().child(repo.full_name.clone()))
                                    .children(description.map(|d| div().text_size(px(13.)).text_color(theme.muted_foreground).truncate().child(d))),
                            )
                            .children(lock)
                            .when(busy, |d| d.opacity(0.6))
                            .on_click(cx.listener(move |_, _, window, cx| {
                                window.blur(cx);
                                if !SyncState::busy(cx) {
                                    crate::github::use_repo(repo.clone(), cx);
                                }
                            }))
                            .into_any_element(),
                    );
                }
            }
        }
        ui::section(Some(t("mobile.github.pick").into()), Some(t("mobile.github.pick_note").into()), rows, &theme).into_any_element()
    }

    /// Any server: the address, how to sign in, the commit author.
    fn render_git_manual(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let Some(form) = self.git.as_ref() else { return Vec::new() };
        let prefs = Prefs::get(cx);
        let repo = prefs.mobile.git.clone();
        let ready = prefs.git_dir().is_some_and(|d| gitsync::is_repo(&d));
        let public_key = prefs.mobile.ssh_public_key.clone();
        let busy = SyncState::busy(cx);
        let auth = form.auth;

        let mut methods = div().flex().row_dir().gap(px(6.));
        for (id, value, label) in [("auth-token", GitAuth::Token, "mobile.git.token"), ("auth-ssh", GitAuth::Ssh, "mobile.git.ssh")] {
            methods = methods.child(
                ui::chip(id, t(label), auth == value, &theme).on_click(cx.listener(move |this, _, window, cx| this.set_auth(value, window, cx))),
            );
        }
        let mut out = vec![ui::section(
            Some(t("mobile.git.auth").into()),
            None,
            vec![div().px(px(16.)).py(px(10.)).child(methods).into_any_element()],
            &theme,
        )
        .into_any_element()];

        let mut fields = vec![Self::field("mobile.git.url", &form.url, &theme), Self::field("mobile.git.branch", &form.branch, &theme)];
        let note = match auth {
            GitAuth::Token => {
                fields.push(Self::field("mobile.git.username", &form.username, &theme));
                fields.push(Self::field("mobile.git.token", &form.token, &theme));
                Some(t(crate::ui::on_device("mobile.git.token_note")).into())
            }
            GitAuth::Ssh => None,
        };
        out.push(ui::section(Some(t("mobile.git.repository").into()), note, fields, &theme).into_any_element());

        if auth == GitAuth::Ssh {
            let mut rows = Vec::new();
            match &public_key {
                Some(public) => {
                    let text = if public.is_empty() { t("mobile.git.ssh_no_public").to_string() } else { public.clone() };
                    rows.push(
                        div()
                            .px(px(16.))
                            .py(px(12.))
                            .text_size(px(13.))
                            .font_family(theme.mono_font_family.clone())
                            .text_color(theme.muted_foreground)
                            .child(text)
                            .into_any_element(),
                    );
                    if !public.is_empty() {
                        let copy = public.clone();
                        rows.push(
                            Self::action("ssh-copy", Some("copy"), t("mobile.git.ssh_copy"), theme.primary)
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    crate::ios::set_pasteboard(&copy, None);
                                    SyncState::say(cx, t("mobile.git.ssh_copied"));
                                    cx.refresh_windows();
                                }))
                                .into_any_element(),
                        );
                    }
                    rows.push(
                        Self::action("ssh-delete", Some("trash"), t("mobile.git.ssh_delete"), theme.danger)
                            .on_click(cx.listener(|_, _, _, cx| crate::sync::delete_ssh_key(cx)))
                            .into_any_element(),
                    );
                }
                None => {
                    rows.push(
                        Self::action("ssh-create", Some("key-round"), t("mobile.git.ssh_create"), theme.primary)
                            .on_click(cx.listener(|_, _, _, cx| crate::sync::create_ssh_key(cx)))
                            .into_any_element(),
                    );
                    rows.push(
                        Self::action("ssh-paste", Some("clipboard-paste"), t("mobile.git.ssh_paste"), theme.primary)
                            .on_click(cx.listener(|this, _, _, cx| this.paste_ssh_key(cx)))
                            .into_any_element(),
                    );
                    rows.push(Self::field("mobile.git.ssh_passphrase", &form.passphrase, &theme));
                }
            }
            out.push(ui::section(Some(t("mobile.git.ssh").into()), Some(t("mobile.git.ssh_note").into()), rows, &theme).into_any_element());
        }

        out.push(
            ui::section(
                Some(t("mobile.git.author").into()),
                None,
                vec![Self::field("mobile.git.author_name", &form.name, &theme), Self::field("mobile.git.author_email", &form.email, &theme)],
                &theme,
            )
            .into_any_element(),
        );
        out.extend(Self::status_line(cx));
        let mut actions = div().px(px(16.)).pt(px(20.)).flex().flex_col().gap(px(10.));
        if ready {
            actions = actions.child(
                ui::wide_button("git-save", t("mobile.git.save"), ButtonKind::Primary, &theme).on_click(cx.listener(|this, _, window, cx| {
                    this.connect(window, cx);
                    this.go(Page::Git, window, cx);
                })),
            );
        } else {
            actions = actions.child(
                ui::wide_button("git-clone", if busy { t("mobile.git.cloning") } else { t("mobile.git.clone") }, ButtonKind::Primary, &theme)
                    .when(busy, |d| d.opacity(0.6))
                    .on_click(cx.listener(|this, _, window, cx| {
                        if !SyncState::busy(cx) {
                            this.connect(window, cx);
                        }
                    })),
            );
        }
        if let Some(repo) = &repo {
            actions = actions.child(
                div()
                    .px(px(4.))
                    .text_size(px(13.))
                    .text_color(theme.muted_foreground)
                    .child(tf("mobile.git.folder", &[("folder", &repo.folder)])),
            );
        }
        out.push(actions.into_any_element());
        out
    }
}

fn url_placeholder(auth: GitAuth) -> &'static str {
    match auth {
        GitAuth::Token => "mobile.git.url_placeholder",
        GitAuth::Ssh => "mobile.git.url_placeholder_ssh",
    }
}

/// A folder in Documents for a new clone of `url`, not taken yet.
pub fn free_folder(url: &str) -> String {
    let base = crate::sync::folder_for(url);
    let docs = crate::settings::local_dir();
    (1..)
        .map(|n| if n == 1 { base.clone() } else { format!("{base} {n}") })
        .find(|name| {
            let dir = docs.join(name);
            !dir.exists() || std::fs::read_dir(&dir).map(|mut d| d.next().is_none()).unwrap_or(false)
        })
        .unwrap_or(base)
}

/// The main page's sections, in reading order.
struct MainSections {
    storage: AnyElement,
    appearance: AnyElement,
    /// Only on a foldable.
    layout: Option<AnyElement>,
    typing: AnyElement,
    markdown: AnyElement,
    about: AnyElement,
}

impl MainSections {
    fn into_vec(self) -> Vec<AnyElement> {
        [Some(self.storage), Some(self.appearance), self.layout, Some(self.typing), Some(self.markdown), Some(self.about)].into_iter().flatten().collect()
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let insets = window.insets();
        let wide = ui::is_wide(window);
        let spread = ui::is_spread(window);
        let title = match self.page {
            Page::Main => t("mobile.settings"),
            Page::Language => t("settings.language"),
            Page::Font => t("settings.font"),
            Page::Quotes => t("settings.quotes"),
            Page::Git => t("mobile.storage.git"),
            Page::GitManual => t("mobile.git.other"),
        };
        // A spread keeps the main page on the left: the bar's Back always
        // leads to the notes, and an open page has its own on the right.
        let back_label = match self.page.parent() {
            None => t("mobile.notes"),
            Some(_) if spread => t("mobile.notes"),
            Some(Page::Git) => t("mobile.storage.git"),
            Some(_) => t("mobile.settings"),
        };
        let back = div()
            .id("settings-back")
            .h(px(44.))
            .pad_s(px(4.))
            .pad_e(px(8.))
            .flex()
            .row_dir()
            .items_center()
            .text_color(theme.primary)
            .text_size(px(17.))
            .child(ui::icon(ui::back_chevron(), 26., theme.primary))
            .child(back_label)
            .on_click(cx.listener(move |this, _, window, cx| {
                if spread { this.close(window, cx) } else { this.back(window, cx) }
            }))
            .into_any_element();
        let bar_title = if spread { t("mobile.settings") } else { title };
        let bar = ui::nav_bar(window, div().child(bar_title), vec![back], Vec::new(), &theme);
        let bottom = insets.ime.bottom.max(insets.safe_area.bottom) + px(32.);
        let root = div().size_full().flex().flex_col().bg(theme.background).child(bar);
        if spread {
            return root.child(self.render_spread(title, bottom, window, cx)).into_any_element();
        }
        let body = match self.page {
            Page::Main => self.render_main(false, ui::fold(window).is_some(), cx).into_vec(),
            Page::Git => self.render_git(cx),
            Page::GitManual => self.render_git_manual(cx),
            _ => self.render_choices(cx),
        };
        root.child(
            div()
                .id("settings-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                // A phone's grouped page is tinted; a tablet's fills the
                // screen in one color, edge to edge.
                .when(!wide, |d| d.bg(theme.muted.opacity(0.35)))
                .pb(bottom)
                .child(div().w_full().when(wide, |d| d.max_w(px(680.)).mx_auto()).children(body)),
        )
        .into_any_element()
    }
}

impl SettingsView {
    /// Two pages side by side: the main page's first sections on the left,
    /// the rest on the right, or the page opened from a row. On the iPhone
    /// Duo the pages meet at the fold.
    fn render_spread(&mut self, title: &str, bottom: Pixels, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let main = self.render_main(true, ui::fold(window).is_some(), cx);
        let left: Vec<AnyElement> = [Some(main.storage), Some(main.appearance), main.layout, Some(main.about)].into_iter().flatten().collect();
        let right: Vec<AnyElement> = match self.page {
            Page::Main => vec![main.typing, main.markdown],
            page => {
                let body = match page {
                    Page::Git => self.render_git(cx),
                    Page::GitManual => self.render_git_manual(cx),
                    _ => self.render_choices(cx),
                };
                let header = div()
                    .id("page-back")
                    .mt(px(12.))
                    .h(px(44.))
                    .px(px(8.))
                    .flex()
                    .row_dir()
                    .items_center()
                    .gap(px(2.))
                    .child(ui::icon(ui::back_chevron(), 26., theme.primary))
                    .child(div().min_w_0().truncate().text_size(px(22.)).font_weight(FontWeight::BOLD).child(title.to_string()))
                    .on_click(cx.listener(|this, _, window, cx| this.back(window, cx)));
                std::iter::once(header.into_any_element()).chain(body).collect()
            }
        };
        // The start page runs up to the fold and the other begins past it.
        let split = ui::fold_split(window);
        let page = |id: &'static str, children: Vec<AnyElement>| div().id(id).h_full().min_w_0().overflow_y_scroll().pb(bottom).children(children);
        let first = page("settings-left", left);
        let second = page("settings-right", right).track_scroll(&self.scroll).flex_1();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .row_dir()
            .child(match split {
                Some((width, _)) => first.w(width).flex_none(),
                None => first.flex_1(),
            })
            .when_some(split, |d, (_, gap)| d.child(div().flex_none().w(gap)))
            .child(second)
            .into_any_element()
    }
}
