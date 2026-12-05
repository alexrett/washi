# gpui-pre, Washi's copy

`gpui-pre` 0.3.14 from crates.io (Zed's `gpui`, Apache-2.0), used by
`[patch.crates-io]` in the workspace `Cargo.toml`. Benches, examples and
tests were left out, and the `[[example]]` sections with them.

Changes, all for right-to-left text (Arabic, Hebrew):

- `text_system/bidi.rs` (new): a wrapped paragraph with right-to-left
  letters breaks the way Unicode's bidi algorithm (UAX #9) says: lines in
  logical order, then each line reordered on its own (`unicode-bidi`),
  a grapheme cluster (a letter and its marks) at a time.
  Upstream cuts the shaper's visual-order line into pieces, which puts an
  Arabic paragraph's last line first and makes a clamped preview show its
  end. Unit tests at the bottom of the file; they run from a small harness
  crate, since this copy has no test assets.
- `WrappedLineLayout` gained `bidi` (wrapped by `bidi.rs`) and `rtl` (the
  paragraph's base direction). `layout_wrapped_line` takes the bidi path
  when the text has right-to-left letters and a wrap width.
- `WrappedLineLayout::position_for_index` and `index_for_position` hand
  bidi layouts to `bidi.rs`: the caret sits right-aligned and on the right
  side of a right-to-left letter.
- `WrappedLine::paint` and `paint_background`: a right-to-left paragraph
  set to the default left alignment lines up on the right of its wrap width.
- `WrappedLine::paint` and `paint_background` paint bidi layouts with
  `bidi::paint` and `bidi::paint_background`: upstream walks the
  decoration runs forward along the glyphs, which only works when text
  indices grow left to right, so colors, highlights and underlines in
  right-to-left text landed on the wrong letters or not at all. Each glyph
  now finds its own run.
- `TextStyle::ltr_base` (`Styled::text_ltr_base`), carried by
  `WindowTextSystem::shape_text_with_base` and
  `LineLayoutCache::layout_wrapped_line_with_base` (part of the cache key):
  wrapped lines get a left-to-right base direction even when their first
  strong letter is right-to-left, so a code comment in Arabic or Hebrew
  keeps its indentation and stays on the left. `shape_text` passes `false`.
