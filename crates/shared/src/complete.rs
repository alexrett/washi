//! Completion while typing in a document: after `[[` the notes of the open
//! folder (a wiki link), after `:sm` emoji by shortcode. ↑ ↓ choose,
//! ↩ or ⇥ take one, Esc closes; a click takes one too.

use std::path::{Path, PathBuf};

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// What is being completed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Wiki,
    Emoji,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub label: String,
    pub detail: String,
    /// Replaces the typed query.
    pub insert: String,
}

pub struct Completion {
    pub kind: Kind,
    /// Bytes before the caret the chosen item replaces.
    pub replace: usize,
    pub items: Vec<Item>,
    pub selected: usize,
}

/// The wiki link being typed at the end of `prefix`: what follows the last
/// `[[` when no `]]` closed it.
pub fn wiki_query(prefix: &str) -> Option<&str> {
    let open = prefix.rfind("[[")?;
    let query = &prefix[open + 2..];
    (!query.contains([']', '[', '|', '#']) && query.len() <= 80).then_some(query)
}

/// What to offer for `prefix` (the text before the caret), if anything.
pub fn complete(prefix: &str, notes: &[PathBuf], root: Option<&Path>, emoji: bool) -> Option<Completion> {
    if let Some(query) = wiki_query(prefix) {
        let mut scored: Vec<(i64, Item)> = notes
            .iter()
            .filter_map(|path| {
                let name = path.file_stem()?.to_string_lossy().into_owned();
                let (score, _) = note_core::search::fuzzy(&name, query)?;
                let detail = root
                    .and_then(|r| path.parent()?.strip_prefix(r).ok())
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                Some((score, Item { label: name.clone(), detail, insert: name }))
            })
            .collect();
        scored.sort_by_key(|(score, item)| (std::cmp::Reverse(*score), item.label.len()));
        let items: Vec<Item> = scored.into_iter().take(8).map(|(_, item)| item).collect();
        return (!items.is_empty()).then_some(Completion { kind: Kind::Wiki, replace: query.len(), items, selected: 0 });
    }
    if emoji && let Some(query) = note_core::emoji::typing(prefix, 2) {
        let items: Vec<Item> = note_core::emoji::search(query, 8)
            .into_iter()
            .map(|(code, emoji)| Item { label: format!(":{code}:"), detail: emoji.to_string(), insert: emoji.to_string() })
            .collect();
        return (!items.is_empty()).then_some(Completion { kind: Kind::Emoji, replace: query.len() + 1, items, selected: 0 });
    }
    None
}

impl Completion {
    pub fn move_selection(&mut self, by: isize) {
        let n = self.items.len() as isize;
        if n > 0 {
            self.selected = (self.selected as isize + by).rem_euclid(n) as usize;
        }
    }

    /// The list, for an anchored popup; `on_pick(index)` takes an item.
    pub fn render(&self, on_pick: impl Fn(usize, &mut Window, &mut App) + 'static, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let on_pick = std::rc::Rc::new(on_pick);
        let mut list = div()
            .id("completion")
            .occlude()
            .min_w(px(220.))
            .max_w(px(420.))
            .flex()
            .flex_col()
            .p(px(4.))
            .rounded(px(8.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .shadow_lg()
            .text_size(px(13.));
        for (i, item) in self.items.iter().enumerate() {
            let pick = on_pick.clone();
            let selected = i == self.selected;
            list = list.child(
                div()
                    .id(("completion-item", i))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(selected, |d| d.bg(theme.accent).text_color(theme.accent_foreground))
                    .when(!selected, |d| d.hover(|s| s.bg(theme.secondary_hover)))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        pick(i, window, cx);
                    })
                    .when(self.kind == Kind::Emoji, |d| d.child(div().flex_none().child(item.detail.clone())))
                    .child(div().flex_1().min_w_0().truncate().child(item.label.clone()))
                    .when(self.kind == Kind::Wiki && !item.detail.is_empty(), |d| {
                        d.child(div().flex_none().text_size(px(11.)).text_color(theme.muted_foreground).child(item.detail.clone()))
                    }),
            );
        }
        list.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, complete, wiki_query};
    use std::path::{Path, PathBuf};

    #[test]
    fn queries() {
        assert_eq!(wiki_query("see [[Pla"), Some("Pla"));
        assert_eq!(wiki_query("see [[Plan]] and"), None);
        let notes = vec![PathBuf::from("/n/Plan.md"), PathBuf::from("/n/a/Ideas.md")];
        let c = complete("go [[pl", &notes, Some(Path::new("/n")), true).unwrap();
        assert_eq!((c.kind, c.replace, c.items[0].insert.as_str()), (Kind::Wiki, 2, "Plan"));
        let e = complete("hi :smi", &notes, None, true).unwrap();
        assert_eq!(e.kind, Kind::Emoji);
        assert_eq!(e.replace, 4);
        assert!(complete("hi :smi", &notes, None, false).is_none());
        assert!(complete("plain text", &notes, None, true).is_none());
    }
}
