//! Fork: misspelled words dotted in red. The host supplies the checker (the
//! system's dictionaries on macOS); results are cached by paragraph text, so
//! a paragraph is checked again only when it changes. The word being typed
//! is left alone, as is code and link text. A right click on a dotted word
//! brings its guesses into the host's menu (`BlockEditorEvent::ContextMenu`).

use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc};

use gpui::{Bounds, Hsla, Pixels, Point, Window, fill, point, px, size};

use super::{id::BlockId, state::BlockEditorState};

/// Misspelled byte ranges of a text.
pub type SpellChecker = Rc<dyn Fn(&str) -> Vec<Range<usize>>>;

#[derive(Default)]
pub(crate) struct SpellCache {
    results: HashMap<String, Rc<Vec<Range<usize>>>>,
}

impl SpellCache {
    fn get(&mut self, text: &str, checker: &SpellChecker) -> Rc<Vec<Range<usize>>> {
        if let Some(found) = self.results.get(text) {
            return found.clone();
        }
        if self.results.len() > 4000 {
            self.results.clear();
        }
        let found = Rc::new(checker(text));
        self.results.insert(text.to_string(), found.clone());
        found
    }
}

impl BlockEditorState {
    /// Check spelling with `checker`, or not at all (`None`).
    pub fn set_spell_checker(&mut self, checker: Option<SpellChecker>, cx: &mut gpui::Context<Self>) {
        let changed = self.spell_checker.is_some() != checker.is_some();
        self.spell_checker = checker;
        self.spell_cache = Rc::new(RefCell::new(SpellCache::default()));
        if changed {
            cx.notify();
        }
    }

    pub fn checks_spelling(&self) -> bool {
        self.spell_checker.is_some()
    }

    /// Forget the results (a word was learned).
    pub fn recheck_spelling(&mut self, cx: &mut gpui::Context<Self>) {
        self.spell_cache.borrow_mut().results.clear();
        cx.notify();
    }

    /// The misspelled words of leaf `block` to show: not code, not links,
    /// not the word at the caret (it may still be being typed).
    pub(crate) fn misspelled(&self, block: BlockId) -> Vec<Range<usize>> {
        self.misspelled_words(block, true)
    }

    fn misspelled_words(&self, block: BlockId, skip_caret_word: bool) -> Vec<Range<usize>> {
        let Some(checker) = &self.spell_checker else { return Vec::new() };
        let doc = &self.model.doc;
        let Some(inline) = doc.inline(block) else { return Vec::new() };
        let text = inline.text();
        if text.trim().is_empty() {
            return Vec::new();
        }
        let found = self.spell_cache.borrow_mut().get(text, checker);
        let caret = self.model.caret().filter(|c| skip_caret_word && c.block == block).map(|c| c.offset);
        found
            .iter()
            .filter(|r| caret.is_none_or(|c| c < r.start || c > r.end))
            .filter(|r| inline.mark_after(r.start).is_none_or(|m| !m.code && m.link.is_none()))
            .filter(|r| {
                // Not inside a wiki link or a URL.
                !note_core::links::wiki_links(text).iter().any(|(w, _)| w.start <= r.start && r.end <= w.end)
                    && !text[..r.start].rsplit(char::is_whitespace).next().is_some_and(|w| w.contains("://"))
            })
            .cloned()
            .collect()
    }

    /// The misspelled word under a window point: (leaf, range, word). The
    /// word at the caret counts too: on the iPhone the caret is how a word
    /// is picked for its corrections.
    pub fn misspelled_at(&self, at: Point<Pixels>) -> Option<(BlockId, Range<usize>, String)> {
        self.spell_checker.as_ref()?;
        let pos = self.frame.borrow().hit_test(at)?;
        let range = self
            .misspelled_words(pos.block, false)
            .into_iter()
            .find(|r| r.start <= pos.offset && pos.offset <= r.end)?;
        let word = self.model.doc.inline(pos.block)?.text().get(range.clone())?.to_string();
        Some((pos.block, range, word))
    }

    /// Replace a misspelled word (from the spelling menu); one undo step.
    pub fn replace_word(&mut self, block: BlockId, range: Range<usize>, word: &str, cx: &mut gpui::Context<Self>) {
        let selection = super::BlockSelection::Text {
            anchor: super::BlockPosition::new(block, range.start),
            head: super::BlockPosition::new(block, range.end),
        };
        if self.model.set_selection(selection).is_err() {
            return;
        }
        let word = word.to_string();
        self.edit(super::transaction::EditOrigin::Api, |m| m.insert_text(&word, super::transaction::EditOrigin::Api), cx);
    }
}

/// Red dots under `range` of a laid-out leaf.
pub(crate) fn paint_dots(leaf: &super::frame::LeafGeom, text: &str, range: Range<usize>, color: Hsla, window: &mut Window) {
    let mut start = leaf.caret_point(range.start);
    // A word that wraps whole starts the next line, but its first offset
    // is also the end of the line above: go by its first letter's end.
    let first = text.get(range.clone()).and_then(|w| w.chars().next()).map_or(0, char::len_utf8);
    let after_first = leaf.caret_point(range.start + first);
    if after_first.y - start.y >= px(1.) {
        start = point(leaf.bounds().left(), after_first.y);
    }
    let end = leaf.caret_point(range.end);
    let line = leaf.line_height();
    let glyphs = leaf.caret_height();
    let baseline = |top: Pixels| top + (line - glyphs) / 2. + glyphs - px(0.5);
    let bounds = leaf.bounds();
    let mut segments = Vec::new();
    if (start.y - end.y).abs() < px(1.) {
        segments.push((start.x, end.x, start.y));
    } else {
        segments.push((start.x, bounds.right(), start.y));
        segments.push((bounds.left(), end.x, end.y));
    }
    let dot = px(2.);
    let step = px(3.5);
    for (from, to, top) in segments {
        let y = baseline(top);
        let mut x = from;
        while x + dot <= to + px(0.5) {
            window.paint_quad(fill(Bounds::new(point(x, y), size(dot, dot)), color).corner_radii(px(1.)));
            x += step;
        }
    }
}
