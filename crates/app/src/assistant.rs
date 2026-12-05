//! The assistant panel: a chat about the open document and one-click edits
//! (improve, fix grammar, translate…) through an AI command-line tool the
//! user already has — Claude Code, Codex, Gemini CLI or Ollama (see the `ai`
//! crate). No keys, no accounts of ours.
//!
//! An edit works on the selection, or on the whole document when nothing is
//! selected. Its answer streams into the panel first; Replace puts it in
//! the document as one undoable step.

use washi_shared::direction::Mirror as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ai::prompts::{Action, Role};
use futures::StreamExt as _;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use markdown_editor::CapturedRange;

use crate::appearance::AppSettings;
use crate::document::Document;
use crate::workspace::Workspace;

/// Assistants found on this Mac; `None` while still looking.
pub struct Providers(pub Option<Vec<ai::Provider>>);

impl Global for Providers {}

/// Look for installed assistants in the background (it asks the login shell
/// for PATH, which takes a moment).
pub fn init(cx: &mut App) {
    cx.set_global(Providers(None));
    cx.spawn(async move |cx| {
        let found = cx.background_spawn(async move { ai::detect() }).await;
        cx.update(|cx| {
            cx.set_global(Providers(Some(found)));
            cx.refresh_windows();
        });
    })
    .detach();
}

/// The assistant to use: the one picked in the settings, else the first
/// found; with the model set for its kind.
pub fn current_provider(cx: &App) -> Option<ai::Provider> {
    let found = cx.try_global::<Providers>()?.0.as_ref()?;
    let settings = AppSettings::get(cx);
    let mut provider = settings
        .ai_provider
        .as_deref()
        .and_then(|id| found.iter().find(|p| p.id() == id))
        .or_else(|| found.first())?
        .clone();
    if provider.kind != ai::Kind::Ollama
        && let Some(model) = settings.ai_models.get(provider.kind.id()).filter(|m| !m.trim().is_empty())
    {
        provider.model = Some(model.trim().to_string());
    }
    Some(provider)
}

/// What the assistant needs from the window: the active document, its
/// text, and the selection (as Markdown, with a capture to replace it by).
pub struct DocContext {
    pub doc: Entity<Document>,
    pub source: String,
    pub selection: Option<(String, CapturedRange)>,
    pub source_mode: bool,
}

/// Where an edit's answer goes.
#[derive(Clone)]
enum Target {
    Selection(CapturedRange),
    Document,
    /// A new untitled tab (slides made from the text).
    NewTab,
}

#[derive(Clone)]
struct Edit {
    doc: WeakEntity<Document>,
    target: Target,
    /// The text sent; `Continue` puts the answer after it.
    original: String,
    appends: bool,
}

struct Message {
    role: Role,
    text: String,
    done: bool,
    error: Option<String>,
    edit: Option<Edit>,
    applied: bool,
}

enum Update {
    Text(String),
    Done(Result<String, ai::Error>),
}

struct Job {
    cancel: Arc<AtomicBool>,
    _task: Task<()>,
}

pub struct Assistant {
    workspace: WeakEntity<Workspace>,
    messages: Vec<Message>,
    input: Entity<TextareaState>,
    job: Option<Job>,
    languages_open: bool,
    scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

/// Translation targets: Washi's languages, by their English names for the
/// prompt.
const TRANSLATE_TO: &[(&str, &str)] = &[
    ("en", "English"),
    ("ar", "Arabic"),
    ("ca", "Catalan"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("de", "German"),
    ("el", "Greek"),
    ("es", "Spanish"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("he", "Hebrew"),
    ("hi", "Hindi"),
    ("hr", "Croatian"),
    ("hu", "Hungarian"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("ms", "Malay"),
    ("nb", "Norwegian Bokmål"),
    ("nl", "Dutch"),
    ("pl", "Polish"),
    ("pt-BR", "Brazilian Portuguese"),
    ("pt-PT", "European Portuguese"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("sk", "Slovak"),
    ("sv", "Swedish"),
    ("th", "Thai"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("vi", "Vietnamese"),
    ("zh-Hans", "Simplified Chinese"),
    ("zh-Hant", "Traditional Chinese"),
];

fn action_label(action: &Action) -> String {
    match action {
        Action::Improve => t("ai.action.improve").into(),
        Action::FixGrammar => t("ai.action.fix_grammar").into(),
        Action::Simplify => t("ai.action.simplify").into(),
        Action::Shorter => t("ai.action.shorter").into(),
        Action::Longer => t("ai.action.longer").into(),
        Action::Formal => t("ai.action.formal").into(),
        Action::Friendly => t("ai.action.friendly").into(),
        Action::Reformat => t("ai.action.reformat").into(),
        Action::Summarize => t("ai.action.summarize").into(),
        Action::Continue => t("ai.action.continue").into(),
        Action::Translate(language) => {
            let native = TRANSLATE_TO
                .iter()
                .find(|(_, english)| english == language)
                .and_then(|(code, _)| l10n::LANGUAGES.iter().find(|(c, _)| c == code))
                .map_or(language.as_str(), |(_, native)| native);
            tf("ai.action.translate_to", &[("language", &native)])
        }
        Action::Custom(text) => text.clone(),
        Action::Slides => t("ai.action.slides").into(),
    }
}

impl Assistant {
    pub fn new(workspace: WeakEntity<Workspace>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextareaState::new(window, cx).placeholder(t("ai.placeholder")).auto_grow(1, 8));
        let subscription = cx.subscribe_in(&input, window, |this, input, event: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { shift: false, secondary: false } = event {
                let text = input.read(cx).value().trim().to_string();
                input.update(cx, |input, cx| input.set_value("", window, cx));
                if !text.is_empty() {
                    this.ask(text, cx);
                }
            }
        });
        Self {
            workspace,
            messages: Vec::new(),
            input,
            job: None,
            languages_open: false,
            scroll: ScrollHandle::new(),
            _subscriptions: vec![subscription],
        }
    }

    pub fn input(&self) -> Entity<TextareaState> {
        self.input.clone()
    }

    fn context(&self, cx: &mut Context<Self>) -> Option<DocContext> {
        self.workspace.upgrade().and_then(|w| w.read(cx).assistant_context(cx))
    }

    fn running(&self) -> bool {
        self.job.is_some()
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
        if let Some(last) = self.messages.last_mut()
            && !last.done
        {
            last.done = true;
            if last.text.is_empty() {
                last.error = Some(t("ai.stopped").into());
            }
        }
        cx.notify();
    }

    /// A question about the document.
    fn ask(&mut self, question: String, cx: &mut Context<Self>) {
        let source = self.context(cx).map(|c| c.source).unwrap_or_default();
        let history: Vec<(Role, String)> = self
            .messages
            .iter()
            .filter(|m| m.done && m.error.is_none() && m.edit.is_none() && !m.text.is_empty())
            .map(|m| (m.role, m.text.clone()))
            .collect();
        let request = ai::prompts::chat(&source, &history, &question);
        self.start(request, question, None, cx);
    }

    /// An edit of the selection (or the whole document).
    fn transform(&mut self, action: Action, cx: &mut Context<Self>) {
        self.languages_open = false;
        let Some(ctx) = self.context(cx) else { return };
        if ctx.source_mode {
            self.push_error(t("ai.wysiwyg_only").into(), cx);
            return;
        }
        let (text, target, scope) = match ctx.selection {
            Some((text, capture)) => (text, Target::Selection(capture), t("ai.scope.selection")),
            None => (ctx.source.clone(), Target::Document, t("ai.scope.document")),
        };
        if text.trim().is_empty() {
            self.push_error(t("ai.empty_document").into(), cx);
            return;
        }
        let request = ai::prompts::transform(&action, &text, &ctx.source);
        // Slides go to a tab of their own; the text stays as it is.
        let target = if action == Action::Slides { Target::NewTab } else { target };
        let edit = Edit {
            doc: ctx.doc.downgrade(),
            target,
            original: text,
            appends: action.appends(),
        };
        let label = format!("{} · {scope}", action_label(&action));
        // A summary is an answer to read, not a change to the text.
        let edit = (action != Action::Summarize).then_some(edit);
        self.start(request, label, edit, cx);
    }

    fn push_error(&mut self, error: String, cx: &mut Context<Self>) {
        self.messages.push(Message {
            role: Role::Assistant,
            text: String::new(),
            done: true,
            error: Some(error),
            edit: None,
            applied: false,
        });
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    fn start(&mut self, request: ai::Request, shown: String, edit: Option<Edit>, cx: &mut Context<Self>) {
        self.stop(cx);
        let Some(provider) = current_provider(cx) else {
            self.push_error(t("ai.none_found").into(), cx);
            return;
        };
        self.messages.push(Message {
            role: Role::User,
            text: shown,
            done: true,
            error: None,
            edit: None,
            applied: false,
        });
        let original = edit.as_ref().map(|e| e.original.clone());
        self.messages.push(Message {
            role: Role::Assistant,
            text: String::new(),
            done: false,
            error: None,
            edit,
            applied: false,
        });
        let ix = self.messages.len() - 1;
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<Update>();
        let flag = cancel.clone();
        std::thread::spawn(move || {
            let result = ai::run(&provider, &request, &flag, |text| {
                let _ = tx.unbounded_send(Update::Text(text.to_string()));
            });
            let _ = tx.unbounded_send(Update::Done(result));
        });
        let task = cx.spawn(async move |this, cx| {
            while let Some(update) = rx.next().await {
                let finished = matches!(update, Update::Done(_));
                let alive = this.update(cx, |this, cx| {
                    let Some(message) = this.messages.get_mut(ix) else { return };
                    if message.done {
                        return; // stopped
                    }
                    match update {
                        Update::Text(text) => message.text.push_str(&text),
                        Update::Done(Ok(full)) => {
                            message.text = match &original {
                                Some(original) => ai::prompts::clean_answer_for(&full, original),
                                None => full,
                            };
                            message.done = true;
                        }
                        Update::Done(Err(ai::Error::Cancelled)) => message.done = true,
                        Update::Done(Err(e)) => {
                            message.done = true;
                            message.error = Some(e.to_string());
                        }
                    }
                    if finished {
                        this.job = None;
                    }
                    this.scroll.scroll_to_bottom();
                    cx.notify();
                });
                if alive.is_err() || finished {
                    break;
                }
            }
        });
        self.job = Some(Job { cancel, _task: task });
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    /// Put an edit's answer into its document.
    fn apply(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(message) = self.messages.get(ix) else { return };
        let Some(edit) = message.edit.clone() else { return };
        if let Target::NewTab = edit.target {
            let text = message.text.clone();
            if self.workspace.update(cx, |ws, cx| ws.new_tab_with(&text, window, cx)).is_ok() {
                self.messages[ix].applied = true;
            }
            cx.notify();
            return;
        }
        let Some(doc) = edit.doc.upgrade() else { return };
        let text = if edit.appends {
            let joint = if edit.original.contains('\n') { "\n\n" } else { " " };
            format!("{}{joint}{}", edit.original.trim_end(), message.text.trim())
        } else {
            message.text.clone()
        };
        let editor = doc.read(cx).editor.clone();
        let applied = match &edit.target {
            Target::Selection(capture) => {
                editor.update(cx, |state, cx| state.replace_captured_markdown(capture, &text, cx)).is_ok()
            }
            Target::Document => {
                editor.update(cx, |state, cx| state.replace_all_markdown(&text, cx));
                true
            }
            Target::NewTab => false,
        };
        if applied {
            self.messages[ix].applied = true;
        } else {
            self.messages[ix].error = Some(t("ai.stale").into());
        }
        cx.notify();
    }

    /// Put an answer at the caret (replacing the selection, if any).
    fn insert(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(text) = self.messages.get(ix).map(|m| m.text.clone()) else { return };
        let Some(ctx) = self.context(cx) else { return };
        if ctx.source_mode {
            self.push_error(t("ai.wysiwyg_only").into(), cx);
            return;
        }
        let editor = ctx.doc.read(cx).editor.clone();
        let done = editor.update(cx, |state, cx| {
            let capture = state.capture_selection().or_else(|_| state.capture_caret())?;
            state.replace_captured_markdown(&capture, &text, cx)
        });
        if done.is_ok() {
            self.messages[ix].applied = true;
        }
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.stop(cx);
        self.messages.clear();
        cx.notify();
    }
}

fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, theme: &gpui_kit::component::Theme) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(9.))
        .py(px(3.))
        .rounded(px(7.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .text_size(px(12.))
        .cursor_pointer()
        .hover(|s| s.bg(theme.secondary_hover))
        .child(label.into())
}

fn small_button(id: impl Into<ElementId>, label: &'static str, primary: bool, theme: &gpui_kit::component::Theme) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(8.))
        .py(px(2.))
        .rounded(px(6.))
        .text_size(px(12.))
        .cursor_pointer()
        .when(primary, |d| d.bg(theme.primary).text_color(theme.primary_foreground).hover(|s| s.bg(theme.primary_hover)))
        .when(!primary, |d| {
            d.border_1().border_color(theme.border).hover(|s| s.bg(theme.secondary_hover))
        })
        .child(label)
}

impl Render for Assistant {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let detecting = cx.try_global::<Providers>().is_none_or(|p| p.0.is_none());
        let provider = current_provider(cx);
        let provider_label = match (&provider, detecting) {
            (Some(p), _) => p.label(),
            (None, true) => t("ai.detecting").into(),
            (None, false) => t("ai.none_short").into(),
        };

        let header = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(6.))
            .h(px(36.))
            .px(px(12.))
            .flex_none()
            .child(Icon::new(IconName::Sparkles).size(px(15.)).text_color(theme.link))
            .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(t("ai.title")))
            .child(
                div()
                    .id("ai-provider")
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(11.5))
                    .text_color(theme.muted_foreground)
                    .cursor_pointer()
                    .tooltip(crate::tip::tip(t("ai.choose"), Some(Box::new(crate::actions::OpenSettings))))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::OpenSettings), cx))
                    .child(provider_label),
            )
            .when(!self.messages.is_empty(), |d| {
                d.child(
                    div()
                        .id("ai-clear")
                        .p(px(4.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.secondary_hover))
                        .tooltip(crate::tip::tip(t("ai.clear"), None))
                        .on_click(cx.listener(|this, _, _, cx| this.clear(cx)))
                        .child(Icon::new(IconName::Trash).size(px(14.)).text_color(theme.muted_foreground)),
                )
            })
            .child(
                div()
                    .id("ai-close")
                    .p(px(4.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.secondary_hover))
                    .tooltip(crate::tip::tip(t("ai.hide"), Some(Box::new(crate::actions::ToggleAssistant))))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::ToggleAssistant), cx))
                    .child(Icon::new(IconName::X).size(px(14.)).text_color(theme.muted_foreground)),
            );

        let actions = [
            Action::Improve,
            Action::FixGrammar,
            Action::Simplify,
            Action::Shorter,
            Action::Longer,
            Action::Formal,
            Action::Friendly,
            Action::Reformat,
            Action::Summarize,
            Action::Continue,
            Action::Slides,
        ];
        let mut chips = div().flex().row_dir().flex_wrap().gap(px(5.)).px(px(12.)).pb(px(8.)).flex_none();
        for (ix, action) in actions.into_iter().enumerate() {
            let label = action_label(&action);
            chips = chips.child(
                chip(("ai-action", ix), label, &theme)
                    .on_click(cx.listener(move |this, _, _, cx| this.transform(action.clone(), cx))),
            );
        }
        chips = chips.child(
            chip("ai-translate", t("ai.action.translate"), &theme)
                .when(self.languages_open, |d| d.bg(theme.secondary))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.languages_open = !this.languages_open;
                    cx.notify();
                })),
        );
        let languages = self.languages_open.then(|| {
            let mut list = div().flex().row_dir().flex_wrap().gap(px(4.)).px(px(12.)).pb(px(8.)).flex_none();
            for (ix, (code, english)) in TRANSLATE_TO.iter().enumerate() {
                let native = l10n::LANGUAGES.iter().find(|(c, _)| c == code).map_or(*english, |(_, n)| n);
                let english = english.to_string();
                list = list.child(
                    chip(("ai-lang", ix), native, &theme)
                        .on_click(cx.listener(move |this, _, _, cx| this.transform(Action::Translate(english.clone()), cx))),
                );
            }
            list
        });

        let mut thread = div()
            .id("ai-thread")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(12.))
            .py(px(8.))
            .flex()
            .flex_col()
            .gap(px(10.));
        if self.messages.is_empty() {
            let hint = if provider.is_none() && !detecting { t("ai.none_found") } else { t("ai.hint") };
            thread = thread.child(div().text_size(px(12.5)).text_color(theme.muted_foreground).child(hint));
        }
        let last = self.messages.len().saturating_sub(1);
        for (ix, message) in self.messages.iter().enumerate() {
            match message.role {
                Role::User => {
                    thread = thread.child(
                        div().flex().row_dir().justify_e().child(
                            div()
                                .max_w(px(260.))
                                .px(px(10.))
                                .py(px(6.))
                                .rounded(px(10.))
                                .bg(theme.secondary)
                                .text_size(px(13.))
                                .child(message.text.clone()),
                        ),
                    );
                }
                Role::Assistant => {
                    let mut body = div().flex().flex_col().gap(px(6.)).text_size(px(13.));
                    if !message.text.is_empty() {
                        body = body.child(TextView::markdown(("ai-answer", ix), message.text.clone()).selectable(true));
                    } else if !message.done {
                        body = body.child(div().text_color(theme.muted_foreground).child(t("ai.thinking")));
                    }
                    if let Some(error) = &message.error {
                        body = body.child(div().text_color(theme.danger).text_size(px(12.)).child(error.clone()));
                        // Most failures are fixed there: another assistant or model.
                        if message.edit.is_some() || message.text.is_empty() {
                            body = body.child(
                                div()
                                    .id(("ai-settings", ix))
                                    .text_size(px(12.))
                                    .text_color(theme.link)
                                    .cursor_pointer()
                                    .on_click(|_, window, cx| {
                                        window.dispatch_action(Box::new(crate::actions::OpenSettings), cx)
                                    })
                                    .child(t("menu.app.settings")),
                            );
                        }
                    }
                    if message.done && message.error.is_none() && !message.text.is_empty() {
                        let mut buttons = div().flex().row_dir().gap(px(6.)).items_center();
                        if message.applied {
                            let done = match message.edit.as_ref().map(|e| &e.target) {
                                Some(Target::NewTab) => t("ai.opened_in_tab"),
                                _ => t("ai.applied"),
                            };
                            buttons = buttons.child(
                                div().text_size(px(12.)).text_color(theme.muted_foreground).child(done),
                            );
                        } else if let Some(edit) = &message.edit {
                            let label = match edit.target {
                                Target::NewTab => t("ai.open_in_tab"),
                                _ if edit.appends => t("ai.insert_after"),
                                _ => t("ai.replace"),
                            };
                            buttons = buttons.child(
                                small_button(("ai-apply", ix), label, true, &theme)
                                    .on_click(cx.listener(move |this, _, window, cx| this.apply(ix, window, cx))),
                            );
                        } else {
                            buttons = buttons.child(
                                small_button(("ai-insert", ix), t("ai.insert"), false, &theme)
                                    .on_click(cx.listener(move |this, _, _, cx| this.insert(ix, cx))),
                            );
                        }
                        let text = message.text.clone();
                        buttons = buttons.child(
                            small_button(("ai-copy", ix), t("ai.copy"), false, &theme)
                                .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))),
                        );
                        body = body.child(buttons);
                    }
                    if ix == last && !message.done {
                        body = body.child(
                            small_button("ai-stop", t("ai.stop"), false, &theme)
                                .w(px(64.))
                                .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                        );
                    }
                    thread = thread.child(body);
                }
            }
        }

        let composer = div()
            .flex()
            .row_dir()
            .items_end()
            .gap(px(6.))
            .m(px(10.))
            .p(px(6.))
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .flex_none()
            .child(div().flex_1().min_w_0().child(Textarea::new(&self.input).appearance(false).text_size(px(13.))))
            .child(
                div()
                    .id("ai-send")
                    .p(px(5.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .bg(theme.primary)
                    .hover(|s| s.bg(theme.primary_hover))
                    .when(self.running(), |d| d.bg(theme.secondary))
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.running() {
                            this.stop(cx);
                            return;
                        }
                        let text = this.input.read(cx).value().trim().to_string();
                        this.input.update(cx, |input, cx| input.set_value("", window, cx));
                        if !text.is_empty() {
                            this.ask(text, cx);
                        }
                    }))
                    .child(
                        Icon::new(if self.running() { IconName::Square } else { IconName::ArrowUp })
                            .size(px(14.))
                            .text_color(if self.running() { theme.foreground } else { theme.primary_foreground }),
                    ),
            );

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .child(header)
            .child(chips)
            .children(languages)
            .child(div().h(px(1.)).flex_none().bg(theme.border))
            .child(thread)
            .child(composer)
    }
}
