//! Search every note: names first, then the text, each match with its line.

use crate::ui::Mirror as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::*;
use l10n::{t, tf};
use note_core::search::FolderResults;

use crate::ui;

pub enum SearchEvent {
    Close,
    Open { path: PathBuf, query: String },
}

impl EventEmitter<SearchEvent> for SearchView {}

pub struct SearchView {
    root: PathBuf,
    input: Entity<InputState>,
    query: String,
    /// Notes whose name holds the query.
    names: Vec<PathBuf>,
    results: FolderResults,
    searching: bool,
    cancel: Arc<AtomicBool>,
    task: Option<Task<()>>,
    scroll: ScrollHandle,
    _subscription: Subscription,
}

impl SearchView {
    pub fn new(root: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t("mobile.search_placeholder")));
        let subscription = cx.subscribe_in(&input, window, |this, input, event: &InputEvent, _, cx| {
            if let InputEvent::Change = event {
                let query = input.read(cx).value().trim().to_string();
                this.run(query, cx);
            }
        });
        input.update(cx, |input, cx| input.focus(window, cx));
        Self {
            root,
            input,
            query: String::new(),
            names: Vec::new(),
            results: FolderResults::default(),
            searching: false,
            cancel: Arc::new(AtomicBool::new(false)),
            task: None,
            scroll: ScrollHandle::new(),
            _subscription: subscription,
        }
    }

    /// Search for `query` as if typed (the store screenshots' scene).
    pub fn set_query(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.set_value(query.to_string(), window, cx));
        self.run(query.trim().to_string(), cx);
    }

    fn run(&mut self, query: String, cx: &mut Context<Self>) {
        self.cancel.store(true, Ordering::Relaxed);
        self.query = query.clone();
        if query.is_empty() {
            self.names.clear();
            self.results = FolderResults::default();
            self.searching = false;
            self.task = None;
            cx.notify();
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = cancel.clone();
        self.searching = true;
        let root = self.root.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            // Wait for a pause in typing.
            cx.background_executor().timer(Duration::from_millis(180)).await;
            let found = cx
                .background_spawn(async move {
                    let lower = query.to_lowercase();
                    let names: Vec<PathBuf> = note_core::search::notes_in(&root, 20_000)
                        .into_iter()
                        .filter(|p| p.file_stem().is_some_and(|s| s.to_string_lossy().to_lowercase().contains(&lower)))
                        .take(50)
                        .collect();
                    let results = note_core::search::search_folder(&root, &query, false, 300, &Default::default(), &cancel);
                    (names, results)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.names = found.0;
                this.results = found.1;
                this.searching = false;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        cx.emit(SearchEvent::Open { path, query: self.query.clone() });
    }
}

fn title_of(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

impl Render for SearchView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let insets = window.insets();
        let row = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(8.))
            .child(div().flex_1().child(Input::new(&self.input).cleanable(true)))
            .child(ui::text_button("search-cancel", t("mobile.cancel"), &theme).on_click(cx.listener(|_, _, _, cx| cx.emit(SearchEvent::Close))));
        let header = match ui::top_slot(window) {
            // Beside the iPhone Duo's status icons.
            Some(slot) => ui::slot_header(window, slot).child(row.h(px(48.)).px(px(8.))),
            None => div().flex_none().pt(ui::top_inset(window) + px(6.)).pb(px(8.)).px(px(12.)).child(row),
        }
        .border_b_1()
        .border_color(theme.border);
        let mut list = div()
            .id("search-results")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .pb(insets.ime.bottom.max(insets.safe_area.bottom) + px(24.));
        let muted = |text: String| div().px(px(20.)).py(px(16.)).text_size(px(15.)).text_color(theme.muted_foreground).child(text);
        if self.query.is_empty() {
            list = list.child(muted(t("mobile.search_hint").to_string()));
        } else if self.searching && self.results.files.is_empty() && self.names.is_empty() {
            list = list.child(muted(t("search.searching").to_string()));
        } else if self.results.files.is_empty() && self.names.is_empty() {
            list = list.child(muted(t("search.no_results").to_string()));
        }
        if !self.names.is_empty() {
            list = list.child(div().px(px(20.)).pt(px(16.)).pb(px(6.)).text_size(px(13.)).text_color(theme.muted_foreground).child(t("mobile.search_names").to_uppercase()));
            for (i, path) in self.names.iter().enumerate() {
                let open = path.clone();
                list = list.child(
                    div()
                        .id(("name", i))
                        .mx(px(16.))
                        .py(px(10.))
                        .px(px(4.))
                        .flex()
                        .row_dir()
                        .items_center()
                        .gap(px(10.))
                        .border_b_1()
                        .border_color(theme.border)
                        .child(ui::icon("file-text", 20., theme.muted_foreground))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .child(div().text_size(px(17.)).truncate().child(title_of(path)))
                                .child(div().text_size(px(13.)).text_color(theme.muted_foreground).truncate().child(crate::app::shown_path(
                                    path.parent().unwrap_or(path),
                                    &self.root,
                                ))),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.open(open.clone(), cx))),
                );
            }
        }
        if !self.results.files.is_empty() {
            let summary = tf("mobile.search_text", &[("count", &self.results.total)]);
            list = list.child(div().px(px(20.)).pt(px(16.)).pb(px(6.)).text_size(px(13.)).text_color(theme.muted_foreground).child(summary.to_uppercase()));
        }
        for (i, file) in self.results.files.iter().enumerate() {
            let open = file.path.clone();
            let mut card = div()
                .id(("file", i))
                .mx(px(16.))
                .py(px(10.))
                .px(px(4.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .border_b_1()
                .border_color(theme.border)
                .child(div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).truncate().child(title_of(&file.path)))
                .on_click(cx.listener(move |this, _, _, cx| this.open(open.clone(), cx)));
            for hit in file.hits.iter().take(3) {
                let (snippet, range) = plain_snippet(&hit.snippet, hit.highlight.clone());
                let highlight = HighlightStyle { background_color: Some(theme.warning.opacity(0.35)), ..Default::default() };
                let text = StyledText::new(SharedString::from(snippet)).with_highlights(vec![(range, highlight)]);
                card = card.child(div().text_size(px(15.)).text_color(theme.muted_foreground).line_clamp(2).text_ellipsis().child(text));
            }
            list = list.child(card);
        }
        div().size_full().flex().flex_col().bg(theme.background).child(header).child(list)
    }
}

/// A snippet without Markdown's marks (`**`, `` ` ``, a list item's or
/// heading's opening), and its highlight moved to match.
fn plain_snippet(snippet: &str, highlight: std::ops::Range<usize>) -> (String, std::ops::Range<usize>) {
    let mut rest = snippet.trim_start();
    loop {
        let before = rest;
        rest = rest.trim_start_matches(['#', '>']).trim_start();
        for mark in ["- [ ] ", "- [x] ", "- [X] ", "- ", "* ", "+ "] {
            rest = rest.strip_prefix(mark).unwrap_or(rest);
        }
        if let Some((n, after)) = rest.split_once(". ")
            && !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
        {
            rest = after;
        }
        if rest == before {
            break;
        }
    }
    let skip = snippet.len() - rest.len();
    let mut out = String::with_capacity(rest.len());
    let (mut start, mut end) = (None, None);
    for (i, c) in snippet.char_indices() {
        if i == highlight.start {
            start = Some(out.len());
        }
        if i == highlight.end {
            end = Some(out.len());
        }
        if i < skip || matches!(c, '*' | '`') {
            continue;
        }
        out.push(c);
    }
    let start = start.unwrap_or(0);
    let end = end.unwrap_or(out.len()).max(start);
    (out, start..end)
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain_snippet_moves_the_highlight() {
        let snippet = "- Three days of **tiles, trams** and";
        let at = snippet.find("trams").unwrap();
        let (text, range) = super::plain_snippet(snippet, at..at + 5);
        assert_eq!(text, "Three days of tiles, trams and");
        assert_eq!(&text[range], "trams");
    }
}
