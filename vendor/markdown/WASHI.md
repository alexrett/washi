# markdown, Washi's copy

`markdown` 1.0.0 from crates.io (MIT, see `license`), the Markdown parser
behind the editor (`gpui-base`'s `to_mdast`), used by `[patch.crates-io]` in
the workspace `Cargo.toml`. The dev-dependencies were left out (no tests or
benches here).

One change, in `src/util/edit_map.rs`: `add_impl` looked for an earlier
change at the same event index by scanning every change so far, so a
document's parse cost grew with the square of its edits. Every GFM table
cell adds edits, and a 1 MB note made of tables took about 6 s to parse.
`EditMap` now keeps a `BTreeMap` from event index to its place in `map`,
and the result is the same.
