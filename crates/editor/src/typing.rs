//! Fork: help while typing, as Typora does.
//!
//! - **Pairs.** `(`, `[`, `{` and quotes add their closing half after the
//!   caret; typing the closing half steps over it; Backspace between an
//!   empty pair removes both. With text selected, a bracket or quote wraps
//!   it, and `*` / `_` / `` ` `` / `~` make it italic, code or struck out.
//! - **Smart punctuation.** ` -- ` becomes ` — `, `...` becomes `…`, and
//!   quotes are the language's (“ ”, « », „ “); an apostrophe is ’.
//!   Never in code.

use gpui::Context;

use super::{
    command::EditorCommand,
    marks::{MarkKind, MarkState},
    position::BlockPosition,
    selection::BlockSelection,
    state::BlockEditorState,
    transaction::EditOrigin,
};

/// What the host turns on (all off by default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypingOptions {
    pub auto_pair: bool,
    pub smart_punctuation: bool,
    /// Opening and closing quotes for smart punctuation; `None`: straight.
    pub quotes: Option<(char, char)>,
    /// Choose the quotes by the paragraph's script: « » in Cyrillic text,
    /// “ ” in Latin text where `quotes` would be « ».
    pub quotes_by_script: bool,
    /// `:smile:` becomes 😄 on its closing colon.
    pub emoji: bool,
}

const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// The caret's leaf text and offset, when the selection is a caret.
struct Around {
    text: String,
    at: BlockPosition,
    code: bool,
}

impl Around {
    fn before(&self) -> Option<char> {
        self.text[..self.at.offset].chars().next_back()
    }
    fn after(&self) -> Option<char> {
        self.text[self.at.offset..].chars().next()
    }
}

impl BlockEditorState {
    pub fn set_typing_options(&mut self, options: TypingOptions) {
        self.typing = options;
    }

    fn around(&self) -> Option<Around> {
        let BlockSelection::Text { anchor, head } = self.model.selection() else { return None };
        if anchor != head {
            return None;
        }
        let doc = &self.model.doc;
        let text = doc.leaf_text(head.block)?.to_string();
        let code = doc.plain(head.block).is_some() || self.model.mark_state(MarkKind::Code) == MarkState::On;
        Some(Around { text, at: *head, code })
    }

    /// The quotes for `typed` here: (open, close), smart or straight.
    fn quote_pair(&self, typed: char, code: bool) -> (char, char) {
        let quotes = self.typing.quotes.map(|pair| self.script_quotes(pair));
        match (typed, self.typing.smart_punctuation && !code, quotes) {
            ('"', true, Some(pair)) => pair,
            ('\'', true, Some(_)) => ('‘', '’'),
            _ => (typed, typed),
        }
    }

    /// `pair`, or the paragraph's script's quotes when that is asked for.
    fn script_quotes(&self, pair: (char, char)) -> (char, char) {
        if !self.typing.quotes_by_script {
            return pair;
        }
        let Some(text) = self.model.caret().and_then(|c| self.model.doc.leaf_text(c.block)) else { return pair };
        let cyrillic = text.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c));
        let latin = text.chars().any(|c| c.is_ascii_alphabetic());
        if cyrillic {
            ('«', '»')
        } else if latin && pair == ('«', '»') {
            ('“', '”')
        } else {
            pair
        }
    }

    /// Handle one typed character. True when it was handled here (the
    /// caller then inserts nothing).
    pub(crate) fn type_char(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let mut chars = text.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else { return false };
        let options = self.typing;
        if !options.auto_pair && !options.smart_punctuation && !options.emoji {
            return false;
        }
        // A selection: wrap it, or format it.
        if let BlockSelection::Text { anchor, head } = self.model.selection().clone()
            && anchor != head
        {
            return options.auto_pair && self.wrap_selection(ch, anchor, head, cx);
        }
        let Some(around) = self.around() else { return false };
        let before = around.before();
        let after = around.after();

        // Step over the closing half the pair put there.
        if options.auto_pair && after.is_some() {
            let closer = after.unwrap_or_default();
            let closes = BRACKETS.iter().any(|(_, c)| *c == ch && *c == closer)
                || (ch == '"' && "\"”»“".contains(closer))
                || (ch == '\'' && "'’".contains(closer));
            if closes {
                let at = BlockPosition::new(around.at.block, around.at.offset + closer.len_utf8());
                if self.model.set_selection(BlockSelection::caret(at)).is_ok() {
                    self.selection_changed(cx);
                    if ch == ')' && self.rule_on(super::input_rule::RuleKind::Link) {
                        self.apply_link_rule(cx);
                    }
                    return true;
                }
            }
        }

        // Quotes: opening or closing by what is before the caret.
        if ch == '"' || ch == '\'' {
            let (open, close) = self.quote_pair(ch, around.code);
            let opens = before.is_none_or(|b| b.is_whitespace() || "([{«„“‘—–-/".contains(b));
            if ch == '\'' && !opens {
                // An apostrophe.
                if options.smart_punctuation && !around.code {
                    return self.insert_plain("’", 0, cx);
                }
                return false;
            }
            let free = after.is_none_or(|a| a.is_whitespace() || ")]}.,;:!?".contains(a));
            if opens && options.auto_pair && free {
                return self.insert_pair(open, close, cx);
            }
            if open == ch {
                return false;
            }
            return self.insert_plain(&if opens { open } else { close }.to_string(), 0, cx);
        }

        // Brackets.
        if options.auto_pair
            && let Some((open, close)) = BRACKETS.iter().find(|(o, _)| *o == ch).copied()
        {
            let free = after.is_none_or(|a| a.is_whitespace() || ")]},.;:!?".contains(a));
            if free {
                return self.insert_pair(open, close, cx);
            }
            return false;
        }

        let head = around.text[..around.at.offset].to_string();
        let head = head.as_str();
        // `^x^` → superscript, as the document would show it.
        if ch == '^' && !around.code && super::html::scripts().0 {
            let with = format!("{head}^");
            if let Some(range) = note_core::scripts::find(&with, '^').into_iter().find(|r| r.end == with.len()) {
                let source = with[range.clone()].to_string();
                let back = head.len() - range.start;
                if let Some(at) = self.model.caret() {
                    let from = BlockPosition::new(at.block, at.offset - back);
                    if self.model.set_selection(BlockSelection::Text { anchor: from, head: at }).is_ok() {
                        self.edit(EditOrigin::Typing, |m| m.paste_inline_markdown(&source).map(|_| ()), cx);
                        return true;
                    }
                }
            }
        }
        // `:smile:` → 😄
        if ch == ':'
            && options.emoji
            && !around.code
            && let Some(code) = note_core::emoji::typing(head, 1)
            && let Some(emoji) = note_core::emoji::by_shortcode(code)
        {
            return self.insert_plain(emoji, code.len() + 1, cx);
        }
        if !options.smart_punctuation || around.code {
            return false;
        }
        // `...` → `…`
        if ch == '.' && head.ends_with("..") && !head.ends_with("...") {
            return self.insert_plain("…", 2, cx);
        }
        // ` -- ` → ` — ` (not `---`, a rule, nor a line that starts with it).
        if ch == ' ' && head.ends_with("--") && !head.ends_with("---") {
            let rest = &head[..head.len() - 2];
            if !rest.trim().is_empty() {
                let done = self.insert_plain("— ", 2, cx);
                if done {
                    self.apply_input_rule(cx);
                }
                return done;
            }
        }
        false
    }

    /// Insert `text`, first replacing the `back` bytes before the caret.
    fn insert_plain(&mut self, text: &str, back: usize, cx: &mut Context<Self>) -> bool {
        let Some(at) = self.model.caret() else { return false };
        if back > at.offset {
            return false;
        }
        let from = BlockPosition::new(at.block, at.offset - back);
        if back > 0 && self.model.set_selection(BlockSelection::Text { anchor: from, head: at }).is_err() {
            return false;
        }
        let text = text.to_string();
        self.edit(EditOrigin::Typing, |m| m.insert_text(&text, EditOrigin::Typing), cx);
        true
    }

    /// `open` and `close` with the caret between them.
    fn insert_pair(&mut self, open: char, close: char, cx: &mut Context<Self>) -> bool {
        let pair = format!("{open}{close}");
        self.edit(
            EditOrigin::Typing,
            |m| {
                m.insert_text(&pair, EditOrigin::Typing)?;
                if let Some(at) = m.caret() {
                    let inside = BlockPosition::new(at.block, at.offset - close.len_utf8());
                    m.set_selection(BlockSelection::caret(inside))?;
                }
                Ok(())
            },
            cx,
        );
        true
    }

    fn wrap_selection(&mut self, ch: char, anchor: BlockPosition, head: BlockPosition, cx: &mut Context<Self>) -> bool {
        let code = self.model.doc.plain(head.block).is_some();
        let mark = match ch {
            '*' | '_' => Some(MarkKind::Italic),
            '`' => Some(MarkKind::Code),
            '~' => Some(MarkKind::Strikethrough),
            _ => None,
        };
        if let Some(mark) = mark {
            if code {
                return false;
            }
            let _ = self.run(EditorCommand::ToggleMark(mark), cx);
            return true;
        }
        let pair = if ch == '"' || ch == '\'' {
            self.quote_pair(ch, code)
        } else if let Some(pair) = BRACKETS.iter().find(|(o, _)| *o == ch) {
            *pair
        } else {
            return false;
        };
        if anchor.block != head.block {
            return false;
        }
        let (lo, hi) = if anchor.offset <= head.offset { (anchor, head) } else { (head, anchor) };
        let (open, close) = (pair.0.to_string(), pair.1.to_string());
        self.edit(
            EditOrigin::Typing,
            |m| {
                m.history.begin_transaction();
                let result = (|| {
                    m.set_selection(BlockSelection::caret(hi))?;
                    m.insert_text(&close, EditOrigin::Typing)?;
                    m.set_selection(BlockSelection::caret(lo))?;
                    m.insert_text(&open, EditOrigin::Typing)?;
                    let shift = open.len();
                    m.set_selection(BlockSelection::Text {
                        anchor: BlockPosition::new(lo.block, lo.offset + shift),
                        head: BlockPosition::new(hi.block, hi.offset + shift),
                    })?;
                    Ok(())
                })();
                m.history.commit_transaction();
                result
            },
            cx,
        );
        true
    }

    /// Backspace between an empty pair (`(|)`, `“|”`): both go. True when
    /// it did.
    pub(crate) fn backspace_pair(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.typing.auto_pair {
            return false;
        }
        let Some(around) = self.around() else { return false };
        let (Some(before), Some(after)) = (around.before(), around.after()) else { return false };
        let mut pairs: Vec<(char, char)> = BRACKETS.to_vec();
        pairs.extend([('"', '"'), ('\'', '\''), ('‘', '’')]);
        if let Some(q) = self.typing.quotes {
            pairs.push(q);
        }
        if !pairs.contains(&(before, after)) {
            return false;
        }
        let from = BlockPosition::new(around.at.block, around.at.offset - before.len_utf8());
        let to = BlockPosition::new(around.at.block, around.at.offset + after.len_utf8());
        if self.model.set_selection(BlockSelection::Text { anchor: from, head: to }).is_err() {
            return false;
        }
        self.edit(EditOrigin::Backspace, |m| m.delete(false), cx);
        true
    }
}
