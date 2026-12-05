//! Quick Open (⌘P): type a few letters of a note's name or path and press
//! ↩. With nothing typed it lists the recent files first, then the notes in
//! the open folder.

use washi_shared::direction::Mirror as _;
use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::t;
use note_core::search::{fuzzy, notes_in};

/// Rows listed at most.
const MAX_ROWS: usize = 200;

pub enum QuickOpenEvent {
    Open(PathBuf),
    Dismiss,
}

impl EventEmitter<QuickOpenEvent> for QuickOpen {}

struct Candidate {
    path: PathBuf,
    /// Shown and matched: the path under the folder, or with `~`.
    label: String,
    /// Where the name starts in `label`.
    name_at: usize,
    recent: bool,
}

struct Row {
    candidate: usize,
    positions: Vec<usize>,
}

pub struct QuickOpen {
    input: Entity<InputState>,
    root: Option<PathBuf>,
    candidates: Vec<Candidate>,
    rows: Vec<Row>,
    selected: usize,
    scroll: ScrollHandle,
    loading: bool,
    _task: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl QuickOpen {
    pub fn new(root: Option<PathBuf>, recent: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t("quick_open.placeholder")));
        input.update(cx, |i, cx| i.focus(window, cx));
        let subscriptions = vec![cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                this.filter(cx);
            }
        })];
        let mut this = Self {
            input,
            root: root.clone(),
            candidates: Vec::new(),
            rows: Vec::new(),
            selected: 0,
            scroll: ScrollHandle::new(),
            loading: root.is_some(),
            _task: None,
            _subscriptions: subscriptions,
        };
        for path in recent.into_iter().filter(|p| p.is_file()) {
            this.push(path, true);
        }
        this.filter(cx);
        if let Some(root) = root {
            this._task = Some(cx.spawn(async move |this, cx| {
                let files = cx.background_spawn(async move { notes_in(&root, 20_000) }).await;
                let _ = this.update(cx, |this, cx| {
                    for path in files {
                        this.push(path, false);
                    }
                    this.loading = false;
                    this.filter(cx);
                });
            }));
        }
        this
    }

    fn push(&mut self, path: PathBuf, recent: bool) {
        if self.candidates.iter().any(|c| c.path == path) {
            return;
        }
        let label = label(&path, self.root.as_deref());
        let name_len = path.file_name().map_or(0, |n| n.to_string_lossy().len());
        let name_at = label.len().saturating_sub(name_len);
        self.candidates.push(Candidate { path, label, name_at, recent });
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().to_string();
        let mut scored: Vec<(i64, Row)> = self
            .candidates
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let (mut score, positions) = fuzzy(&c.label, &query)?;
                // Letters found in the name beat letters spread over folders.
                if let Some((name_score, _)) = fuzzy(&c.label[c.name_at..], &query) {
                    score += 1000 + name_score;
                }
                if c.recent {
                    score += 500;
                }
                Some((score, Row { candidate: i, positions }))
            })
            .collect();
        if !query.trim().is_empty() {
            scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        }
        self.rows = scored.into_iter().take(MAX_ROWS).map(|(_, row)| row).collect();
        self.selected = 0;
        self.scroll.scroll_to_item(0);
        cx.notify();
    }

    fn move_selection(&mut self, by: isize, cx: &mut Context<Self>) {
        if self.rows.is_empty() {
            return;
        }
        let n = self.rows.len() as isize;
        self.selected = (self.selected as isize + by).rem_euclid(n) as usize;
        self.scroll.scroll_to_item(self.selected);
        cx.notify();
    }

    fn confirm(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(row) = self.rows.get(index) {
            cx.emit(QuickOpenEvent::Open(self.candidates[row.candidate].path.clone()));
        }
    }
}

/// The path under `root`, else with the home folder as `~`.
fn label(path: &Path, root: Option<&Path>) -> String {
    if let Some(rest) = root.and_then(|r| path.strip_prefix(r).ok()) {
        return rest.display().to_string();
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    match path.strip_prefix(&home) {
        Ok(rest) if !home.as_os_str().is_empty() => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

impl Render for QuickOpen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let mark = HighlightStyle {
            color: Some(theme.foreground),
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        };
        let mut list = div()
            .id("quick-open-list")
            .track_scroll(&self.scroll)
            .max_h(px(380.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .p(px(4.));
        for (i, row) in self.rows.iter().enumerate() {
            let c = &self.candidates[row.candidate];
            let (dir, name) = c.label.split_at(c.name_at);
            let highlights = |offset: usize, len: usize| -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
                row.positions
                    .iter()
                    .filter(|p| **p >= offset && **p < offset + len)
                    .map(|p| {
                        let at = p - offset;
                        let ch = c.label[*p..].chars().next().map_or(1, char::len_utf8);
                        (at..at + ch, mark)
                    })
                    .collect()
            };
            let selected = i == self.selected;
            list = list.child(
                div()
                    .id(("quick-open-row", i))
                    .flex()
                    .row_dir()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .when(selected, |d| d.bg(theme.accent).text_color(theme.accent_foreground))
                    .when(!selected, |d| d.hover(|s| s.bg(theme.secondary_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| this.confirm(i, cx)))
                    .child(
                        Icon::new(IconName::FileText)
                            .size(px(14.))
                            .text_color(theme.muted_foreground),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(13.))
                            .child(StyledText::new(name.to_string()).with_highlights(highlights(c.name_at, name.len()))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(11.5))
                            .text_color(theme.muted_foreground)
                            .child(StyledText::new(dir.trim_end_matches('/').to_string()).with_highlights(highlights(0, dir.len()))),
                    ),
            );
        }
        let empty = self.rows.is_empty().then(|| {
            div()
                .px(px(14.))
                .py(px(10.))
                .text_size(px(12.))
                .text_color(theme.muted_foreground)
                .child(if self.loading {
                    t("quick_open.loading")
                } else if self.root.is_none() && self.candidates.is_empty() {
                    t("quick_open.no_folder")
                } else {
                    t("quick_open.nothing")
                })
        });
        div()
            .id("quick-open")
            .occlude()
            .w(px(580.))
            .flex()
            .flex_col()
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|_, _, _, cx| cx.emit(QuickOpenEvent::Dismiss)))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => cx.emit(QuickOpenEvent::Dismiss),
                    "enter" => this.confirm(this.selected, cx),
                    "up" => this.move_selection(-1, cx),
                    "down" => this.move_selection(1, cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(
                div()
                    .p(px(8.))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(Input::new(&self.input).appearance(false).cleanable(false)),
            )
            .child(list)
            .children(empty)
    }
}
