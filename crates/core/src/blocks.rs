//! Split Markdown into its top-level blocks, with byte ranges into the source.

use std::ops::Range;

use markdown::{Constructs, ParseOptions, mdast::Node};

/// Parser options matching the editor's: GFM, math, front matter.
pub fn parse_options() -> ParseOptions {
    ParseOptions {
        constructs: Constructs {
            frontmatter: true,
            math_flow: true,
            math_text: true,
            ..Constructs::gfm()
        },
        ..ParseOptions::gfm()
    }
}

/// Byte ranges of the top-level blocks of `source`, in order. A range covers
/// the block's own text, without the blank lines around it.
pub fn top_level_blocks(source: &str) -> Vec<Range<usize>> {
    let Ok(root) = markdown::to_mdast(source, &parse_options()) else {
        // Only MDX syntax can fail to parse, and MDX is off. Treat the whole
        // text as one block so callers still work.
        return if source.trim().is_empty() {
            Vec::new()
        } else {
            vec![0..source.len()]
        };
    };
    let Some(children) = root.children() else {
        return Vec::new();
    };
    children
        .iter()
        .filter_map(Node::position)
        .map(|p| {
            let start = p.start.offset.min(source.len());
            let end = p.end.offset.min(source.len()).max(start);
            // Never end inside a line ending pair.
            let end = trim_line_end(source, start, end);
            start..end
        })
        .collect()
}

fn trim_line_end(source: &str, start: usize, mut end: usize) -> usize {
    while end > start && matches!(source.as_bytes()[end - 1], b'\n' | b'\r') {
        end -= 1;
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slices(src: &str) -> Vec<&str> {
        top_level_blocks(src).into_iter().map(|r| &src[r]).collect()
    }

    #[test]
    fn splits_common_blocks() {
        let src = "---\na: 1\n---\n\n# H\n\npara\nline\n\n- a\n- b\n\n```rs\nx\n```\n\n$$\nx\n$$\n";
        assert_eq!(
            slices(src),
            vec!["---\na: 1\n---", "# H", "para\nline", "- a\n- b", "```rs\nx\n```", "$$\nx\n$$"]
        );
    }

    #[test]
    fn crlf_blocks_exclude_line_endings() {
        assert_eq!(slices("a\r\n\r\nb\r\n"), vec!["a", "b"]);
    }

    #[test]
    fn empty_source_has_no_blocks() {
        assert!(slices("").is_empty());
        assert!(slices("\n\n  \n").is_empty());
    }
}
