//! Washi: wrapped lines with right-to-left text (Arabic, Hebrew…).
//!
//! The platform shaper lays a paragraph out as one line in visual order, and
//! `LineLayout::compute_wrap_boundaries` cuts that visual sequence into
//! lines. For right-to-left text that puts the paragraph's end on the first
//! line. Unicode's bidi algorithm (UAX #9) breaks lines in logical order and
//! then reorders each line on its own, which is what [`wrap`] does: it
//! returns a layout whose glyphs run line after line, each line in its
//! visual order, with x growing along the whole sequence. Painting and the
//! wrap boundaries work on it unchanged.
//!
//! A paragraph whose base direction is right to left lines up on the right
//! of the wrap width; [`position_for_index`] and [`index_for_position`]
//! place the caret and hit-test with that alignment, and inside
//! right-to-left runs (the caret before a letter is on its right).

use std::ops::Range;

use smallvec::SmallVec;
use unicode_bidi::{BidiInfo, Level};
use unicode_segmentation::UnicodeSegmentation as _;

use super::{LineLayout, LineWrapper, ShapedGlyph, ShapedRun, WrapBoundary, WrappedLineLayout};
use super::DecorationRun;
use crate::{
    App, Bounds, FontId, Pixels, Point, Result, StrikethroughStyle, TextAlign, UnderlineStyle,
    Window, black, fill, point, px, size, underline_y_offset,
};

/// Whether `text` has letters of a right-to-left script.
pub(crate) fn has_rtl(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c as u32,
            0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF)
    })
}

/// A grapheme cluster's glyphs (a letter and its marks, which the
/// reordering keeps together), as one unit of the line.
struct Glyph {
    /// Where its cluster starts in the text; every glyph of it takes this
    /// index, so carets and hit tests never land inside it.
    index: usize,
    /// Its glyphs and their x from the cluster's left edge.
    parts: Vec<(FontId, ShapedGlyph, Pixels)>,
    advance: Pixels,
}

/// `layout` (one line, the shaper's visual order) wrapped at `wrap_width`
/// the bidi way. Returns the reordered layout, its wrap boundaries, and
/// whether the paragraph's base direction is right to left.
pub(crate) fn wrap(
    layout: &LineLayout,
    text: &str,
    wrap_width: Pixels,
    max_lines: Option<usize>,
    ltr_base: bool,
) -> (LineLayout, SmallVec<[WrapBoundary; 1]>, bool) {
    // The shaper's glyphs left to right, with their advances. CoreText
    // lists them in visual order; cosmic-text (Android) in text order, with
    // x falling along right-to-left runs, so sort by x (stably: a letter
    // and its marks share one).
    let mut flat: Vec<(FontId, &ShapedGlyph)> = layout
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
        .collect();
    flat.sort_by(|a, b| a.1.position.x.partial_cmp(&b.1.position.x).unwrap_or(std::cmp::Ordering::Equal));
    let clusters: Vec<usize> = text.grapheme_indices(true).map(|(i, _)| i).collect();
    let cluster_of = |index: usize| clusters[clusters.partition_point(|start| *start <= index).max(1) - 1];
    let mut glyphs: Vec<Glyph> = Vec::new();
    for (font_id, glyph) in &flat {
        let index = cluster_of(glyph.index);
        match glyphs.last_mut() {
            Some(last) if last.index == index => {
                let left = last.parts[0].1.position.x;
                last.parts.push((*font_id, (*glyph).clone(), glyph.position.x - left));
            }
            _ => glyphs.push(Glyph { index, parts: vec![(*font_id, (*glyph).clone(), px(0.))], advance: px(0.) }),
        }
    }
    for i in 0..glyphs.len() {
        let next = glyphs.get(i + 1).map_or(layout.width, |next| next.parts[0].1.position.x);
        glyphs[i].advance = next - glyphs[i].parts[0].1.position.x;
    }

    // Widths of logical ranges: prefix sums over the clusters in text order.
    let mut by_index: Vec<(usize, Pixels)> = glyphs.iter().map(|g| (g.index, g.advance)).collect();
    by_index.sort_by_key(|(index, _)| *index);
    let mut sums = Vec::with_capacity(by_index.len() + 1);
    sums.push(px(0.));
    for (_, advance) in &by_index {
        sums.push(*sums.last().unwrap() + *advance);
    }
    let width = |range: Range<usize>| {
        let start = by_index.partition_point(|(index, _)| *index < range.start);
        let end = by_index.partition_point(|(index, _)| *index < range.end);
        sums[end.max(start)] - sums[start]
    };
    let mut starts: Vec<usize> = by_index.iter().map(|(index, _)| *index).collect();
    starts.dedup();
    let visible_end = |start: usize, end: usize| start + text[start..end].trim_end().len();

    // Lines in logical order: break at the last opportunity that fits.
    let mut breaks: Vec<usize> = LineWrapper::break_indices(text)
        .filter(|index| *index > 0 && starts.binary_search(index).is_ok())
        .collect();
    breaks.push(text.len());
    breaks.dedup();
    let mut lines: Vec<Range<usize>> = Vec::new();
    let mut start = 0;
    let mut fits: Option<usize> = None;
    let mut i = 0;
    while i < breaks.len() {
        if max_lines.is_some_and(|max| lines.len() + 1 >= max) {
            break;
        }
        let end = breaks[i];
        if end <= start {
            i += 1;
            continue;
        }
        if width(start..visible_end(start, end)) <= wrap_width {
            fits = Some(end);
            i += 1;
            continue;
        }
        if let Some(fit) = fits.take() {
            lines.push(start..fit);
            start = fit;
            continue;
        }
        // One word wider than the line: break between its glyphs.
        let mut cut = start;
        for &next in starts.iter().filter(|next| **next > start && **next < end) {
            if width(start..next) <= wrap_width || cut == start {
                cut = next;
            } else {
                break;
            }
        }
        if cut == start {
            cut = end;
        }
        lines.push(start..cut);
        start = cut;
    }
    if start < text.len() || lines.is_empty() {
        lines.push(start..text.len());
    }

    // Each line in its own visual order.
    let info = BidiInfo::new(text, ltr_base.then(Level::ltr));
    let rtl = info.paragraphs.first().is_some_and(|p| p.level.is_rtl());
    let mut runs: Vec<ShapedRun> = Vec::new();
    let mut boundaries = SmallVec::new();
    let mut x = px(0.);
    for (line_ix, line) in lines.iter().enumerate() {
        let mut order: Vec<&Glyph> = Vec::new();
        match info.paragraphs.iter().find(|p| p.range.contains(&line.start)) {
            Some(paragraph) if !line.is_empty() => {
                let line = line.start..line.end.min(paragraph.range.end);
                let (levels, visual) = info.visual_runs(paragraph, line);
                for run in visual {
                    let mut members: Vec<&Glyph> =
                        glyphs.iter().filter(|g| run.contains(&g.index)).collect();
                    // Stable: a cluster's glyphs (a letter and its marks) keep their order.
                    if levels[run.start].is_rtl() {
                        members.sort_by(|a, b| b.index.cmp(&a.index));
                    } else {
                        members.sort_by_key(|g| g.index);
                    }
                    order.extend(members);
                }
            }
            _ => order.extend(glyphs.iter().filter(|g| line.contains(&g.index))),
        }
        for (k, g) in order.into_iter().enumerate() {
            for (part_ix, (font_id, glyph, offset)) in g.parts.iter().enumerate() {
                let mut glyph = glyph.clone();
                glyph.position.x = x + *offset;
                glyph.index = g.index;
                match runs.last_mut() {
                    Some(run) if run.font_id == *font_id => run.glyphs.push(glyph),
                    _ => runs.push(ShapedRun { font_id: *font_id, glyphs: vec![glyph] }),
                }
                if k == 0 && part_ix == 0 && line_ix > 0 {
                    let run_ix = runs.len() - 1;
                    boundaries.push(WrapBoundary { run_ix, glyph_ix: runs[run_ix].glyphs.len() - 1 });
                }
            }
            x += g.advance;
        }
    }
    let layout = LineLayout {
        font_size: layout.font_size,
        width: x,
        ascent: layout.ascent,
        descent: layout.descent,
        runs,
        len: layout.len,
    };
    (layout, boundaries, rtl)
}

/// One visual line of a wrapped layout made by [`wrap`].
struct Line {
    /// Its glyphs as (text index, x, advance), left to right.
    glyphs: Vec<(usize, Pixels, Pixels)>,
    start_x: Pixels,
    end_x: Pixels,
    /// The text it holds, in logical order.
    range: Range<usize>,
}

fn lines(layout: &WrappedLineLayout) -> Vec<Line> {
    let unwrapped = &layout.unwrapped_layout;
    let flat: Vec<(usize, Pixels, bool)> = unwrapped
        .runs
        .iter()
        .enumerate()
        .flat_map(|(run_ix, run)| {
            run.glyphs.iter().enumerate().map(move |(glyph_ix, glyph)| {
                let starts_line = layout
                    .wrap_boundaries
                    .iter()
                    .any(|b| b.run_ix == run_ix && b.glyph_ix == glyph_ix);
                (glyph.index, glyph.position.x, starts_line)
            })
        })
        .collect();
    let mut out: Vec<Line> = Vec::new();
    let mut current: Vec<(usize, Pixels, Pixels)> = Vec::new();
    let mut start_x = px(0.);
    for (k, (index, x, starts_line)) in flat.iter().enumerate() {
        if *starts_line && !current.is_empty() {
            out.push(Line { glyphs: std::mem::take(&mut current), start_x, end_x: *x, range: 0..0 });
            start_x = *x;
        }
        let next = flat.get(k + 1).map_or(unwrapped.width, |(_, x, _)| *x);
        current.push((*index, *x, next - *x));
    }
    out.push(Line { glyphs: current, start_x, end_x: unwrapped.width, range: 0..0 });
    // Logical ranges: from a line's first character to the next line's.
    let firsts: Vec<usize> = out
        .iter()
        .map(|line| line.glyphs.iter().map(|g| g.0).min().unwrap_or(unwrapped.len))
        .collect();
    for (i, line) in out.iter_mut().enumerate() {
        let start = if i == 0 { 0 } else { firsts[i] };
        let end = firsts.get(i + 1).copied().unwrap_or(unwrapped.len);
        line.range = start..end;
    }
    out
}

/// Whether the glyph at `k` of `line` belongs to a right-to-left run: the
/// text index falls along the line where it grows from right to left.
fn glyph_is_rtl(line: &Line, k: usize, base_rtl: bool) -> bool {
    let index = line.glyphs[k].0;
    let after = line.glyphs[k + 1..].iter().map(|g| g.0).find(|i| *i != index);
    let before = line.glyphs[..k].iter().rev().map(|g| g.0).find(|i| *i != index);
    match (before, after) {
        (_, Some(after)) if after < index => true,
        (Some(before), _) if before > index => true,
        (None, None) => base_rtl,
        _ => false,
    }
}

/// How far a line moves right: right-to-left paragraphs line up on the
/// right of the wrap width.
fn line_offset(layout: &WrappedLineLayout, line: &Line) -> Pixels {
    match layout.wrap_width {
        Some(wrap_width) if layout.rtl => (wrap_width - (line.end_x - line.start_x)).max(px(0.)),
        _ => px(0.),
    }
}

/// The caret's position before the character at `index`.
pub(crate) fn position_for_index(
    layout: &WrappedLineLayout,
    index: usize,
    line_height: Pixels,
) -> Option<Point<Pixels>> {
    if index > layout.len() {
        return None;
    }
    let lines = lines(layout);
    let (line_ix, line) = lines
        .iter()
        .enumerate()
        .find(|(_, line)| index <= line.range.end)
        .or_else(|| lines.iter().enumerate().last())?;
    let x = caret_x(line, index, layout.rtl);
    Some(point(line_offset(layout, line) + x - line.start_x, line_height * line_ix as f32))
}

fn caret_x(line: &Line, index: usize, base_rtl: bool) -> Pixels {
    // The glyph holding `index`: the one with the greatest text index up to it.
    let found = line
        .glyphs
        .iter()
        .enumerate()
        .filter(|(_, g)| g.0 <= index)
        .max_by_key(|(k, g)| (g.0, usize::MAX - k));
    if index >= line.range.end || found.is_none() {
        // The end of the line: its left end in right-to-left text.
        return if base_rtl { line.start_x } else { line.end_x };
    }
    let (k, &(glyph_index, x, advance)) = found.unwrap();
    let rtl = glyph_is_rtl(line, k, base_rtl);
    let before = glyph_index == index;
    match (rtl, before) {
        (false, true) | (true, false) => x,
        (false, false) | (true, true) => x + advance,
    }
}

/// The character boundary at `position` (see `WrappedLineLayout::index_for_position`).
pub(crate) fn index_for_position(
    layout: &WrappedLineLayout,
    position: Point<Pixels>,
    line_height: Pixels,
    closest: bool,
) -> Result<usize, usize> {
    let lines = lines(layout);
    let line_ix = (position.y / line_height).max(0.) as usize;
    let Some(line) = lines.get(line_ix) else {
        return Err(layout.len());
    };
    let x = position.x - line_offset(layout, line) + line.start_x;
    let (left_end, right_end) = if layout.rtl {
        (line.range.end, line.range.start)
    } else {
        (line.range.start, line.range.end)
    };
    if x < line.start_x {
        return Err(left_end);
    }
    if x >= line.end_x {
        return Err(right_end);
    }
    let Some((k, &(index, glyph_x, advance))) = line
        .glyphs
        .iter()
        .enumerate()
        .find(|(_, g)| x >= g.1 && x < g.1 + g.2.max(px(0.01)))
        .or_else(|| line.glyphs.iter().enumerate().last())
    else {
        return Err(left_end);
    };
    if !closest {
        return Ok(index);
    }
    // The next character boundary after this glyph's, in text order.
    let next = line
        .glyphs
        .iter()
        .map(|g| g.0)
        .filter(|i| *i > index)
        .min()
        .unwrap_or(line.range.end);
    let past_middle = x >= glyph_x + advance / 2.;
    let rtl = glyph_is_rtl(line, k, layout.rtl);
    Ok(if past_middle != rtl { next } else { index })
}

/// Where a glyph of a [`wrap`] layout goes on screen.
struct Placed<'a> {
    line: usize,
    x: Pixels,
    width: Pixels,
    font_id: FontId,
    glyph: &'a ShapedGlyph,
    /// Its decoration run.
    style: Option<usize>,
}

/// The glyphs of a [`wrap`] layout placed line by line: each line's x
/// follows `align` within `align_width`, as `paint_line` aligns them.
fn place<'a>(
    layout: &'a WrappedLineLayout,
    origin: Point<Pixels>,
    align: TextAlign,
    align_width: Option<Pixels>,
    runs: &[DecorationRun],
) -> Vec<Placed<'a>> {
    let unwrapped = &layout.unwrapped_layout;
    let mut starts = Vec::with_capacity(runs.len());
    let mut at = 0usize;
    for run in runs {
        starts.push(at);
        at += run.len as usize;
    }
    let style_of = |index: usize| {
        (index < at).then(|| starts.partition_point(|start| *start <= index).saturating_sub(1))
    };
    let mut flat: Vec<(usize, FontId, &ShapedGlyph)> = Vec::new();
    let mut line = 0;
    for (run_ix, run) in unwrapped.runs.iter().enumerate() {
        for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
            if layout.wrap_boundaries.iter().any(|b| b.run_ix == run_ix && b.glyph_ix == glyph_ix) {
                line += 1;
            }
            flat.push((line, run.font_id, glyph));
        }
    }
    let line_count = line + 1;
    let mut line_start = vec![unwrapped.width; line_count];
    let mut line_end = vec![unwrapped.width; line_count];
    for (k, (line, _, glyph)) in flat.iter().enumerate() {
        if k == 0 || flat[k - 1].0 != *line {
            line_start[*line] = glyph.position.x;
            if *line > 0 {
                line_end[*line - 1] = glyph.position.x;
            }
        }
    }
    let align_width = align_width.unwrap_or(unwrapped.width);
    let offset = |line: usize| {
        let width = line_end[line] - line_start[line];
        origin.x
            + match align {
                TextAlign::Left => px(0.),
                TextAlign::Center => (align_width - width) / 2.,
                TextAlign::Right => align_width - width,
            }
            - line_start[line]
    };
    flat.iter()
        .enumerate()
        .map(|(k, (line, font_id, glyph))| {
            let next = match flat.get(k + 1) {
                Some((next_line, _, next)) if next_line == line => next.position.x,
                _ => line_end[*line],
            };
            Placed {
                line: *line,
                x: offset(*line) + glyph.position.x,
                width: next - glyph.position.x,
                font_id: *font_id,
                glyph,
                style: style_of(glyph.index),
            }
        })
        .collect()
}

/// Runs of glyphs on one line that share `key`, as (line, left, right, key).
fn segments<K: PartialEq + Copy>(
    placed: &[Placed],
    key: impl Fn(&Placed) -> Option<K>,
) -> Vec<(usize, Pixels, Pixels, K)> {
    let mut out: Vec<(usize, Pixels, Pixels, K)> = Vec::new();
    for p in placed {
        let Some(k) = key(p) else { continue };
        match out.last_mut() {
            Some(last) if last.0 == p.line && last.3 == k && (last.2 - p.x).abs() < px(0.5) => {
                last.2 = p.x + p.width;
            }
            _ => out.push((p.line, p.x, p.x + p.width, k)),
        }
    }
    out
}

/// Paints a [`wrap`] layout's backgrounds. `paint_line_background` walks
/// the decoration runs forward along the glyphs, which only works when
/// their text indices grow left to right; here each glyph finds its run.
pub(crate) fn paint_background(
    origin: Point<Pixels>,
    layout: &WrappedLineLayout,
    line_height: Pixels,
    align: TextAlign,
    align_width: Option<Pixels>,
    runs: &[DecorationRun],
    window: &mut Window,
) {
    let placed = place(layout, origin, align, align_width, runs);
    window.paint_layer(|window| {
        for (line, left, right, color) in
            segments(&placed, |p| p.style.and_then(|s| runs[s].background_color))
        {
            window.paint_quad(fill(
                Bounds { origin: point(left, origin.y + line_height * line as f32), size: size(right - left, line_height) },
                color,
            ));
        }
    });
}

/// Paints a [`wrap`] layout's glyphs, underlines and strikethroughs, each
/// glyph in its own decoration run's style (see [`paint_background`]).
pub(crate) fn paint(
    origin: Point<Pixels>,
    layout: &WrappedLineLayout,
    line_height: Pixels,
    align: TextAlign,
    align_width: Option<Pixels>,
    runs: &[DecorationRun],
    window: &mut Window,
    cx: &mut App,
) -> Result<()> {
    let placed = place(layout, origin, align, align_width, runs);
    let unwrapped = &layout.unwrapped_layout;
    let padding_top = (line_height - unwrapped.ascent - unwrapped.descent) / 2.;
    let baseline = padding_top + unwrapped.ascent;
    let underline_y = underline_y_offset(line_height, unwrapped.ascent, unwrapped.descent);
    let text_system = cx.text_system().clone();
    window.paint_layer(|window| {
        let underlines = segments(&placed, |p| {
            p.style.and_then(|s| {
                runs[s].underline.map(|u| UnderlineStyle {
                    color: Some(u.color.unwrap_or(runs[s].color)),
                    thickness: u.thickness,
                    wavy: u.wavy,
                })
            })
        });
        for (line, left, right, style) in underlines {
            let y = origin.y + line_height * line as f32 + underline_y;
            window.paint_underline(point(left, y), right - left, &style);
        }
        let strikes = segments(&placed, |p| {
            p.style.and_then(|s| {
                runs[s].strikethrough.map(|st| StrikethroughStyle {
                    color: Some(st.color.unwrap_or(runs[s].color)),
                    thickness: st.thickness,
                })
            })
        });
        for (line, left, right, style) in strikes {
            let y = origin.y + line_height * line as f32 + (unwrapped.ascent * 0.5 + baseline) * 0.5;
            window.paint_strikethrough(point(left, y), right - left, &style);
        }
        let content = window.content_mask().bounds;
        for p in &placed {
            let glyph_origin = point(p.x, origin.y + line_height * p.line as f32);
            let bounds = Bounds {
                origin: glyph_origin,
                size: text_system.bounding_box(p.font_id, unwrapped.font_size).size,
            };
            if !bounds.intersects(&content) {
                continue;
            }
            let at = glyph_origin + point(px(0.), baseline + p.glyph.position.y);
            if p.glyph.is_emoji {
                window.paint_emoji(at, p.font_id, p.glyph.id, unwrapped.font_size)?;
            } else {
                let color = p.style.map_or(black(), |s| runs[s].color);
                window.paint_glyph(at, p.font_id, p.glyph.id, unwrapped.font_size, color)?;
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GlyphId;

    /// A one-line layout of `text` as a shaper lays it out: every character
    /// 10 px wide, in the visual order `unicode-bidi` gives the whole line.
    fn shaped(text: &str) -> LineLayout {
        let info = BidiInfo::new(text, None);
        let mut glyphs = Vec::new();
        let mut x = px(0.);
        for paragraph in &info.paragraphs {
            let (levels, runs) = info.visual_runs(paragraph, paragraph.range.clone());
            for run in runs {
                let mut chars: Vec<usize> = text[run.clone()].char_indices().map(|(i, _)| run.start + i).collect();
                if levels[run.start].is_rtl() {
                    chars.reverse();
                }
                for index in chars {
                    // The glyph id remembers the character, for `visual_lines`.
                    glyphs.push(ShapedGlyph { id: GlyphId(index as u32), position: point(x, px(0.)), index, is_emoji: false });
                    x += px(10.);
                }
            }
        }
        LineLayout {
            font_size: px(10.),
            width: x,
            ascent: px(8.),
            descent: px(2.),
            runs: vec![ShapedRun { font_id: FontId(0), glyphs }],
            len: text.len(),
        }
    }

    /// The text of each visual line, left to right.
    fn visual_lines(text: &str, layout: &LineLayout, boundaries: &[WrapBoundary]) -> Vec<String> {
        let mut out = vec![String::new()];
        for (run_ix, run) in layout.runs.iter().enumerate() {
            for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
                if boundaries.iter().any(|b| b.run_ix == run_ix && b.glyph_ix == glyph_ix) {
                    out.push(String::new());
                }
                out.last_mut().unwrap().push(text[glyph.id.0 as usize..].chars().next().unwrap());
            }
        }
        out
    }

    #[test]
    fn hebrew_lines_break_in_reading_order() {
        let text = "אבג דהו זחט";
        let (layout, boundaries, rtl) = wrap(&shaped(text), text, px(35.), None, false);
        assert!(rtl);
        assert_eq!(visual_lines(text, &layout, &boundaries), vec![" גבא", " והד", "טחז"]);
    }

    #[test]
    fn mixed_line_keeps_latin_left_to_right() {
        let text = "שלום abc def עולם";
        let (layout, boundaries, rtl) = wrap(&shaped(text), text, px(95.), None, false);
        assert!(rtl);
        // Logical lines: "שלום abc " and "def עולם"; each reordered.
        assert_eq!(visual_lines(text, &layout, &boundaries), vec![" abc םולש", "םלוע def"]);
    }

    #[test]
    fn glyphs_in_text_order_wrap_the_same() {
        // cosmic-text lists glyphs in text order, x falling in right-to-left runs.
        let text = "אבג דהו זחט";
        let mut layout = shaped(text);
        layout.runs[0].glyphs.sort_by_key(|g| g.index);
        let (layout, boundaries, _) = wrap(&layout, text, px(35.), None, false);
        assert_eq!(visual_lines(text, &layout, &boundaries), vec![" גבא", " והד", "טחז"]);
    }

    #[test]
    fn a_mark_stays_with_its_letter() {
        // «تمّت»: the shadda (ّ) belongs to the mim before it.
        let text = "تمّت عمل";
        let (layout, boundaries, _) = wrap(&shaped(text), text, px(55.), None, false);
        let lines = visual_lines(text, &layout, &boundaries);
        assert_eq!(lines[0], " تّمت");
        // Both of the cluster's glyphs carry its start, the mim's index.
        let indices: Vec<usize> = layout.runs[0].glyphs.iter().map(|g| g.index).collect();
        assert_eq!(&indices[..5], &[8, 6, 2, 2, 0]);
    }

    #[test]
    fn caret_and_hit_testing_follow_right_alignment() {
        let text = "אבג דהו";
        let (layout, wrap_boundaries, rtl) = wrap(&shaped(text), text, px(100.), None, false);
        let wrapped = WrappedLineLayout {
            unwrapped_layout: std::sync::Arc::new(layout),
            wrap_boundaries,
            wrap_width: Some(px(100.)),
            bidi: true,
            rtl,
        };
        let h = px(20.);
        // The start of the text is at the right edge; its end 70 px to the left.
        assert_eq!(position_for_index(&wrapped, 0, h), Some(point(px(100.), px(0.))));
        assert_eq!(position_for_index(&wrapped, text.len(), h), Some(point(px(30.), px(0.))));
        // After the first letter (2 bytes): 10 px in from the right.
        assert_eq!(position_for_index(&wrapped, 2, h), Some(point(px(90.), px(0.))));
        // Clicking the right half of the first letter puts the caret before it.
        assert_eq!(index_for_position(&wrapped, point(px(97.), px(5.)), h, true), Ok(0));
        assert_eq!(index_for_position(&wrapped, point(px(92.), px(5.)), h, true), Ok(2));
        // Left of the text: its end.
        assert_eq!(index_for_position(&wrapped, point(px(5.), px(5.)), h, true), Err(text.len()));
    }

    #[test]
    fn code_keeps_a_left_to_right_base() {
        // A comment in Hebrew after the indentation and `#`: the line reads
        // from the left, the indentation first, as in any code editor.
        let text = "    # שלום";
        let (layout, _, rtl) = wrap(&shaped(text), text, px(1000.), None, true);
        assert!(!rtl);
        let indices: Vec<usize> = layout.runs.iter().flat_map(|r| r.glyphs.iter().map(|g| g.index)).collect();
        assert_eq!(&indices[..6], &[0, 1, 2, 3, 4, 5]);
        let (_, _, rtl) = wrap(&shaped(text), text, px(1000.), None, false);
        assert!(rtl);
    }
}
