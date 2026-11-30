//! Counts for the status bar: words, characters, sentences and reading
//! time of the text a reader sees. Markup, code blocks, math, HTML and front
//! matter are left out.

use markdown::mdast::Node;
use unicode_segmentation::UnicodeSegmentation;

use crate::blocks::parse_options;

/// Average silent reading speed, words per minute.
const WORDS_PER_MINUTE: usize = 200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextStats {
    pub words: usize,
    /// User-perceived characters (grapheme clusters), spaces included.
    pub chars: usize,
    pub sentences: usize,
}

impl TextStats {
    pub fn of_markdown(source: &str) -> Self {
        let mut stats = Self::default();
        let Ok(root) = markdown::to_mdast(source, &parse_options()) else {
            stats.add_block(source, true);
            return stats;
        };
        stats.walk(&root);
        stats
    }

    /// Whole minutes, rounded up; zero for an empty text.
    pub fn reading_minutes(&self) -> usize {
        self.words.div_ceil(WORDS_PER_MINUTE)
    }

    fn walk(&mut self, node: &Node) {
        match node {
            // Running text: its sentences count.
            Node::Paragraph(_) => self.add_block(&inline_text(node), true),
            // Short labels: words, no sentences.
            Node::Heading(_) | Node::TableCell(_) => self.add_block(&inline_text(node), false),
            Node::Code(_) | Node::Math(_) | Node::Html(_) | Node::Yaml(_) | Node::Toml(_) => {}
            _ => {
                for child in node.children().into_iter().flatten() {
                    self.walk(child);
                }
            }
        }
    }

    fn add_block(&mut self, text: &str, prose: bool) {
        let text = text.trim();
        self.words += text.unicode_words().count();
        self.chars += text.graphemes(true).filter(|g| *g != "\n" && *g != "\r\n").count();
        if prose {
            self.sentences += count_sentences(text);
        }
    }
}

/// The visible text of a block's inline content.
fn inline_text(node: &Node) -> String {
    fn collect(node: &Node, out: &mut String) {
        match node {
            Node::Text(t) => out.push_str(&t.value),
            Node::InlineCode(c) => out.push_str(&c.value),
            Node::InlineMath(m) => out.push_str(&m.value),
            Node::Break(_) => out.push(' '),
            Node::Image(i) => out.push_str(&i.alt),
            Node::Html(_) | Node::FootnoteReference(_) => {}
            _ => {
                for child in node.children().into_iter().flatten() {
                    collect(child, out);
                }
            }
        }
    }
    let mut out = String::new();
    collect(node, &mut out);
    out
}

/// Runs of text with a letter or digit, each ended by `.`, `!`, `?` or `…`
/// before a space (so "1.1" and "e.g" don't split) or by a CJK full stop.
fn count_sentences(text: &str) -> usize {
    let wide = |c: char| matches!(c, '。' | '！' | '？');
    let ends = |c: char| matches!(c, '.' | '!' | '?' | '…' | '।' | '؟') || wide(c);
    let closer = |c: char| matches!(c, '"' | '\'' | '»' | '”' | '’' | ')' | ']');
    let mut count = 0;
    let mut has_word = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_alphanumeric() {
            has_word = true;
        } else if has_word && ends(c) {
            let next = chars.peek().copied();
            if wide(c) || next.is_none_or(|n| n.is_whitespace() || ends(n) || closer(n)) {
                count += 1;
                has_word = false;
            }
        }
    }
    count + usize::from(has_word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_visible_text() {
        let s = TextStats::of_markdown(
            "---\ntitle: x\n---\n# Заголовок\n\nПервое предложение. Второе!\n\n- **Пункт** списка\n\n```rust\nfn main() {}\n```\n",
        );
        // Заголовок | Первое предложение Второе | Пункт списка
        assert_eq!(s.words, 6);
        assert_eq!(s.sentences, 3);
        let visible = ["Заголовок", "Первое предложение. Второе!", "Пункт списка"];
        assert_eq!(s.chars, visible.iter().map(|t| t.chars().count()).sum::<usize>());
    }

    #[test]
    fn sentence_ends() {
        assert_eq!(count_sentences("Версия 1.1 вышла… Ура"), 2);
        assert_eq!(count_sentences("Он сказал: «Да.» Потом ушёл?! Да"), 3);
        assert_eq!(count_sentences("你好。世界！"), 2);
        assert_eq!(count_sentences("..."), 0);
        assert_eq!(count_sentences(""), 0);
    }

    #[test]
    fn reading_time() {
        assert_eq!(TextStats::default().reading_minutes(), 0);
        let s = TextStats { words: 201, ..Default::default() };
        assert_eq!(s.reading_minutes(), 2);
    }

    #[test]
    fn tables_count_words_not_sentences() {
        let s = TextStats::of_markdown("| a | b |\n|---|---|\n| one two | three |\n");
        assert_eq!(s.words, 5);
        assert_eq!(s.sentences, 0);
    }
}
