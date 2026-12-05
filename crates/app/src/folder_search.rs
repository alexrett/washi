//! The sidebar's Search tab (⇧⌘F): a query over every note in the open
//! folder, results grouped by file. Clicking a result opens the note at
//! that match, with the find bar showing the same query.

use washi_shared::direction::Mirror as _;
use crate::forward_chevron;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use note_core::search::{FolderResults, search_folder};

use crate::tip::tip;

/// Matches listed at most; the count still covers all of them.
const MAX_HITS: usize = 2000;
/// Typing pauses this long before a search starts.
const DEBOUNCE: Duration = Duration::from_millis(250);

/// The text of open notes with unsaved edits, by path.
type OpenTexts = Box<dyn Fn(&App) -> std::collections::HashMap<PathBuf, String>>;

pub enum FolderSearchEvent {
    Open {
        path: PathBuf,
        query: String,
        case_sensitive: bool,
        range: std::ops::Range<usize>,
    },
}

impl EventEmitter<FolderSearchEvent> for FolderSearch {}

pub struct FolderSearch {
    root: Option<PathBuf>,
    query: Entity<InputState>,
    case_sensitive: bool,
    /// The results and the (query, case) they are for.
    results: Option<(FolderResults, String, bool)>,
    running: bool,
    collapsed: HashSet<PathBuf>,
    cancel: Arc<AtomicBool>,
    task: Option<Task<()>>,
    /// The text of open notes with unsaved edits, by path (the workspace's).
    open_texts: Option<OpenTexts>,
    _subscriptions: Vec<Subscription>,
}

impl FolderSearch {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t("search.placeholder")));
        let subscriptions = vec![cx.subscribe_in(&query, window, |this, _, event: &InputEvent, _, cx| match event {
            InputEvent::Change => this.run(DEBOUNCE, cx),
            InputEvent::PressEnter { .. } => this.run(Duration::ZERO, cx),
            _ => {}
        })];
        Self {
            root: None,
            query,
            case_sensitive: false,
            results: None,
            running: false,
            collapsed: HashSet::new(),
            cancel: Arc::new(AtomicBool::new(false)),
            task: None,
            open_texts: None,
            _subscriptions: subscriptions,
        }
    }

    /// Where unsaved edits of open notes come from.
    pub fn set_open_texts(&mut self, f: impl Fn(&App) -> std::collections::HashMap<PathBuf, String> + 'static) {
        self.open_texts = Some(Box::new(f));
    }

    /// The folder to search; a new one drops the old results.
    pub fn set_root(&mut self, root: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.root != root {
            self.root = root;
            self.results = None;
            self.collapsed.clear();
            self.run(Duration::ZERO, cx);
        }
    }

    /// Put the caret in the query (all selected); `text` replaces it.
    pub fn focus(&mut self, text: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.query.update(cx, |q, cx| {
            if let Some(text) = text {
                q.set_value(text, window, cx);
            }
            q.focus(window, cx);
            q.select_all(window, cx);
        });
        self.run(Duration::ZERO, cx);
    }

    fn run(&mut self, delay: Duration, cx: &mut Context<Self>) {
        self.cancel.store(true, Ordering::Relaxed);
        let query = self.query.read(cx).value().to_string();
        let case = self.case_sensitive;
        let Some(root) = self.root.clone().filter(|_| !query.is_empty()) else {
            self.task = None;
            self.running = false;
            self.results = None;
            cx.notify();
            return;
        };
        if self.results.as_ref().is_some_and(|(_, q, c)| *q == query && *c == case) && delay > Duration::ZERO {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = cancel.clone();
        self.running = true;
        cx.notify();
        self.task = Some(cx.spawn(async move |this, cx| {
            if delay > Duration::ZERO {
                cx.background_executor().timer(delay).await;
            }
            // Read later than now: `run` may be called while the workspace
            // that knows the open notes is being updated.
            let open = this
                .update(cx, |this, cx| this.open_texts.as_ref().map(|f| f(cx)).unwrap_or_default())
                .unwrap_or_default();
            let q = query.clone();
            let found = cx
                .background_spawn(async move { search_folder(&root, &q, case, MAX_HITS, &open, &cancel) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.running = false;
                this.results = Some((found, query, case));
                cx.notify();
            });
        }));
    }

    fn open(&mut self, path: &Path, range: std::ops::Range<usize>, cx: &mut Context<Self>) {
        let Some((_, query, case)) = &self.results else { return };
        cx.emit(FolderSearchEvent::Open {
            path: path.to_path_buf(),
            query: query.clone(),
            case_sensitive: *case,
            range,
        });
    }
}

impl Render for FolderSearch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let mark = HighlightStyle {
            background_color: Some(hsla(42. / 360., 0.95, 0.55, 0.38)),
            font_weight: Some(FontWeight::SEMIBOLD),
            ..Default::default()
        };
        let header = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .pb(px(6.))
            .child(div().flex_1().min_w_0().child(Input::new(&self.query).small()))
            .child(
                div()
                    .id("search-case")
                    .flex_none()
                    .size(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .text_color(if self.case_sensitive { theme.foreground } else { theme.muted_foreground })
                    .when(self.case_sensitive, |d| d.bg(theme.secondary))
                    .hover(|s| s.bg(theme.secondary_hover))
                    .tooltip(tip(t("find.match_case"), None))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.case_sensitive = !this.case_sensitive;
                        this.run(Duration::ZERO, cx);
                    }))
                    .child(Icon::new(IconName::CaseSensitive).size(px(15.))),
            );
        let note = |text: String| {
            div()
                .px(px(14.))
                .py(px(4.))
                .text_size(px(12.))
                .text_color(theme.muted_foreground)
                .child(text)
        };
        let mut list = div().id("search-results").flex_1().overflow_y_scroll().px(px(6.)).pb(px(12.));
        if self.root.is_none() {
            list = list.child(note(t("search.no_folder").to_string()));
        } else if self.running && self.results.is_none() {
            list = list.child(note(t("search.searching").to_string()));
        } else if let Some((results, _, _)) = &self.results {
            let files = results.files.len();
            let summary = if results.total == 0 {
                t("search.no_results").to_string()
            } else if results.truncated {
                tf("search.summary_more", &[("n", &results.total), ("files", &files), ("shown", &MAX_HITS)])
            } else {
                tf("search.summary", &[("n", &results.total), ("files", &files)])
            };
            list = list.child(note(if self.running { t("search.searching").to_string() } else { summary }));
            for (fi, file) in results.files.iter().enumerate() {
                let collapsed = self.collapsed.contains(&file.path);
                let name = file.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let dir = self
                    .root
                    .as_deref()
                    .and_then(|root| file.path.parent()?.strip_prefix(root).ok())
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let path = file.path.clone();
                list = list.child(
                    div()
                        .id(("search-file", fi))
                        .flex()
                        .row_dir()
                        .items_center()
                        .gap(px(4.))
                        .mt(px(4.))
                        .px(px(4.))
                        .py(px(3.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .text_size(px(12.5))
                        .hover(|s| s.bg(theme.sidebar_accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.collapsed.remove(&path) {
                                this.collapsed.insert(path.clone());
                            }
                            cx.notify();
                        }))
                        .child(
                            Icon::new(if collapsed { forward_chevron() } else { IconName::ChevronDown })
                                .size(px(12.))
                                .text_color(theme.muted_foreground),
                        )
                        .child(div().flex_none().font_weight(FontWeight::MEDIUM).child(name))
                        .child(div().flex_1().min_w_0().truncate().text_size(px(11.)).text_color(theme.muted_foreground).child(dir))
                        .child(
                            div()
                                .flex_none()
                                .px(px(5.))
                                .rounded(px(8.))
                                .bg(theme.secondary)
                                .text_size(px(10.5))
                                .text_color(theme.muted_foreground)
                                .child(file.hits.len().to_string()),
                        ),
                );
                if collapsed {
                    continue;
                }
                for (hi, hit) in file.hits.iter().enumerate() {
                    let path = file.path.clone();
                    let range = hit.range.clone();
                    list = list.child(
                        div()
                            .id(SharedString::from(format!("search-hit-{fi}-{hi}")))
                            .flex()
                            .row_dir()
                            .gap(px(6.))
                            .pad_s(px(22.))
                            .pad_e(px(6.))
                            .py(px(2.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .text_size(px(12.))
                            .hover(|s| s.bg(theme.sidebar_accent))
                            .on_click(cx.listener(move |this, _, _, cx| this.open(&path, range.clone(), cx)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .line_clamp(2)
                                    .child(StyledText::new(hit.snippet.clone()).with_highlights([(hit.highlight.clone(), mark)])),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(10.5))
                                    .text_color(theme.muted_foreground)
                                    .child((hit.line + 1).to_string()),
                            ),
                    );
                }
            }
        }
        div()
            .id("folder-search")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                // Esc in the query clears it.
                if event.keystroke.key == "escape" && !this.query.read(cx).value().is_empty() {
                    cx.stop_propagation();
                    this.query.update(cx, |q, cx| q.set_value("", window, cx));
                    this.run(Duration::ZERO, cx);
                }
            }))
            .child(header)
            .child(list)
    }
}
