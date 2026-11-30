//! Fork: what the host needs to offer a language picker for the code block
//! holding the caret, and line numbers beside code blocks.

use gpui::{App, Bounds, Hsla, Pixels, SharedString, TextRun, Window, point, px};

use super::{kind::BlockKindData, state::BlockEditorState};

/// The code block with the caret: its language and where it is drawn.
#[derive(Clone, Debug)]
pub struct CodeBlockAtCaret {
    pub lang: Option<String>,
    /// The block's box (its text plus padding), window coordinates.
    pub bounds: Bounds<Pixels>,
}

impl BlockEditorState {
    /// The code block holding the caret, if it is drawn.
    pub fn code_block_at_caret(&self) -> Option<CodeBlockAtCaret> {
        let caret = self.model.caret()?;
        let doc = &self.model.doc;
        let Some(BlockKindData::CodeBlock { lang, .. }) = doc.kind(caret.block) else { return None };
        let frame = self.frame.borrow();
        let text = frame.leaf(caret.block)?.bounds();
        // `CodeBlock::render`: 16 px across, 28 px above with a language
        // label (14 without), 14 below.
        let top = if lang.as_deref().is_some_and(|l| !l.is_empty()) { px(28.) } else { px(14.) };
        // The block spans the text column; its text may be narrower.
        let (left, right) = match frame.content {
            Some(content) => (content.left(), content.right()),
            None => (text.left() - px(16.), text.right() + px(16.)),
        };
        let bounds = Bounds::from_corners(point(left, text.top() - top), point(right, text.bottom() + px(14.)));
        Some(CodeBlockAtCaret { lang: lang.as_ref().map(|l| l.to_string()), bounds })
    }

    /// Set the language of the code block holding the caret (`None`: none).
    pub fn set_code_language(&mut self, lang: Option<String>, cx: &mut gpui::Context<Self>) {
        let _ = self.run(super::EditorCommand::SetCodeBlock { lang }, cx);
    }

    /// Show line numbers beside code blocks.
    pub fn set_code_line_numbers(&mut self, on: bool, cx: &mut gpui::Context<Self>) {
        if self.code_line_numbers != on {
            self.code_line_numbers = on;
            cx.notify();
        }
    }
}

/// Numbers for the lines of a laid-out code block, right-aligned in the
/// margin left of its box.
pub(crate) fn paint_line_numbers(
    leaf: &super::frame::LeafGeom,
    code: &str,
    color: Hsla,
    font: gpui::Font,
    window: &mut Window,
    cx: &mut App,
) {
    let line_height = leaf.line_height();
    let size = line_height / 1.6 * 0.8;
    let right = leaf.bounds().left() - px(22.);
    let starts = std::iter::once(0).chain(code.match_indices('\n').map(|(i, _)| i + 1));
    for (n, offset) in starts.enumerate() {
        if offset == code.len() && n > 0 {
            break;
        }
        let label = SharedString::from((n + 1).to_string());
        let run = TextRun { len: label.len(), font: font.clone(), color, background_color: None, underline: None, strikethrough: None };
        let shaped = window.text_system().shape_line(label, size, &[run], None);
        let top = leaf.caret_point(offset).y;
        let origin = point(right - shaped.width, top + (line_height - size * 1.2) / 2.);
        let _ = shaped.paint(origin, size * 1.2, gpui::TextAlign::Left, None, window, cx);
    }
}
