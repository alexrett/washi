//! Off-screen culling of top-level blocks (light virtualization).
//!
//! Each frame, rendered top-level blocks are wrapped in a pass-through
//! [`Measured`] element that records their window-space top and bottom.
//! The next render lays out only the blocks within one viewport of the
//! visible part of the editor (the content mask at prepaint) plus the blocks
//! holding the selection ends. Runs of the others become one spacer sized
//! from the measured heights (or an estimate). Navigation into a culled
//! block falls back to the model (`BlockEditorState::vertical`).
//!
//! Fork: in a long note (more than [`FULL_LAYOUT_UNITS`] units) the first
//! frame (nothing measured yet, the note just opened) lays out the blocks
//! around the scroll position, not all of them, and a block never laid out
//! takes a height [`estimate`]d from its text. A change of width or zoom
//! keeps the heights measured so far (scaled with the line height) instead
//! of laying out the whole note again: in a 1 MB note either took over a
//! second. Shorter notes are still measured whole, so their positions are
//! exact from the start.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Font, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, TextOverflow, TextStyle, WhiteSpace, Window, px,
};
use gpui_kit::base::text::editor_host::BlockNode;

use super::id::BlockId;

/// Estimated height of a never-measured top-level block.
pub(crate) const ESTIMATE: Pixels = px(28.);

/// Fork: up to this many cull units, a frame with nothing visible yet (the
/// first, or the one after a change of width or zoom) lays out every unit,
/// tens of milliseconds at most; longer notes lay out about a screen.
pub(crate) const FULL_LAYOUT_UNITS: usize = 300;

/// Fork: for how many frames after a caret reveal scrolled a long note the
/// caret is revealed again, while blocks laid out for the first time
/// replace their estimates and move it.
pub(crate) const REVEAL_SETTLE_FRAMES: u8 = 8;

/// Prefix sums of the cull units' heights (a Fenwick tree), so a frame
/// finds the visible units and sizes the spacers in `O(log n)` instead of
/// summing every unit (Phase 5, step 1). Rebuilt when the unit list changes
/// (a new document revision); a measurement updates one entry.
#[derive(Default)]
pub(crate) struct HeightIndex {
    /// Document revision the units were built for.
    revision: Option<u64>,
    /// Unit index of every block a unit covers (its id, or every item of a
    /// list chunk), for pinning and measurement updates.
    pub(crate) unit_of: HashMap<BlockId, usize>,
    /// Each unit's own id.
    ids: Vec<BlockId>,
    heights: Vec<Pixels>,
    tree: Vec<f32>,
    /// Rebuild count (tests: a frame without an edit must not rebuild).
    pub(crate) rebuilds: usize,
}

impl HeightIndex {
    pub(crate) fn len(&self) -> usize {
        self.heights.len()
    }

    pub(crate) fn is_current(&self, revision: u64) -> bool {
        self.revision == Some(revision)
    }

    /// Rebuild for `units` (each unit's id and the blocks it covers).
    /// A unit not measured yet takes its estimate, else [`ESTIMATE`].
    pub(crate) fn rebuild<'a>(
        &mut self,
        revision: u64,
        units: impl Iterator<Item = (BlockId, &'a [BlockId])>,
        heights: &HashMap<BlockId, Pixels>,
        estimates: &HashMap<BlockId, Pixels>,
    ) {
        self.revision = Some(revision);
        self.rebuilds += 1;
        self.unit_of.clear();
        self.ids.clear();
        self.heights.clear();
        for (ix, (id, covered)) in units.enumerate() {
            self.ids.push(id);
            self.heights.push(
                heights
                    .get(&id)
                    .or_else(|| estimates.get(&id))
                    .copied()
                    .unwrap_or(ESTIMATE),
            );
            self.unit_of.insert(id, ix);
            for block in covered {
                self.unit_of.insert(*block, ix);
            }
        }
        // O(n) Fenwick construction.
        let n = self.heights.len();
        self.tree = vec![0.; n + 1];
        for i in 1..=n {
            self.tree[i] += f32::from(self.heights[i - 1]);
            let parent = i + (i.isolate_lowest_one());
            if parent <= n {
                let value = self.tree[i];
                self.tree[parent] += value;
            }
        }
    }

    pub(crate) fn height(&self, ix: usize) -> Pixels {
        self.heights[ix]
    }

    /// Set the height of the unit whose id is `id`.
    pub(crate) fn set(&mut self, id: BlockId, height: Pixels) {
        let Some(&ix) = self.unit_of.get(&id) else {
            return;
        };
        if self.ids[ix] != id {
            return;
        }
        let delta = f32::from(height) - f32::from(self.heights[ix]);
        self.heights[ix] = height;
        let mut i = ix + 1;
        while i < self.tree.len() {
            self.tree[i] += delta;
            i += i.isolate_lowest_one();
        }
    }

    /// Sum of the heights of units `0..ix`.
    pub(crate) fn prefix(&self, ix: usize) -> Pixels {
        let mut i = ix.min(self.len());
        let mut sum = 0.;
        while i > 0 {
            sum += self.tree[i];
            i -= i.isolate_lowest_one();
        }
        px(sum)
    }

    /// The unit containing editor-local `y`: the first `ix` whose bottom
    /// (`prefix(ix + 1)`) is past `y`; `len()` when `y` is past the end.
    pub(crate) fn find(&self, y: Pixels) -> usize {
        let n = self.len();
        let mut pos = 0;
        let mut rest = f32::from(y);
        let mut step = n.checked_next_power_of_two().unwrap_or(0);
        if step > n {
            step /= 2;
        }
        while step > 0 {
            let next = pos + step;
            if next <= n && self.tree[next] <= rest {
                pos = next;
                rest -= self.tree[next];
            }
            step /= 2;
        }
        pos
    }
}

/// One cull unit, cached per document revision (Phase 5, step 2) so a
/// frame does not walk every top-level block: a top-level node, or a chunk
/// of a long top-level list.
pub(crate) struct UnitDesc {
    pub(crate) id: BlockId,
    /// `snapshot.blocks[block].nodes[node]`.
    pub(crate) block: usize,
    pub(crate) node: usize,
    /// Index of the node among all top-level nodes.
    pub(crate) node_ix: usize,
    /// For a list chunk: its item range and the list's item ids.
    pub(crate) items: Option<(std::ops::Range<usize>, Rc<[BlockId]>)>,
    pub(crate) flow: gpui_kit::base::text::editor_host::FlowPosition,
}

#[derive(Default)]
pub(crate) struct CullState {
    pub(crate) index: HeightIndex,
    /// The cull units of `index`'s revision.
    pub(crate) units: Vec<UnitDesc>,
    /// Top-level node count of that revision.
    pub(crate) node_count: usize,
    /// Top-to-next-top distance of each measured top-level block.
    pub(crate) heights: HashMap<BlockId, Pixels>,
    /// Fork: guessed heights of units not measured yet, by unit id; made
    /// once per unit (and again after a change of width or zoom).
    pub(crate) estimates: HashMap<BlockId, Pixels>,
    /// Fork (tests): lay out every block while nothing is visible yet, as
    /// upstream did, to compare culled positions with unculled ones.
    pub(crate) layout_all: bool,
    /// Fork: frames left to keep the caret revealed after a reveal
    /// scrolled a long note (see [`REVEAL_SETTLE_FRAMES`]).
    pub(crate) settling: u8,
    /// Fork: whether the last frame changed a height the layout had used
    /// (an estimate replaced, a block rewrapped) or the visible span.
    pub(crate) moved: bool,
    /// Visible span of the editor in editor-local y, from the last prepaint.
    pub(crate) visible: Option<(Pixels, Pixels)>,
    /// Blocks measured in the current frame: (id, index, top, bottom).
    pub(crate) measured: Vec<(BlockId, usize, Pixels, Pixels)>,
    /// Fork: the last finished frame's measurements (window y), so a click
    /// can find the top-level block under it (HTML blocks have no text).
    pub(crate) last_measured: Vec<(BlockId, Pixels, Pixels)>,
    /// Editor-local y span that the current frame actually laid out.
    pub(crate) rendered_span: Option<(Pixels, Pixels)>,
    /// Number of top-level blocks laid out in the last render (perf tests).
    pub(crate) rendered: usize,
    /// Layout metrics only: paint changes must not discard heights or scroll.
    geometry: Option<Geometry>,
}

#[derive(PartialEq)]
struct Geometry {
    width: Pixels,
    rem_size: Pixels,
    font: Font,
    font_size: Pixels,
    line_height: Pixels,
    white_space: WhiteSpace,
    text_overflow: Option<TextOverflow>,
    line_clamp: Option<usize>,
}

impl CullState {
    /// The editor's width at the last prepaint.
    pub(crate) fn width(&self) -> Option<Pixels> {
        self.geometry.as_ref().map(|g| g.width)
    }

    /// Whether the note is long enough to lay out only near the screen even
    /// before anything was measured.
    pub(crate) fn is_long(&self) -> bool {
        self.units.len() > FULL_LAYOUT_UNITS
    }

    /// Drop layout-dependent measurements when wrapping or zoom changes.
    /// The current frame's spacers are stale; the next render measures all
    /// units before culling resumes. Fork: in a long note the heights
    /// measured so far stay instead, scaled with the line height, and so
    /// does the visible span, so the next render lays out (and measures
    /// again) what is on screen, not the whole note. Estimates of unmeasured
    /// units are made again for the new geometry either way. Returns whether
    /// a laid-out geometry changed.
    pub(crate) fn set_geometry(
        &mut self,
        width: Pixels,
        rem_size: Pixels,
        typography: &TextStyle,
    ) -> bool {
        let geometry = Geometry {
            width,
            rem_size,
            font: typography.font(),
            font_size: typography.font_size.to_pixels(rem_size),
            line_height: typography.line_height_in_pixels(rem_size),
            white_space: typography.white_space,
            text_overflow: typography.text_overflow.clone(),
            line_clamp: typography.line_clamp,
        };
        let scale = match &self.geometry {
            Some(previous) if previous == &geometry => return false,
            Some(previous) => Some(geometry.line_height / previous.line_height),
            // The first frame's estimates guessed the width.
            None => None,
        };
        self.geometry = Some(geometry);
        self.estimates.clear();
        self.index.revision = None;
        let Some(scale) = scale else {
            return false;
        };
        self.measured.clear();
        if !self.is_long() {
            self.heights.clear();
            self.visible = None;
            return true;
        }
        if scale.is_finite() && (scale - 1.).abs() > 0.001 {
            for height in self.heights.values_mut() {
                *height *= scale;
            }
            // The same blocks, now taller: the next frame lays out what
            // was on screen, where a reveal finds the caret.
            self.visible = self.visible.map(|(top, bottom)| (top * scale, bottom * scale));
        }
        true
    }

    /// After prepaint: fold this frame's measurements into the heights and
    /// record the visible span. Returns whether the visible span left the
    /// laid-out span (the caller then requests another frame).
    pub(crate) fn finish_frame(&mut self, editor: Bounds<Pixels>, mask: Bounds<Pixels>) -> bool {
        let measured = std::mem::take(&mut self.measured);
        self.last_measured = measured.iter().map(|(id, _, top, bottom)| (*id, *top, *bottom)).collect();
        self.moved = false;
        for (ix, (id, index, top, bottom)) in measured.iter().enumerate() {
            let height = match measured.get(ix + 1) {
                Some((_, next_index, next_top, _)) if *next_index == index + 1 => *next_top - *top,
                _ => self
                    .heights
                    .get(id)
                    .copied()
                    .unwrap_or(*bottom - *top)
                    .max(*bottom - *top),
            };
            if *index < self.index.len() && (self.index.height(*index) - height).abs() > px(0.5) {
                self.moved = true;
            }
            self.heights.insert(*id, height);
            self.index.set(*id, height);
        }
        let top = (mask.top() - editor.top()).max(px(0.));
        let bottom = (mask.bottom() - editor.top()).min(editor.size.height);
        if self
            .visible
            .is_none_or(|(was_top, was_bottom)| (was_top - top).abs() > px(1.) || (was_bottom - bottom.max(top)).abs() > px(1.))
        {
            self.moved = true;
        }
        // A frame laid out without a visible span rendered every block; ask
        // for a culled one. Upstream GPUI re-renders each frame anyway, but
        // GPUI Fast reuses an unchanged frame, so without this culling would
        // not start until something else invalidated the editor.
        let unculled = self.visible.is_none();
        self.visible = Some((top, bottom.max(top)));
        if unculled && !measured.is_empty() {
            return true;
        }
        match (self.rendered_span, measured.first(), measured.last()) {
            (_, Some(first), Some(last)) => {
                let span = (first.2 - editor.top(), last.3 - editor.top());
                top < span.0 - px(1.) || bottom > span.1 + px(1.)
            }
            _ => false,
        }
    }
}

/// Text metrics for [`estimate`].
pub(crate) struct Metrics {
    /// The editor's content width.
    pub(crate) width: f32,
    pub(crate) font_size: f32,
    pub(crate) line_height: f32,
}

/// A guess at the height of a top-level node never laid out, from how much
/// text it has: wrapped lines at about half an em a character, code and
/// table rows a line each. Only spacers use it, until the node is drawn.
pub(crate) fn estimate(node: &BlockNode, m: &Metrics) -> f32 {
    let gap = m.font_size * 0.75;
    let lines = |chars: usize, scale: f32| {
        let per_line = (m.width / (m.font_size * scale * 0.5)).max(8.);
        (chars as f32 / per_line).ceil().max(1.) * m.line_height * scale
    };
    let chars = |p: &gpui_kit::base::text::editor_host::Paragraph| -> usize {
        p.children().iter().map(|run| run.text().chars().count()).sum()
    };
    match node {
        BlockNode::Paragraph(p) => lines(chars(p), 1.) + gap,
        BlockNode::Heading { level, children, .. } => {
            let scale = match level {
                1 => 1.9,
                2 => 1.5,
                3 => 1.25,
                _ => 1.1,
            };
            lines(chars(children), scale) + gap * 2.
        }
        BlockNode::CodeBlock(code) => {
            if code.lang().is_some_and(|lang| lang == "mermaid") {
                return 320.;
            }
            let rows = code.code().lines().count().max(1) as f32;
            rows * m.line_height * 0.95 + m.font_size * 2.5 + gap
        }
        BlockNode::Table(table) => {
            let rows = table.rows().count() as f32;
            rows * (m.line_height + m.font_size * 0.8) + gap
        }
        BlockNode::List { children, .. } => children.iter().map(|item| estimate(item, m)).sum::<f32>() + gap,
        BlockNode::ListItem { children, .. } => {
            // A tight item's paragraphs have no gap of their own.
            children.iter().map(|child| estimate(child, m)).sum::<f32>() - gap * 0.75
        }
        BlockNode::Root { children, .. } => children.iter().map(|child| estimate(child, m)).sum(),
        BlockNode::Blockquote { children, .. } | BlockNode::Surface { children, .. } => {
            children.iter().map(|child| estimate(child, m)).sum::<f32>() + m.font_size * 1.5
        }
        BlockNode::HorizontalRule { .. } => m.line_height * 2.,
        // Formulas and other drawn blocks.
        BlockNode::Custom { .. } => m.line_height * 3.,
        BlockNode::Definition { .. } | BlockNode::Break { .. } | BlockNode::Unknown => 0.,
        _ => m.line_height,
    }
}

/// Pass-through wrapper that reports its child's bounds.
pub(crate) struct Measured {
    pub(crate) id: BlockId,
    pub(crate) index: usize,
    pub(crate) state: Rc<RefCell<CullState>>,
    pub(crate) child: Option<AnyElement>,
}

impl Element for Measured {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let mut child = self
            .child
            .take()
            .unwrap_or_else(|| gpui::Empty.into_any_element());
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.state
            .borrow_mut()
            .measured
            .push((self.id, self.index, bounds.top(), bounds.bottom()));
        child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_index_prefix_find_and_update() {
        let ids: Vec<BlockId> = (0..100).map(|_| BlockId::next()).collect();
        let mut heights = HashMap::new();
        for (i, id) in ids.iter().enumerate() {
            heights.insert(*id, px(10. + (i % 3) as f32));
        }
        let mut index = HeightIndex::default();
        index.rebuild(1, ids.iter().map(|id| (*id, &[][..])), &heights, &HashMap::new());
        let naive = |hs: &[f32], ix: usize| hs[..ix].iter().sum::<f32>();
        let mut hs: Vec<f32> = (0..100).map(|i| 10. + (i % 3) as f32).collect();
        for ix in [0, 1, 7, 50, 99, 100] {
            assert!((f32::from(index.prefix(ix)) - naive(&hs, ix)).abs() < 0.01);
        }
        index.set(ids[42], px(500.));
        hs[42] = 500.;
        for ix in [42, 43, 100] {
            assert!((f32::from(index.prefix(ix)) - naive(&hs, ix)).abs() < 0.01);
        }
        for y in [0., 5., 10.5, 400., 1000., 1050., 1500., 99999.] {
            let found = index.find(px(y));
            let want = (0..100).find(|ix| naive(&hs, ix + 1) > y).unwrap_or(100);
            assert_eq!(found, want, "y = {y}");
        }
        assert!(index.is_current(1) && !index.is_current(2));
    }
}
