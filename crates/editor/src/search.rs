//! Fork: find and replace over the document's text. Matches are found in
//! each leaf's flat text (what the reader sees, not the Markdown), painted
//! behind the text, and the current one is selected.

use std::{ops::Range, rc::Rc};

use gpui::Context;

use super::{
    command::CommandError, editor::BlockEditorModel, id::BlockId, position::BlockPosition,
    selection::BlockSelection, state::BlockEditorState, transaction::EditOrigin,
};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Match {
    pub(crate) block: BlockId,
    /// The leaf's index in document order.
    pub(crate) leaf: usize,
    pub(crate) range: Range<usize>,
}

impl Match {
    fn selection(&self) -> BlockSelection {
        BlockSelection::Text {
            anchor: BlockPosition::new(self.block, self.range.start),
            head: BlockPosition::new(self.block, self.range.end),
        }
    }
}

#[derive(Default)]
pub(crate) struct Search {
    query: String,
    case_sensitive: bool,
    /// The revision `matches` were found in.
    revision: Option<u64>,
    pub(crate) matches: Rc<Vec<Match>>,
}

/// Where a search stands: the selected match (from 0), if the selection is
/// one, and how many matches there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchStatus {
    pub current: Option<usize>,
    pub total: usize,
}

impl BlockEditorModel {
    fn find(&self, query: &str, case_sensitive: bool) -> Vec<Match> {
        let doc = &self.doc;
        let mut out = Vec::new();
        for (leaf, id) in doc.leaves().iter().enumerate() {
            let Some(text) = doc.leaf_text(*id) else { continue };
            for range in note_core::search::find_all(text, query, case_sensitive) {
                let ok = doc.validate(BlockPosition::new(*id, range.start)).is_ok()
                    && doc.validate(BlockPosition::new(*id, range.end)).is_ok();
                if ok {
                    out.push(Match { block: *id, leaf, range });
                }
            }
        }
        out
    }

    /// (leaf index, offset) of the selection's start and end.
    fn selection_keys(&self) -> ((usize, usize), (usize, usize)) {
        let Ok(range) = self.doc.resolve_selection(self.selection()) else {
            return ((0, 0), (0, 0));
        };
        let leaves = self.doc.leaves();
        let key = |p: BlockPosition| (leaves.iter().position(|l| *l == p.block).unwrap_or(0), p.offset);
        (key(range.start), key(range.end))
    }

    /// Replace `m` with `text`, keeping the formatting of its first character.
    fn replace_match(&mut self, m: &Match, text: &str) -> Result<(), CommandError> {
        self.set_selection(m.selection())?;
        self.stored_marks = self
            .doc
            .inline(m.block)
            .and_then(|inline| inline.mark_after(m.range.start).cloned());
        self.insert_text(text, EditOrigin::Api)
    }
}

impl BlockEditorState {
    /// Search for `query`; an empty query ends the search. The first match
    /// at or after the selection's start is selected and scrolled to.
    pub fn set_search(&mut self, query: &str, case_sensitive: bool, cx: &mut Context<Self>) -> SearchStatus {
        if query.is_empty() {
            self.clear_search(cx);
            return SearchStatus::default();
        }
        let search = self.search.get_or_insert_default();
        if search.query == query && search.case_sensitive == case_sensitive {
            return self.search_status();
        }
        search.query = query.to_string();
        search.case_sensitive = case_sensitive;
        search.revision = None;
        let matches = self.search_matches();
        let (from, _) = self.model.selection_keys();
        let index = matches
            .iter()
            .position(|m| (m.leaf, m.range.start) >= from)
            .or((!matches.is_empty()).then_some(0));
        self.select_match(index, cx)
    }

    /// End the search: no more highlights. The selection stays.
    pub fn clear_search(&mut self, cx: &mut Context<Self>) {
        if self.search.take().is_some() {
            cx.notify();
        }
    }

    pub fn search_status(&mut self) -> SearchStatus {
        if self.search.is_none() {
            return SearchStatus::default();
        }
        let matches = self.search_matches();
        SearchStatus {
            current: self.selected_match(&matches),
            total: matches.len(),
        }
    }

    /// Select the next (or previous) match, wrapping around.
    pub fn search_step(&mut self, forward: bool, cx: &mut Context<Self>) -> SearchStatus {
        let matches = self.search_matches();
        let n = matches.len();
        if n == 0 {
            return SearchStatus::default();
        }
        let index = match self.selected_match(&matches) {
            Some(i) if forward => (i + 1) % n,
            Some(i) => (i + n - 1) % n,
            None => {
                let (start, end) = self.model.selection_keys();
                if forward {
                    matches.iter().position(|m| (m.leaf, m.range.start) >= end).unwrap_or(0)
                } else {
                    matches.iter().rposition(|m| (m.leaf, m.range.end) <= start).unwrap_or(n - 1)
                }
            }
        };
        self.select_match(Some(index), cx)
    }

    /// Select the `nth` match inside the `top`-th top-level block (or the
    /// first one after it). For jumping to a folder-search result.
    pub fn search_select_in_block(&mut self, top: usize, nth: usize, cx: &mut Context<Self>) -> SearchStatus {
        let matches = self.search_matches();
        let doc = &self.model.doc;
        let Some(target) = doc.children(doc.root).get(top).copied() else {
            return self.search_step(true, cx);
        };
        let first_leaf = doc.leaves().iter().position(|l| doc.path(*l).contains(&target));
        let inside: Vec<usize> = matches
            .iter()
            .enumerate()
            .filter(|(_, m)| doc.path(m.block).contains(&target))
            .map(|(i, _)| i)
            .collect();
        let index = inside
            .get(nth)
            .or(inside.last())
            .copied()
            .or_else(|| first_leaf.and_then(|leaf| matches.iter().position(|m| m.leaf >= leaf)))
            .or((!matches.is_empty()).then_some(0));
        self.select_match(index, cx)
    }

    /// Replace the selected match and select the next one. When the
    /// selection isn't a match, only selects the next one.
    pub fn search_replace(&mut self, replacement: &str, cx: &mut Context<Self>) -> SearchStatus {
        let matches = self.search_matches();
        let Some(index) = self.selected_match(&matches) else {
            return self.search_step(true, cx);
        };
        let m = matches[index].clone();
        self.edit(EditOrigin::Api, |model| model.replace_match(&m, replacement), cx);
        let matches = self.search_matches();
        let (_, after) = self.model.selection_keys();
        let next = matches
            .iter()
            .position(|m| (m.leaf, m.range.start) >= after)
            .or((!matches.is_empty()).then_some(0));
        self.select_match(next, cx)
    }

    /// Replace every match as one undoable step; returns how many.
    pub fn search_replace_all(&mut self, replacement: &str, cx: &mut Context<Self>) -> usize {
        let matches = self.search_matches();
        if matches.is_empty() || self.is_readonly() {
            return 0;
        }
        self.edit(
            EditOrigin::Api,
            |model| {
                model.history.begin_transaction();
                // Last first, so earlier offsets stay right.
                let result = matches.iter().rev().try_for_each(|m| model.replace_match(m, replacement));
                model.history.commit_transaction();
                result
            },
            cx,
        );
        matches.len()
    }

    /// The matches in the current revision, found again after an edit.
    pub(crate) fn search_matches(&mut self) -> Rc<Vec<Match>> {
        let revision = self.model.revision();
        let Some(search) = self.search.as_mut() else {
            return Rc::default();
        };
        if search.revision != Some(revision) {
            search.matches = Rc::new(self.model.find(&search.query, search.case_sensitive));
            search.revision = Some(revision);
        }
        search.matches.clone()
    }

    fn selected_match(&self, matches: &[Match]) -> Option<usize> {
        let BlockSelection::Text { anchor, head } = self.model.selection() else {
            return None;
        };
        let (lo, hi) = if anchor.offset <= head.offset { (anchor, head) } else { (head, anchor) };
        if lo.block != hi.block {
            return None;
        }
        matches
            .iter()
            .position(|m| m.block == lo.block && m.range == (lo.offset..hi.offset))
    }

    fn select_match(&mut self, index: Option<usize>, cx: &mut Context<Self>) -> SearchStatus {
        let matches = self.search_matches();
        if let Some(m) = index.and_then(|i| matches.get(i))
            && self.model.set_selection(m.selection()).is_ok()
        {
            self.selection_changed(cx);
        } else {
            cx.notify();
        }
        SearchStatus {
            current: self.selected_match(&matches),
            total: matches.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(source: &str) -> BlockEditorModel {
        BlockEditorModel::from_markdown(source, crate::extensions()).unwrap()
    }

    #[test]
    fn finds_in_leaves_and_replaces_keeping_marks() {
        let mut m = model("Кот и **кот**\n\n```\nкот\n```\n");
        let found = m.find("кот", false);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].range, 0..6);
        let all = found.clone();
        m.history.begin_transaction();
        for hit in all.iter().rev() {
            m.replace_match(hit, "пёс").unwrap();
        }
        m.history.commit_transaction();
        assert_eq!(m.source().trim_end(), "пёс и **пёс**\n\n```\nпёс\n```");
        assert!(m.undo());
        assert_eq!(m.source().trim_end(), "Кот и **кот**\n\n```\nкот\n```");
        assert_eq!(m.find("КОТ", true).len(), 0);
    }
}

#[cfg(test)]
mod perf {
    use super::*;

    /// `cargo test -p editor --release perf -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn find_in_a_huge_note() {
        let mut source = String::new();
        for i in 0..10_000 {
            source.push_str(&format!("Абзац номер {i}: кот сидит на окне, **жирный** текст и `код`.\n\n"));
        }
        let t = std::time::Instant::now();
        let model = BlockEditorModel::from_markdown(&source, crate::extensions()).unwrap();
        eprintln!("parse: {:?}", t.elapsed());
        let t = std::time::Instant::now();
        let found = model.find("кот", false);
        eprintln!("find {} matches: {:?}", found.len(), t.elapsed());
        let t = std::time::Instant::now();
        let _ = model.source();
        eprintln!("serialize: {:?}", t.elapsed());
        assert_eq!(found.len(), 10_000);
    }
}
