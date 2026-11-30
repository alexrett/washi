//! Direct projection of the editing model into the shared renderer's
//! `BlockNode`s (design §7.3): no Markdown round trip, so no render-mode
//! placeholders and no re-parse of a whole list for an edit inside it.
//! Every text leaf (paragraph, heading, code block, table cell) gets its
//! `BlockId` as `editor_key`.

use std::collections::HashMap;

use super::{
    document::{AtomData, BlockContent, EditorDocument},
    id::BlockId,
    inline::{InlineAtom, InlineText},
    kind::BlockKindData,
};
use gpui_kit::base::text::editor_host::{
    BlockNode, BlockState, CodeBlock, InlineNode, Paragraph, Span, Table,
};

/// A paragraph holding `inline`, keyed by `id`.
pub(crate) fn paragraph(inline: &InlineText, id: BlockId, placeholders: bool) -> Paragraph {
    let mut paragraph = Paragraph::default();
    // Fork: a GitHub alert's `[!NOTE]` reads as its title.
    let bold_to = super::alert::marker(inline.text()).map_or(0, |(_, len)| len);
    // Fork: open inline HTML tags (`<kbd>`, `<b>`, `<a href>`…) style the
    // text up to their closing tag (html.rs).
    let mut open: Vec<(String, Option<String>)> = Vec::new();
    // Fork: `[[note]]` wiki links look like links (the text stays as typed).
    let wikis = if inline.text().contains("[[") { note_core::links::wiki_links(inline.text()) } else { Vec::new() };
    for (range, mark, atom) in inline.pieces() {
        let mark = &with_tags(mark, &open);
        match atom {
            Some(InlineAtom::Image(image)) if placeholders => {
                paragraph.push(image_placeholder(image).marks(vec![(0..1, mark.clone())]))
            }
            // Fork: a picture that isn't there or didn't load gets a
            // stand-in (html.rs); the shared renderer draws nothing for it.
            Some(InlineAtom::Image(image)) if super::html::load_state(&image.url) == super::html::Load::Failed => {
                paragraph.push(super::html::unavailable_node(image).marks(vec![(0..super::inline::ATOM_LEN, mark.clone())]))
            }
            Some(InlineAtom::Image(image)) => paragraph.push(InlineNode::image(image.clone())),
            Some(InlineAtom::Custom(node)) => {
                if let Some((tag, opens, href)) = super::html::formatting_tag(node.as_text()) {
                    if opens {
                        open.push((tag, href));
                    } else if let Some(at) = open.iter().rposition(|(t, _)| *t == tag) {
                        open.remove(at);
                    }
                }
                // An <img> is drawn again (and measured again) when it loads.
                let node = match super::html::inline_img_text(node.as_text()) {
                    Some(text) => InlineNode::custom(node.clone().text(text)),
                    None => InlineNode::custom(node.clone()),
                };
                let len = node.text().len();
                paragraph.push(node.marks(vec![(0..len, mark.clone())]));
            }
            None => {
                let text = &inline.text()[range.clone()];
                let bold = bold_to.saturating_sub(range.start).min(text.len());
                let mut marks = Vec::new();
                if bold > 0 {
                    marks.push((0..bold, mark.clone().bold()));
                }
                if bold < text.len() {
                    marks.push((bold..text.len(), mark.clone()));
                }
                let marks = with_wiki_links(marks, range.start, &wikis);
                paragraph.push(InlineNode::new(text.to_string()).marks(marks));
            }
        }
    }
    paragraph.with_leaf_key(id.as_u64())
}

/// `marks` (relative to a piece starting at `start`) with the wiki links
/// over it marked as links to `wiki:<target>`.
fn with_wiki_links(
    marks: Vec<(std::ops::Range<usize>, gpui_kit::base::text::editor_host::TextMark)>,
    start: usize,
    wikis: &[(std::ops::Range<usize>, note_core::links::WikiLink)],
) -> Vec<(std::ops::Range<usize>, gpui_kit::base::text::editor_host::TextMark)> {
    if wikis.is_empty() {
        return marks;
    }
    let mut out = Vec::new();
    for (range, mark) in marks {
        let (lo, hi) = (range.start + start, range.end + start);
        let mut at = lo;
        for (wiki, _) in wikis.iter().filter(|(w, _)| w.start < hi && w.end > lo) {
            let (a, b) = (wiki.start.max(lo), wiki.end.min(hi));
            if a > at {
                out.push((at - start..a - start, mark.clone()));
            }
            let mut linked = mark.clone();
            if linked.link.is_none() {
                linked.link = Some(gpui_kit::base::text::editor_host::LinkMark {
                    url: "wiki:".into(),
                    identifier: None,
                    title: None,
                });
            }
            out.push((a - start..b - start, linked));
            at = b;
        }
        if at < hi {
            out.push((at - start..hi - start, mark));
        }
    }
    out
}

/// `mark` with what the open HTML tags add.
fn with_tags(mark: &gpui_kit::base::text::editor_host::TextMark, open: &[(String, Option<String>)]) -> gpui_kit::base::text::editor_host::TextMark {
    let mut mark = mark.clone();
    for (tag, href) in open {
        match tag.as_str() {
            "b" | "strong" => mark.bold = true,
            "i" | "em" | "cite" | "var" => mark.italic = true,
            "kbd" | "code" | "samp" | "tt" => mark.code = true,
            "ins" => mark.underline = true,
            "a" if mark.link.is_none() => {
                mark.link = href.as_ref().map(|url| gpui_kit::base::text::editor_host::LinkMark {
                    url: url.clone().into(),
                    identifier: None,
                    title: None,
                });
            }
            _ => {}
        }
    }
    mark
}

/// The alert kind of blockquote `id`, if its first paragraph opens with a
/// marker.
fn alert_kind(doc: &EditorDocument, id: BlockId) -> Option<&'static str> {
    let first = *doc.children(id).first()?;
    if doc.kind(first) != Some(&BlockKindData::Paragraph) {
        return None;
    }
    super::alert::marker(doc.inline(first)?.text()).map(|(kind, _)| kind)
}

/// An image atom shown as its alt text, never loading the image. It is a
/// custom inline object without a renderer, which draws its text fallback and
/// stays one atomic caret and selection unit.
fn image_placeholder(image: &gpui_kit::base::text::editor_host::ImageNode) -> InlineNode {
    let label: gpui::SharedString = image
        .alt
        .clone()
        .filter(|alt| !alt.is_empty())
        .unwrap_or_else(|| l10n::t("image.placeholder").into());
    InlineNode::custom(
        gpui_kit::base::text::MarkdownNode::new("image-placeholder", ())
            .text(label.clone())
            .accessibility_label(label),
    )
}

/// Project one block (and its subtree), uncached.
#[cfg(test)]
pub(crate) fn project_block(doc: &EditorDocument, id: BlockId) -> Option<BlockNode> {
    NodeCache::default().node(doc, id)
}

/// Per-node projection cache (design §7.3). Every block and table row is
/// cached under its id with the block revision it was built at; `touch`
/// bubbles revisions to ancestors, so an edit rebuilds only the path from
/// the edited leaf to its top-level block and reuses every other subtree
/// (sharing its retained `InlineState`s).
#[derive(Default)]
pub(crate) struct NodeCache {
    /// Present image atoms as text placeholders: nothing is resolved,
    /// decoded or loaded (`ImagePolicy::Placeholder`).
    pub(crate) placeholders: bool,
    nodes: HashMap<BlockId, (u64, BlockNode)>,
    rows: HashMap<BlockId, (u64, Vec<Paragraph>)>,
    /// Nodes and rows built (not reused), for the perf tests (D9).
    pub(crate) built: usize,
}

impl NodeCache {
    /// Drop entries of blocks that left the document, once the cache has
    /// grown well past the document (amortized O(1) per pass).
    pub(crate) fn collect_garbage(&mut self, doc: &EditorDocument) {
        if self.nodes.len() + self.rows.len() > 2 * doc.len() + 64 {
            self.nodes.retain(|id, _| doc.get(*id).is_some());
            self.rows.retain(|id, _| doc.get(*id).is_some());
        }
    }

    pub(crate) fn clear(&mut self) {
        self.nodes.clear();
        self.rows.clear();
    }

    pub(crate) fn node(&mut self, doc: &EditorDocument, id: BlockId) -> Option<BlockNode> {
        let revision = doc.block_revision(id);
        let node = match self.nodes.get(&id) {
            Some((rev, node)) if *rev == revision => node.clone(),
            _ => {
                let node = self.build(doc, id)?;
                self.built += 1;
                self.nodes.insert(id, (revision, node.clone()));
                node
            }
        };
        Some(node)
    }

    fn row(&mut self, doc: &EditorDocument, id: BlockId) -> Vec<Paragraph> {
        let revision = doc.block_revision(id);
        match self.rows.get(&id) {
            Some((rev, row)) if *rev == revision => row.clone(),
            _ => {
                self.built += 1;
                let row: Vec<Paragraph> = doc
                    .children(id)
                    .iter()
                    .map(|cell| match doc.inline(*cell) {
                        Some(inline) => paragraph(inline, *cell, self.placeholders),
                        None => paragraph(&InlineText::new(), *cell, self.placeholders),
                    })
                    .collect();
                self.rows.insert(id, (revision, row.clone()));
                row
            }
        }
    }

    fn build(&mut self, doc: &EditorDocument, id: BlockId) -> Option<BlockNode> {
        let entry = doc.get(id)?;
        let children = |this: &mut Self| -> Vec<BlockNode> {
            doc.children(id)
                .iter()
                .filter_map(|child| this.node(doc, *child))
                .collect()
        };
        let inline = || match &entry.content {
            BlockContent::Inline(inline) => paragraph(inline, id, self.placeholders),
            _ => paragraph(&InlineText::new(), id, self.placeholders),
        };
        Some(match &entry.kind {
            BlockKindData::Root => BlockNode::Root {
                children: children(self),
                span: None,
            },
            BlockKindData::Paragraph => BlockNode::Paragraph(inline()),
            BlockKindData::Heading { level } => BlockNode::Heading {
                level: *level,
                children: inline(),
                span: None,
            },
            // Fork: a GitHub alert is drawn in its colors (alert.rs).
            BlockKindData::Blockquote => match alert_kind(doc, id) {
                Some(kind) => BlockNode::Surface {
                    name: super::alert::surface_name(kind).into(),
                    children: children(self),
                    span: None,
                },
                None => BlockNode::Blockquote {
                    children: children(self),
                    span: None,
                },
            },
            BlockKindData::List { ordered, start } => BlockNode::List {
                children: children(self),
                ordered: *ordered,
                start: *start,
                span: None,
            },
            BlockKindData::ListItem { checked, spread } => BlockNode::ListItem {
                children: children(self),
                spread: *spread,
                checked: *checked,
                // Task toggles are the editor's own; no source marker span.
                task_marker: None,
                span: None,
            },
            BlockKindData::CodeBlock { lang, meta } => {
                let code = match &entry.content {
                    BlockContent::Plain(code) => code.clone(),
                    _ => String::new(),
                };
                let code = CodeBlock::new(code.into(), lang.clone(), None::<Span>)
                    .with_meta(meta.clone())
                    .with_leaf_key(id.as_u64());
                BlockNode::CodeBlock(code)
            }
            BlockKindData::Table { aligns } => BlockNode::Table(Table::new(
                doc.children(id)
                    .iter()
                    .map(|row| self.row(doc, *row))
                    .collect(),
                aligns.clone(),
            )),
            BlockKindData::TableRow | BlockKindData::TableCell => return None,
            BlockKindData::HorizontalRule => BlockNode::HorizontalRule { span: None },
            BlockKindData::Break { html } => BlockNode::Break {
                html: *html,
                span: None,
            },
            BlockKindData::Custom => match &entry.content {
                BlockContent::Atom(AtomData::Custom(node)) => BlockNode::Custom {
                    node: node.clone(),
                    state: BlockState::default(),
                },
                _ => BlockNode::Unknown,
            },
            BlockKindData::Definition {
                identifier,
                url,
                title,
            } => BlockNode::Definition {
                identifier: identifier.clone(),
                url: url.clone(),
                title: title.clone(),
                span: None,
            },
            BlockKindData::Unknown => BlockNode::Unknown,
        })
    }
}
