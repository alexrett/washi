# cosmic-text, Washi's copy

`cosmic-text` 0.19.0 from crates.io (MIT or Apache-2.0), the shaper behind
GPUI's text on Android (`gpui-pre-wgpu`), used by `[patch.crates-io]` in the
workspace `Cargo.toml`. Benches, tests and samples were left out, and the
`[[test]]` and `[[bench]]` sections with them.

One change, in `src/shape.rs` (`ShapeLine::layout_spans`): an unwrapped
line whose first span runs against the paragraph's direction (a number
opening an Arabic or Hebrew line, as in «71 كلمة») got an empty range for
that span, so its glyphs were never laid out. Without a start position the
span is now whole; the start-position case (wrapped lines) is unchanged.
