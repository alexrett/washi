//! The language of the code block with the caret: a small button in the
//! block's top-right corner, and a list to pick from (type to filter; ↩
//! takes the highlighted one, or what was typed).

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::t;

/// Languages offered (highlighter names); anything else can be typed.
pub const LANGUAGES: &[&str] = &[
    "bash", "c", "cpp", "csharp", "css", "diff", "dockerfile", "elixir", "go", "graphql", "haskell", "html", "java",
    "javascript", "json", "kotlin", "latex", "lua", "makefile", "markdown", "math", "mermaid", "objective-c", "ocaml",
    "perl", "php", "powershell", "python", "r", "ruby", "rust", "scala", "scss", "sql", "swift", "toml", "tsx",
    "typescript", "xml", "yaml", "zig",
];

pub enum LangEvent {
    /// `None`: no language (plain text).
    Pick(Option<String>),
    Dismiss,
}

impl EventEmitter<LangEvent> for LangPicker {}

pub struct LangPicker {
    input: Entity<InputState>,
    /// The rows: `None` is "plain text".
    rows: Vec<Option<&'static str>>,
    selected: usize,
    scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl LangPicker {
    pub fn new(current: Option<&str>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t("code.language_placeholder")));
        input.update(cx, |i, cx| i.focus(window, cx));
        let subscriptions = vec![cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                this.filter(cx);
            }
        })];
        let mut this = Self { input, rows: Vec::new(), selected: 0, scroll: ScrollHandle::new(), _subscriptions: subscriptions };
        this.filter(cx);
        if let Some(current) = current {
            this.selected = this.rows.iter().position(|r| *r == Some(current)).unwrap_or(0);
            this.scroll.scroll_to_item(this.selected);
        }
        this
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().trim().to_lowercase();
        let mut rows: Vec<Option<&'static str>> = Vec::new();
        if query.is_empty() {
            rows.push(None);
        }
        rows.extend(LANGUAGES.iter().filter(|l| l.contains(&query)).map(|l| Some(*l)));
        rows.sort_by_key(|r| r.is_some_and(|l| !l.starts_with(&query)));
        self.rows = rows;
        self.selected = 0;
        cx.notify();
    }

    fn pick(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        let typed = self.input.read(cx).value().trim().to_lowercase();
        let lang = match index.and_then(|i| self.rows.get(i)) {
            Some(row) => row.map(str::to_string),
            None if typed.is_empty() => None,
            None => Some(typed),
        };
        cx.emit(LangEvent::Pick(lang));
    }
}

impl Render for LangPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let mut list = div().id("lang-list").track_scroll(&self.scroll).max_h(px(260.)).overflow_y_scroll().flex().flex_col().p(px(4.));
        for (i, row) in self.rows.iter().enumerate() {
            let selected = i == self.selected;
            list = list.child(
                div()
                    .id(("lang", i))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(selected, |d| d.bg(theme.accent).text_color(theme.accent_foreground))
                    .when(!selected, |d| d.hover(|s| s.bg(theme.secondary_hover)))
                    .when(row.is_none(), |d| d.text_color(if selected { theme.accent_foreground } else { theme.muted_foreground }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.pick(Some(i), cx);
                    }))
                    .child(row.map(str::to_string).unwrap_or_else(|| t("code.plain_text").to_string())),
            );
        }
        div()
            .id("lang-picker")
            .occlude()
            .w(px(220.))
            .flex()
            .flex_col()
            .rounded(px(8.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .text_size(px(13.))
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|_, _, _, cx| cx.emit(LangEvent::Dismiss)))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let n = this.rows.len().max(1);
                match event.keystroke.key.as_str() {
                    "escape" => cx.emit(LangEvent::Dismiss),
                    "enter" => {
                        let typed = this.input.read(cx).value().trim().to_string();
                        // A typed name nothing matched is taken as written.
                        let index = (!this.rows.is_empty() || typed.is_empty()).then_some(this.selected);
                        this.pick(index, cx);
                    }
                    "up" => {
                        this.selected = (this.selected + n - 1) % n;
                        this.scroll.scroll_to_item(this.selected);
                    }
                    "down" => {
                        this.selected = (this.selected + 1) % n;
                        this.scroll.scroll_to_item(this.selected);
                    }
                    _ => return,
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .child(div().p(px(6.)).border_b_1().border_color(theme.border).child(Input::new(&self.input).appearance(false)))
            .child(list)
    }
}
