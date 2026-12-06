//! `BlockEditor` view (design §7).
//!
//! `render` takes the cached projection and renders it with gpui-kit's own
//! `BlockNode` renderer, so the editor looks exactly like `TextView`. The
//! [`EditorRoot`] element installs a frame-local [`FrameSink`] while its
//! children prepaint: keyed text leaves report their layouts into it and take
//! their selection backgrounds from it (`text::editor_seam`, D3). The root
//! then paints the caret and the composition underline from that geometry.
//! Paint never updates the editor entity.

use std::{cell::Cell, collections::HashMap, ops::Range, rc::Rc, sync::Arc};

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Bounds, CursorStyle, DefiniteLength, DispatchPhase, Edges, Element, ElementId,
    ElementInputHandler, Entity, GlobalElementId, Hitbox, HitboxBehavior, Hsla, ImageSource,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Refineable, RenderOnce, Role, SharedUri,
    StatefulInteractiveElement, Style, StyleRefinement, Styled, TextStyle, Window, canvas, div,
    fill, point, px, size,
};

use super::{cull::Measured, id::BlockId, projection::Snapshot, state::*, style::BlockEditorStyle};
use crate::support::secondary_modifier;
use gpui_kit::base::StyledExt as _;
use gpui_kit::base::text::editor_host::{
    BlockNode, FlowPosition, RenderContext, collect_leaf_geometry,
};

/// Items per cull unit of a long top-level list.
const LIST_CHUNK: usize = 32;

pub(crate) type ImageResolver = Arc<dyn Fn(&SharedUri) -> ImageSource + Send + Sync>;

/// A block-based WYSIWYG Markdown editor (spike). Hold an
/// `Entity<BlockEditorState>` and pass it here in `render`. Instance styling
/// applies to the native input root; it installs no padding or height defaults.
#[derive(IntoElement)]
pub struct BlockEditor {
    state: Entity<BlockEditorState>,
    style: StyleRefinement,
    pub(crate) image_source: Option<ImageResolver>,
}

impl BlockEditor {
    pub fn new(state: &Entity<BlockEditorState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
            image_source: None,
        }
    }

    /// Overrides the source of document images for rendering and measurement.
    /// The resolver may be called repeatedly and must return promptly; the host
    /// owns URI policy and caching. The returned source replaces the original
    /// URL even if loading is pending or fails. [`crate::ImagePolicy::Placeholder`]
    /// bypasses the resolver entirely. Without a resolver, GPUI Kit's built-in
    /// loader is used in `Load` mode.
    pub fn image_source<F>(mut self, resolver: F) -> Self
    where
        F: Fn(&SharedUri) -> ImageSource + Send + Sync + 'static,
    {
        self.image_source = Some(Arc::new(resolver));
        self
    }
}

// Presentation is applied inside EditorRoot so padding is part of its
// native hitbox and input bounds, not an unfocusable outer wrapper.
impl Styled for BlockEditor {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The accessible role (and heading level) of a top-level block (Phase 5,
/// per-block accessibility). `None` for blocks that are not exposed on
/// their own (definitions, breaks).
pub(crate) fn block_role(node: &BlockNode) -> Option<(Role, Option<usize>)> {
    Some(match node {
        BlockNode::Paragraph(_) => (Role::Paragraph, None),
        BlockNode::Heading { level, .. } => (Role::Heading, Some(*level as usize)),
        BlockNode::Blockquote { .. } | BlockNode::Surface { .. } => (Role::Blockquote, None),
        BlockNode::List { .. } => (Role::List, None),
        BlockNode::CodeBlock(_) => (Role::Code, None),
        BlockNode::Table(_) => (Role::Table, None),
        BlockNode::HorizontalRule { .. } => (Role::Splitter, None),
        BlockNode::Custom { .. } => (Role::Group, None),
        BlockNode::ListItem { .. } => (Role::ListItem, None),
        BlockNode::Root { .. }
        | BlockNode::Break { .. }
        | BlockNode::Definition { .. }
        | BlockNode::Unknown => return None,
        _ => return None,
    })
}

impl RenderOnce for BlockEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_kit::base::Theme::global(cx);
        // Links are followed by the editor itself (Cmd/Ctrl-click); the shared
        // renderer must never open a URL on its own.
        let render_cx = RenderContext::from_app(cx).on_link_click(|_, _, _, _| {});
        // Fork: `[TOC]` and footnote marks read this editor while drawn.
        crate::html::set_editor(self.state.downgrade());
        // Fork: pictures in HTML blocks load the way the editor's do.
        crate::html::set_image_resolver(
            match self.state.read(cx).image_policy() {
                crate::ImagePolicy::Load => self.image_source.clone(),
                _ => None,
            },
            self.state.read(cx).frame.borrow().content.map(|b| b.size.width),
        );
        // Pictures that loaded or failed since the last frame change what
        // their lines show: project again.
        let urls = self.state.update(cx, |state, _| state.image_urls());
        if !urls.is_empty() && crate::html::poll_images(&urls, window, cx) {
            self.state.update(cx, |state, _| state.projection.invalidate());
        }
        let render_cx = match (self.state.read(cx).image_policy(), self.image_source) {
            (crate::ImagePolicy::Load, Some(resolve)) => {
                render_cx.with_image_source(move |uri| resolve(uri))
            }
            _ => render_cx,
        };
        let text_style = render_cx.style().clone();
        let mut style = self.state.read(cx).style.resolved(&theme.tokens);
        if style.selection_is_default() {
            style = style.with_selection(text_style.selection());
        }
        // Read the prior frame before request_layout can reset shared text
        // layouts. Manual scrolling must not become a reflow reveal request.
        let caret_was_visible = {
            let state = self.state.read(cx);
            state
                .scroll_handle
                .as_ref()
                .zip(state.model.caret())
                .is_some_and(|(handle, pos)| {
                    state
                        .frame
                        .borrow()
                        .caret_bounds(pos, style.caret_width())
                        .is_some_and(|caret| handle.bounds().contains(&caret.center()))
                })
        };
        // Focus mode: the top-level block holding the caret stays bright.
        let focused_block = {
            let state = self.state.read(cx);
            state.focus_mode.then(|| {
                let doc = &state.model.doc;
                let caret = match state.model.selection() {
                    super::BlockSelection::Text { head, .. } => head.block,
                    super::BlockSelection::Blocks { head, .. } | super::BlockSelection::Cells { head, .. } => *head,
                };
                doc.path(caret).get(1).copied().unwrap_or(caret)
            })
        };
        let (focus, snapshot, backgrounds, extensions, keep, list_items) =
            self.state.update(cx, |state, _| {
                let snapshot = state.snapshot();
                let mut backgrounds: HashMap<u64, Vec<(Range<usize>, Hsla)>> = HashMap::new();
                // Find: every match softly, under the selection.
                let current = state.search_status().current;
                for (i, m) in state.search_matches().iter().enumerate() {
                    let color = if current == Some(i) { style.search_current() } else { style.search_match() };
                    backgrounds.entry(m.block.as_u64()).or_default().push((m.range.clone(), color));
                }
                for (block, range) in state.selection_ranges() {
                    // Atoms paint whole (O(1) lookup, not a scan of the leaves).
                    let range = match state.model.doc.get(block).map(|e| &e.content) {
                        Some(super::document::BlockContent::Atom(_)) => {
                            0..state.model.doc.leaf_len(block).unwrap_or(range.end)
                        }
                        _ => range,
                    };
                    backgrounds
                        .entry(block.as_u64())
                        .or_default()
                        .push((range, style.selection()));
                }
                (
                    state.focus_handle.clone(),
                    snapshot,
                    backgrounds,
                    state.model.doc.extensions.clone(),
                    state.pinned_blocks(),
                    // Only needed to rebuild the cached cull units.
                    (!state.cull.borrow().index.is_current(state.model.revision())).then(|| {
                        let doc = &state.model.doc;
                        doc.children(doc.root)
                            .iter()
                            .filter(|id| {
                                matches!(
                                    doc.kind(**id),
                                    Some(super::kind::BlockKindData::List { .. })
                                ) && doc.children(**id).len() > LIST_CHUNK
                            })
                            .map(|id| (*id, Rc::<[BlockId]>::from(doc.children(*id))))
                            .collect::<HashMap<_, _>>()
                    }),
                )
            });

        // Match the native root's effective inherited/instance typography
        // before deriving body-relative node metrics and culling geometry.
        let mut typography = window.text_style();
        typography.refine(&self.style.text);
        // Fork: tables measure their columns while this renders, with
        // `window.text_style()`; the editor's own font and size only apply
        // when it lays out. Hand them to the table style, or with a zoom or
        // a text size other than the window's the columns come out narrower
        // than their text, which then wraps mid-word.
        let render_cx = {
            let font_size = typography.font_size.to_pixels(window.rem_size());
            let mut table = render_cx.style().table().clone();
            table.text.font_size = Some(font_size.into());
            table.text.font_family = Some(typography.font_family.clone());
            // The cell padding (`px_3`, rem based) is measured as a fixed
            // 24 px unless the style names it: at any other rem size the
            // text got a few pixels less than its width, and its last
            // letter wrapped. Naming it makes the measure use it.
            let mut cell = render_cx.style().table_cell().clone();
            if cell.padding.left.is_none() && cell.padding.right.is_none() {
                cell.padding.left = Some(gpui::rems(0.75).into());
                cell.padding.right = Some(gpui::rems(0.75).into());
            }
            let style = render_cx.style().clone().with_table(table).with_table_cell(cell);
            render_cx.with_style(style)
        };
        let node_cx = render_cx
            .with_markdown_extensions(extensions)
            .with_body_font_size(typography.font_size.to_pixels(window.rem_size()));
        let (cull, revision, first_span) = {
            let state = self.state.read(cx);
            // Fork: before anything was measured, the visible span is about
            // a window from the scroll position.
            let top = state
                .scroll_handle
                .as_ref()
                .map_or(px(0.), |handle| (-handle.offset().y).max(px(0.)));
            (
                state.cull.clone(),
                state.model.revision(),
                (top, top + window.viewport_size().height),
            )
        };
        let font_size = typography.font_size.to_pixels(window.rem_size());
        let line_height = typography.line_height_in_pixels(window.rem_size());
        let mut children: Vec<AnyElement> = Vec::new();
        {
            let mut cull_state = cull.borrow_mut();
            cull_state.measured.clear();
            let cull_state = &mut *cull_state;
            if let Some(list_items) = list_items {
                // Cull units: each top-level node, except that a long
                // top-level list is split into chunks of `LIST_CHUNK` items,
                // each rendered as a list of its own (continuing the
                // numbering, no gap between chunks). Rebuilt per revision.
                let nodes: Vec<&BlockNode> = snapshot
                    .blocks
                    .iter()
                    .flat_map(|b| b.nodes.iter())
                    .collect();
                let mut units = Vec::with_capacity(nodes.len());
                let mut node_ix = 0;
                for (block_ix, block) in snapshot.blocks.iter().enumerate() {
                    for (node_in_block, node) in block.nodes.iter().enumerate() {
                        let flow = FlowPosition::at(&nodes, node_ix, false);
                        let unit = |id, items| super::cull::UnitDesc {
                            id,
                            block: block_ix,
                            node: node_in_block,
                            node_ix,
                            items,
                            flow,
                        };
                        match (node, list_items.get(&block.id)) {
                            (BlockNode::List { children, .. }, Some(ids))
                                if ids.len() == children.len() =>
                            {
                                for start in (0..ids.len()).step_by(LIST_CHUNK) {
                                    let range = start..(start + LIST_CHUNK).min(ids.len());
                                    units.push(unit(ids[start], Some((range, ids.clone()))));
                                }
                            }
                            _ => units.push(unit(block.id, None)),
                        }
                        node_ix += 1;
                    }
                }
                // Fork: a height for each unit not measured yet.
                let metrics = super::cull::Metrics {
                    width: f32::from(cull_state.width().unwrap_or_else(|| {
                        (window.viewport_size().width * 0.8).min(font_size * 45.)
                    })),
                    font_size: f32::from(font_size),
                    line_height: f32::from(line_height),
                };
                for unit in &units {
                    if cull_state.heights.contains_key(&unit.id)
                        || cull_state.estimates.contains_key(&unit.id)
                    {
                        continue;
                    }
                    let node = &snapshot.blocks[unit.block].nodes[unit.node];
                    let height = match (&unit.items, node) {
                        (Some((range, _)), BlockNode::List { children, .. }) => children
                            .get(range.clone())
                            .map_or(0., |items| {
                                items.iter().map(|item| super::cull::estimate(item, &metrics)).sum()
                            }),
                        _ => super::cull::estimate(node, &metrics),
                    };
                    cull_state.estimates.insert(unit.id, px(height.max(0.)));
                }
                if cull_state.estimates.len() > units.len() * 2 {
                    let live: std::collections::HashSet<BlockId> = units.iter().map(|u| u.id).collect();
                    cull_state.estimates.retain(|id, _| live.contains(id));
                }
                cull_state.index.rebuild(
                    revision,
                    units.iter().map(|u| {
                        let covered: &[BlockId] = match &u.items {
                            Some((range, ids)) => &ids[range.clone()],
                            None => &[],
                        };
                        (u.id, covered)
                    }),
                    &cull_state.heights,
                    &cull_state.estimates,
                );
                cull_state.units = units;
                cull_state.node_count = nodes.len();
            }
            let visible = match cull_state.visible {
                None if cull_state.layout_all || !cull_state.is_long() => None,
                None => Some(first_span),
                span => span,
            };
            let window_span = visible.map(|(top, bottom)| {
                // Overscan two viewports each way, so a fast scroll stays
                // within laid-out blocks until the next frame catches up.
                let margin = ((bottom - top) * 2.).max(px(600.));
                (top - margin, bottom + margin)
            });
            let units = &cull_state.units;
            let count = cull_state.node_count;
            let index = &cull_state.index;
            let n = units.len();
            // Units to lay out: the visible range (binary search over the
            // prefix sums) plus pinned units (selection ends, IME).
            let (first, last) = match window_span {
                None => (0, n),
                Some((top, bottom)) => {
                    let first = index.find(top.max(px(0.))).min(n);
                    (first, (index.find(bottom) + 1).min(n).max(first))
                }
            };
            let mut wanted: Vec<usize> = keep
                .iter()
                .filter_map(|id| index.unit_of.get(id).copied())
                .filter(|ix| *ix < first || *ix >= last)
                .collect();
            wanted.extend(first..last);
            wanted.sort_unstable();
            wanted.dedup();
            let mut cursor = px(0.);
            let mut rendered = 0;
            for unit_ix in wanted {
                let unit = &units[unit_ix];
                let node_ix = unit.node_ix;
                let top = index.prefix(unit_ix);
                if top > cursor {
                    children.push(div().h(top - cursor).into_any_element());
                }
                cursor = top + index.height(unit_ix);
                rendered += 1;
                let flow = unit.flow;
                let is_last_node = node_ix + 1 == count;
                let node = &snapshot.blocks[unit.block].nodes[unit.node];
                let element = match (&unit.items, node) {
                    (
                        Some((range, ids)),
                        BlockNode::List {
                            children: items,
                            ordered,
                            start,
                            ..
                        },
                    ) => {
                        let last_chunk = range.end == ids.len();
                        let chunk = BlockNode::List {
                            children: items[range.clone()].to_vec(),
                            ordered: *ordered,
                            start: if *ordered {
                                Some(start.unwrap_or(1) + range.start as u32)
                            } else {
                                *start
                            },
                            span: None,
                        };
                        let flow = if range.start == 0 {
                            flow
                        } else {
                            flow.first(false)
                        };
                        chunk.render(
                            node_ix,
                            // Inner chunks drop the list's bottom gap.
                            flow.last(!last_chunk || is_last_node),
                            &node_cx,
                            window,
                            cx,
                        )
                    }
                    _ => node.render(node_ix, flow.last(is_last_node), &node_cx, window, cx),
                };
                // Per-block accessibility node around the rendered block.
                // Fork: a block can render more than one node (a preview after
                // a code block, a list chunk); each needs its own element id,
                // or GPUI's accessibility tree rejects the duplicate.
                let chunk = unit.items.as_ref().map_or(0, |(range, _)| range.start);
                let element_id: ElementId = if unit.node == 0 && chunk == 0 {
                    ("block", unit.id.as_u64() as usize).into()
                } else {
                    gpui::SharedString::from(format!(
                        "block-{}-{}-{chunk}",
                        unit.id.as_u64(),
                        unit.node
                    ))
                    .into()
                };
                let element = match block_role(node) {
                    Some((role, level)) => div()
                        .id(element_id)
                        .role(role)
                        .when_some(level, |this, level| this.aria_level(level))
                        .child(element)
                        .into_any_element(),
                    None => element,
                };
                let element = match focused_block {
                    Some(bright) if snapshot.blocks[unit.block].id != bright => {
                        div().opacity(0.3).child(element).into_any_element()
                    }
                    _ => element,
                };
                children.push(
                    Measured {
                        id: unit.id,
                        index: unit_ix,
                        state: cull.clone(),
                        child: Some(element),
                    }
                    .into_any_element(),
                );
            }
            let total = index.prefix(n);
            if total > cursor {
                children.push(div().h(total - cursor).into_any_element());
            }
            cull_state.rendered = rendered;
        }

        let content_bounds = Rc::new(Cell::new(Bounds::default()));
        let measured_content = content_bounds.clone();
        let mut root_style = Style::default();
        root_style.refine(&self.style);
        let s = &self.state;
        div()
            .id("block-editor")
            // D8: one multi-line text input over the document; the value is
            // built only while accessibility is active (cached per revision).
            .role(Role::MultilineTextInput)
            .when(window.is_a11y_active() || cfg!(test), |this| {
                this.aria_value(self.state.read(cx).accessible_value())
            })
            .key_context(self.state.read(cx).key_context())
            .track_focus(&focus)
            .cursor(if self.state.read(cx).grip_hover {
                CursorStyle::OpenHand
            } else if self.state.read(cx).pointer_hand {
                CursorStyle::PointingHand
            } else {
                CursorStyle::IBeam
            })
            .w_full()
            .on_action(window.listener_for(s, BlockEditorState::on_backspace))
            .on_action(window.listener_for(s, BlockEditorState::on_delete))
            .on_action(window.listener_for(s, BlockEditorState::on_delete_word_left))
            .on_action(window.listener_for(s, BlockEditorState::on_delete_word_right))
            .on_action(window.listener_for(s, BlockEditorState::on_delete_to_line_start))
            .on_action(window.listener_for(s, BlockEditorState::on_delete_to_line_end))
            .on_action(window.listener_for(s, BlockEditorState::on_move_paragraph_start))
            .on_action(window.listener_for(s, BlockEditorState::on_move_paragraph_end))
            .on_action(window.listener_for(s, BlockEditorState::on_select_paragraph_start))
            .on_action(window.listener_for(s, BlockEditorState::on_select_paragraph_end))
            .on_action(window.listener_for(s, BlockEditorState::on_enter))
            .on_action(window.listener_for(s, BlockEditorState::on_structural_enter))
            .on_action(window.listener_for(s, BlockEditorState::on_soft_break))
            .on_action(window.listener_for(s, BlockEditorState::on_exit_block))
            .on_action(window.listener_for(s, BlockEditorState::on_move_left))
            .on_action(window.listener_for(s, BlockEditorState::on_move_right))
            .on_action(window.listener_for(s, BlockEditorState::on_move_up))
            .on_action(window.listener_for(s, BlockEditorState::on_move_down))
            .on_action(window.listener_for(s, BlockEditorState::on_move_home))
            .on_action(window.listener_for(s, BlockEditorState::on_move_end))
            .on_action(window.listener_for(s, BlockEditorState::on_select_left))
            .on_action(window.listener_for(s, BlockEditorState::on_move_word_left))
            .on_action(window.listener_for(s, BlockEditorState::on_move_word_right))
            .on_action(window.listener_for(s, BlockEditorState::on_select_word_left))
            .on_action(window.listener_for(s, BlockEditorState::on_select_word_right))
            .on_action(window.listener_for(s, BlockEditorState::on_select_right))
            .on_action(window.listener_for(s, BlockEditorState::on_select_up))
            .on_action(window.listener_for(s, BlockEditorState::on_select_down))
            .on_action(window.listener_for(s, BlockEditorState::on_select_home))
            .on_action(window.listener_for(s, BlockEditorState::on_select_end))
            .on_action(window.listener_for(s, BlockEditorState::on_move_doc_start))
            .on_action(window.listener_for(s, BlockEditorState::on_move_doc_end))
            .on_action(window.listener_for(s, BlockEditorState::on_select_doc_start))
            .on_action(window.listener_for(s, BlockEditorState::on_select_doc_end))
            .on_action(window.listener_for(s, BlockEditorState::on_select_all))
            .on_action(window.listener_for(s, BlockEditorState::on_undo))
            .on_action(window.listener_for(s, BlockEditorState::on_redo))
            .on_action(window.listener_for(s, BlockEditorState::on_normal_text))
            .on_action(window.listener_for(s, BlockEditorState::on_table_insert_column_left))
            .on_action(window.listener_for(s, BlockEditorState::on_table_insert_column_right))
            .on_action(window.listener_for(s, BlockEditorState::on_table_insert_row_above))
            .on_action(window.listener_for(s, BlockEditorState::on_table_insert_row_below))
            .on_action(window.listener_for(s, BlockEditorState::on_table_delete_line))
            .on_action(window.listener_for(s, BlockEditorState::on_close_table_menu))
            .on_action(window.listener_for(s, BlockEditorState::on_toggle_bold))
            .on_action(window.listener_for(s, BlockEditorState::on_toggle_toolbar))
            .on_action(window.listener_for(s, BlockEditorState::on_toggle_italic))
            .on_action(window.listener_for(s, BlockEditorState::on_edit_link))
            .on_action(window.listener_for(s, BlockEditorState::on_toggle_code))
            .on_action(window.listener_for(s, BlockEditorState::on_indent))
            .on_action(window.listener_for(s, BlockEditorState::on_outdent))
            .on_action(window.listener_for(s, BlockEditorState::on_copy))
            .on_action(window.listener_for(s, BlockEditorState::on_cut))
            .on_action(window.listener_for(s, BlockEditorState::on_paste))
            .on_action(window.listener_for(s, BlockEditorState::on_native_paste))
            .on_action(window.listener_for(s, BlockEditorState::on_paste_plain))
            .children(super::table_ui::render_menu(&self.state, cx))
            .child(EditorRoot {
                state: self.state.clone(),
                child: Some(
                    div()
                        .w_full()
                        .refine_style(&self.style)
                        .child(
                            div().relative().w_full().children(children).child(
                                canvas(
                                    move |bounds, _, _| measured_content.set(bounds),
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full(),
                            ),
                        )
                        .into_any_element(),
                ),
                content_bounds,
                padding: root_style.padding,
                typography,
                caret_was_visible,
                backgrounds: Some(backgrounds),
                snapshot,
                style,
            })
    }
}

type LeafBackgrounds = HashMap<u64, Vec<(Range<usize>, Hsla)>>;

struct EditorRoot {
    state: Entity<BlockEditorState>,
    child: Option<AnyElement>,
    backgrounds: Option<LeafBackgrounds>,
    snapshot: Rc<Snapshot>,
    style: BlockEditorStyle,
    content_bounds: Rc<Cell<Bounds<Pixels>>>,
    padding: Edges<DefiniteLength>,
    typography: TextStyle,
    caret_was_visible: bool,
}

pub(crate) struct Prepaint {
    hitbox: Hitbox,
}

impl EditorRoot {
    /// Scroll the caret into view in the owner's scroll container, once its
    /// block has been laid out (a culled block is pinned, so it is laid out
    /// in the frame after the caret moved there).
    fn reveal_caret(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        if !state.reveal.get() {
            return;
        }
        let (Some(handle), Some(pos)) = (state.scroll_handle.clone(), state.model.caret()) else {
            state.reveal.set(false);
            return;
        };
        let Some(caret) = state
            .frame
            .borrow()
            .caret_bounds(pos, self.style.caret_width())
        else {
            return;
        };
        state.reveal.set(false);
        // The scroll owner stays at the region edge; text and the revealed
        // caret stay inside the root's presentation inset at either scroll end.
        let padding = self
            .padding
            .to_pixels(bounds.size.map(Into::into), window.rem_size());
        let mut view = handle.bounds();
        view.origin.y += padding.top;
        view.size.height = (view.size.height - padding.top - padding.bottom).max(Pixels::ZERO);
        let mut offset = handle.offset();
        if caret.top() < view.top() {
            offset.y += view.top() - caret.top();
        } else if caret.bottom() > view.bottom() {
            offset.y -= caret.bottom() - view.bottom();
        } else {
            return;
        }
        // Fork: in a long note the blocks this scroll brings in may replace
        // estimates above the caret and move it; prepaint reveals again
        // for a few frames while things move (see `CullState::moved`).
        let mut cull = state.cull.borrow_mut();
        if cull.is_long() && cull.settling == 0 {
            cull.settling = super::cull::REVEAL_SETTLE_FRAMES;
        }
        handle.set_offset(offset);
        window.refresh();
    }
}

impl Element for EditorRoot {
    type RequestLayoutState = AnyElement;
    type PrepaintState = Prepaint;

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
            .unwrap_or_else(|| div().into_any_element());
        let layout_id = child.request_layout(window, cx);
        (layout_id, child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> Prepaint {
        if let Some(backgrounds) = self.backgrounds.take() {
            let (_, geometries) = collect_leaf_geometry(backgrounds, || child.prepaint(window, cx));
            // Swap in the complete frame; handlers read it until the next one.
            let mut frame = super::frame::into_frame(
                geometries,
                self.snapshot.leaves.clone(),
                &self.snapshot.tables,
            );
            frame.content = Some(self.content_bounds.get());
            {
                let state = self.state.read(cx);
                let doc = &state.model.doc;
                let shapes: Vec<super::frame::TableShape> = self
                    .snapshot
                    .tables
                    .iter()
                    .map(|(table, _)| super::frame::TableShape {
                        table: *table,
                        grid: super::table::grid(doc, *table),
                        aligns: match doc.kind(*table) {
                            Some(super::kind::BlockKindData::Table { aligns }) => aligns.clone(),
                            _ => Vec::new(),
                        },
                    })
                    .collect();
                // gpui-kit's cell padding is `px_3`: 0.75rem.
                let pad = window.rem_size() * 0.75;
                let right = frame.content.map(|c| c.right());
                frame.layout_tables(&shapes, pad, right);
            }
            *self.state.read(cx).frame.borrow_mut() = frame;
            let mask = window.content_mask().bounds;
            let content = self.content_bounds.get();
            let cull = self.state.read(cx).cull.clone();
            let geometry_changed = cull.borrow_mut().set_geometry(
                content.size.width,
                window.rem_size(),
                &self.typography,
            );
            // Retain a visible caret or an existing reveal request, but do not
            // interrupt manual scrolling. Wait for fresh spacer positions.
            if geometry_changed {
                if self.caret_was_visible {
                    self.state.read(cx).reveal.set(true);
                }
            } else {
                self.reveal_caret(bounds, window, cx);
            }
            let request = geometry_changed || cull.borrow_mut().finish_frame(content, mask);
            // Fork: after a reveal scrolled a long note, reveal again while
            // the blocks it brought in move things; settled otherwise.
            let again = {
                let mut cull = cull.borrow_mut();
                let again = cull.settling > 0 && cull.moved;
                cull.settling = if again { cull.settling - 1 } else { 0 };
                again
            };
            if again {
                self.state.read(cx).reveal.set(true);
            }
            if request || again {
                // Geometry changed or scrolling left the laid-out span.
                let state = self.state.clone();
                window.on_next_frame(move |_, cx| state.update(cx, |_, cx| cx.notify()));
            }
        } else {
            child.prepaint(window, cx);
        }
        Prepaint {
            hitbox: window.insert_hitbox(bounds, HitboxBehavior::Normal),
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut AnyElement,
        prepaint: &mut Prepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = self.state.read(cx);
        let focus = state.focus_handle.clone();
        let collapsed = state.selection_ranges().is_empty();
        let marked = state.marked_range();
        let caret = state.model.caret();
        let show_caret = state.show_caret(window, cx) && collapsed;
        // Fork: no caret is drawn while text is selected; on a touch screen
        // the selection's two ends are marked instead, as iOS does.
        let selection_ends = (!collapsed && window.last_input_was_touch() && focus.is_focused(window))
            .then(|| match state.model.selection() {
                super::BlockSelection::Text { anchor, head } => {
                    let backward = state.model.doc.cmp_positions(*anchor, *head).ok() == Some(std::cmp::Ordering::Greater);
                    Some(if backward { (*head, *anchor) } else { (*anchor, *head) })
                }
                _ => None,
            })
            .flatten();
        let frame = state.frame.clone();
        let menu_line = state.table_menu.as_ref().map(|m| (m.table, m.line));
        // Fork: a finger leaves no pointer behind. After a touch, hover
        // marks (grips, handles) follow the last tap only while editing.
        let pointer = if window.last_input_was_touch() && !focus.is_focused(window) {
            point(px(-1.0e6), px(-1.0e6))
        } else {
            window.mouse_position()
        };
        let grips = state.table_grips_at(pointer);
        // Whole-table corner handles to show: the hovered table's, and any
        // node-selected table's. `true` when the pointer is on the handle.
        let table_handles: Vec<(Bounds<Pixels>, bool)> = {
            let mouse = pointer;
            let on = state.table_handle_at(mouse);
            let selected: Vec<BlockId> = state
                .model
                .selected_blocks()
                .map(|(parent, range)| {
                    state
                        .model
                        .doc
                        .children(parent)
                        .get(range)
                        .unwrap_or_default()
                        .to_vec()
                })
                .unwrap_or_default();
            let frame = state.frame.borrow();
            state
                .table_handles()
                .into_iter()
                .filter(|(table, handle)| {
                    selected.contains(table)
                        || on == Some(*table)
                        || frame.grids.iter().any(|g| {
                            g.table == *table
                                && g.bounds
                                    .union(handle)
                                    .dilate(px(TABLE_HOVER_REACH))
                                    .contains(&mouse)
                        })
                })
                .map(|(table, handle)| (handle, on == Some(table) || selected.contains(&table)))
                .collect()
        };
        // Node selection (a table, code block, …): the blocks' laid-out area.
        let selected_area = state.model.selected_blocks().and_then(|(parent, range)| {
            let doc = &state.model.doc;
            let ids = doc.children(parent).get(range)?.to_vec();
            let frame = frame.borrow();
            frame
                .leaves
                .iter()
                .filter(|leaf| {
                    let path = doc.path(leaf.info.block);
                    ids.iter()
                        .any(|id| *id == leaf.info.block || path.contains(id))
                })
                .map(|leaf| leaf.bounds())
                .reduce(|a, b| a.union(&b))
        });

        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.state.clone()),
            cx,
        );
        child.paint(window, cx);

        let frame = frame.borrow();
        let style = &self.style;
        // Fork: line numbers beside code blocks (codeblock.rs).
        if self.state.read(cx).code_line_numbers {
            let state = self.state.read(cx);
            let color = style.muted_foreground().opacity(0.6);
            let font = gpui::font(gpui_kit::base::Theme::global(cx).tokens.typography.mono.clone());
            let blocks: Vec<(usize, String)> = frame
                .leaves
                .iter()
                .enumerate()
                .filter_map(|(i, leaf)| {
                    let code = state.model.doc.plain(leaf.info.block)?;
                    let is_code = matches!(state.model.doc.kind(leaf.info.block), Some(super::kind::BlockKindData::CodeBlock { .. }));
                    is_code.then(|| (i, code.to_string()))
                })
                .collect();
            for (i, code) in blocks {
                super::codeblock::paint_line_numbers(&frame.leaves[i], &code, color, font.clone(), window, cx);
            }
        }
        // Fork: misspelled words, dotted (spell.rs).
        if self.state.read(cx).spell_checker.is_some() {
            let red = gpui::hsla(0., 0.85, 0.55, 0.9);
            let state = self.state.read(cx);
            for leaf in &frame.leaves {
                if leaf.info.atomic {
                    continue;
                }
                let text = state.model.doc.inline(leaf.info.block).map(|inline| inline.text()).unwrap_or_default();
                for range in state.misspelled(leaf.info.block) {
                    super::spell::paint_dots(leaf, text, range, red, window);
                }
            }
        }
        // Block handle: a grip in the left edge of the hovered table or code
        // block; clicking the edge node-selects it (`block_handle_at`).
        let mouse = pointer;
        // Tables use the corner handle below instead.
        let hovered = frame
            .leaves
            .iter()
            .filter(|l| state_plain(&self.state, l.info.block, cx))
            .map(|l| l.bounds())
            .find(|b| {
                mouse.y >= b.top()
                    && mouse.y < b.bottom()
                    && mouse.x >= b.left() - px(24.)
                    && mouse.x < b.right()
            });
        if let Some(b) = hovered {
            let grip = Bounds::new(
                point(b.left() - px(14.), b.top() + px(2.)),
                size(px(4.), px(16.).min(b.size.height)),
            );
            window.paint_quad(fill(grip, style.caret().opacity(0.35)).corner_radii(px(2.)));
        }
        // Whole-table handle: a small rounded square with a 2x2 grid glyph
        // at the frame's outer top-left corner, distinct from the thin
        // row / column grips.
        for (handle, active) in table_handles {
            let alpha = if active { 0.9 } else { 0.45 };
            window.paint_quad(gpui::quad(
                handle,
                px(3.),
                style.selection().opacity(if active { 0.45 } else { 0.0 }),
                px(1.),
                style.caret().opacity(alpha),
                gpui::BorderStyle::Solid,
            ));
            let dot = px(2.);
            let c = handle.center();
            for (dx, dy) in [(-2.5, -2.5), (0.5, -2.5), (-2.5, 0.5), (0.5, 0.5)] {
                window.paint_quad(fill(
                    Bounds::new(point(c.x + px(dx), c.y + px(dy)), size(dot, dot)),
                    style.caret().opacity(alpha),
                ));
            }
        }
        // Table grips (D20): only for the hovered column / row, or the
        // line whose menu is open.
        for (table, line, grip) in grips {
            let open = menu_line == Some((table, line));
            let alpha = if open { 0.8 } else { 0.35 };
            window.paint_quad(fill(grip, style.caret().opacity(alpha)).corner_radii(px(2.)));
        }
        if let Some(area) = selected_area {
            let area = area.dilate(px(4.));
            window.paint_quad(gpui::quad(
                area,
                px(4.),
                style.selection().opacity(0.35),
                px(2.),
                style.caret(),
                gpui::BorderStyle::Solid,
            ));
        }
        // D22: where a dragged block would drop.
        if let Some(line) = self.state.read(cx).drop_indicator() {
            window.paint_quad(fill(line, style.caret()).corner_radii(px(1.)));
        }
        if let Some((block, range)) = marked
            && let Some(leaf) = frame.leaf(block)
        {
            let a = leaf.caret_point(range.start);
            let b = leaf.caret_point(range.end);
            let thickness = style.caret_width();
            let underline = Bounds::new(
                point(a.x, a.y + leaf.line_height() - thickness),
                size((b.x - a.x).max(thickness), thickness),
            );
            window.paint_quad(fill(underline, style.composition_underline()));
        }
        if show_caret
            && let Some(pos) = caret
            && let Some(b) = frame.caret_bounds(pos, style.caret_width())
        {
            // Whole device pixels, like the input caret: a 1px line at a
            // fractional x would blur over two pixels.
            let b = crate::support::snap_caret_to_device_pixels(b, window.scale_factor());
            window.paint_quad(fill(b, style.caret()));
        }
        // Fork: where each selection end's bar is, for dragging it.
        let mut end_bars: Vec<(super::BlockPosition, super::BlockPosition, Bounds<Pixels>)> = Vec::new();
        if let Some((start, end)) = selection_ends {
            // A bar at each end, its knob above the start and below the end.
            let knob = px(9.);
            for (pos, above) in [(start, true), (end, false)] {
                if let Some(b) = frame.caret_bounds(pos, px(2.)) {
                    let b = crate::support::snap_caret_to_device_pixels(b, window.scale_factor());
                    // Dragging this end keeps the other one where it is.
                    end_bars.push((if above { end } else { start }, pos, b));
                    window.paint_quad(fill(b, style.caret()));
                    let x = b.origin.x + b.size.width / 2. - knob / 2.;
                    let y = if above { b.origin.y - knob + px(1.) } else { b.origin.y + b.size.height - px(1.) };
                    window.paint_quad(fill(Bounds::new(point(x, y), size(knob, knob)), style.caret()).corner_radii(knob / 2.));
                }
            }
        }
        drop(frame);

        // Mouse: handlers update the entity at event time, never in paint.
        let hitbox = prepaint.hitbox.clone();
        let entity = self.state.clone();
        // Fork: a right click asks the host for its menu, with the
        // misspelled word under it if there is one. The caret stays put.
        {
            let hitbox = prepaint.hitbox.clone();
            let entity = self.state.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Right || !hitbox.is_hovered(window) {
                    return;
                }
                entity.update(cx, |state, cx| {
                    let misspelled = state.misspelled_at(event.position);
                    cx.emit(super::BlockEditorEvent::ContextMenu { at: event.position, misspelled });
                });
                cx.stop_propagation();
            });
        }
        // Fork: a finger put on one end of a touch selection (its bar or
        // knob) drags that end, instead of scrolling the note.
        {
            let entity = self.state.clone();
            window.on_mouse_event(move |event: &gpui::TouchDragEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                match event.phase {
                    gpui::TouchPhase::Started => {
                        // A finger is wide: the bar's surroundings count.
                        let reach = px(22.);
                        let grabbed = end_bars.iter().find(|(_, _, bar)| {
                            let at = event.start_position;
                            at.x >= bar.left() - reach
                                && at.x <= bar.right() + reach
                                && at.y >= bar.top() - reach
                                && at.y <= bar.bottom() + reach
                        });
                        let Some(&(anchor, head, bar)) = grabbed else { return };
                        window.prevent_default();
                        cx.stop_propagation();
                        entity.update(cx, |state, cx| {
                            state.end_drag = Some(bar.center() - event.start_position);
                            let _ = state.set_selection(super::BlockSelection::Text { anchor, head }, cx);
                        });
                    }
                    gpui::TouchPhase::Moved => {
                        entity.update(cx, |state, cx| {
                            if let Some(offset) = state.end_drag {
                                state.mouse_at(event.position + offset, true, cx);
                            }
                        });
                    }
                    _ => entity.update(cx, |state, _| state.end_drag = None),
                }
            });
        }
        // Fork: touch screens select by holding a finger on a word, then
        // dragging to extend the selection (gpui reports it as a long press).
        {
            let hitbox = prepaint.hitbox.clone();
            let entity = self.state.clone();
            window.on_mouse_event(move |event: &gpui::LongPressEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || !hitbox.is_hovered_at(event.start_position, window) {
                    return;
                }
                match event.phase {
                    gpui::TouchPhase::Started => {
                        window.prevent_default();
                        entity.update(cx, |state, cx| {
                            let focus = state.focus_handle.clone();
                            window.focus(&focus, cx);
                            state.mouse_at(event.start_position, false, cx);
                            state.select_word_near(cx);
                        });
                    }
                    gpui::TouchPhase::Moved => {
                        entity.update(cx, |state, cx| state.mouse_at(event.position, true, cx));
                    }
                    _ => {}
                }
                cx.stop_propagation();
            });
        }
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || event.button != MouseButton::Left
                || !hitbox.is_hovered(window)
            {
                return;
            }
            // A table grip selects its row / column and opens the menu;
            // any other click closes an open menu.
            if !event.modifiers.shift
                && entity.update(cx, |state, cx| {
                    let hit = state.click_table_grip(event.position, cx);
                    if !hit {
                        state.close_table_menu(cx);
                    }
                    hit
                })
            {
                let focus = entity.read(cx).focus_handle.clone();
                window.focus(&focus, cx);
                cx.stop_propagation();
                return;
            }
            // A task checkbox toggles without moving the caret or starting
            // a drag; nothing else handles this mouse-down.
            if !event.modifiers.shift
                && entity.update(cx, |state, cx| state.click_checkbox(event.position, cx))
            {
                cx.stop_propagation();
                return;
            }
            entity.update(cx, |state, cx| {
                let focus = state.focus_handle.clone();
                window.focus(&focus, cx);
                // Fork: a tap in an editor that kept its focus while the
                // touch keyboard was swiped away brings the keyboard back.
                if window.last_input_was_touch() && !state.is_readonly() {
                    window.request_virtual_keyboard();
                }
                if secondary_modifier().is_subset_of(&event.modifiers)
                    && state.follow_link_at(event.position, cx)
                {
                    return;
                }
                state.dragging = true;
                if !event.modifiers.shift {
                    state.arm_block_drag(event.position);
                }
                state.mouse_at(event.position, event.modifiers.shift, cx);
                if !event.modifiers.shift && event.click_count >= 2 {
                    // Fork: a double click on HTML or a front matter asks
                    // the host for its source panel.
                    if event.click_count == 2
                        && matches!(state.object_at_caret(), Some(super::CaretObject::Atom { .. } | super::CaretObject::Block { .. }))
                    {
                        state.request_link_edit(cx);
                        return;
                    }
                    state.select_unit(event.click_count >= 3, cx);
                }
            });
        });
        let entity = self.state.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            if event.pressed_button.is_none() {
                entity.update(cx, |state, cx| {
                    state.hover_at(
                        event.position,
                        secondary_modifier().is_subset_of(&event.modifiers),
                        cx,
                    )
                });
                return;
            }
            if event.pressed_button != Some(MouseButton::Left) {
                return;
            }
            entity.update(cx, |state, cx| {
                if state.block_drag_to(event.position, cx) {
                    return;
                }
                if state.dragging {
                    state.mouse_at(event.position, true, cx);
                }
            });
        });
        let entity = self.state.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble {
                entity.update(cx, |state, cx| {
                    state.dragging = false;
                    state.finish_block_drag(cx);
                });
            }
        });
    }
}

/// Pointer reach around a table where its corner handle shows.
const TABLE_HOVER_REACH: f32 = 28.;

fn state_plain(state: &Entity<BlockEditorState>, block: BlockId, cx: &App) -> bool {
    state.read(cx).model.doc.plain(block).is_some()
}
