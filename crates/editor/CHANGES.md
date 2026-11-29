# Changes from upstream gpui-kit-markdown-editor 0.4.1

- Front matter (`---` YAML, `+++` TOML) is kept as an opaque source atom
  instead of being turned into a heading. `markdown_editor::extensions()`
  enables front matter.
- `markdown_editor::canonicalize` exposes the model's Markdown serializer for
  source-preserving saves (see `crates/core`).
- Mermaid diagrams and math get a rendered preview under their code block
  (`preview.rs`, rendering in `crates/render`). `$$` math blocks are
  editable code blocks with the internal language `$$` and serialize back
  to `$$` fences; inline `$…$` math is drawn in the line.
- Element ids of extra nodes of one block are unique (a preview node used to
  repeat its code block's id, which GPUI's accessibility tree rejects).
- `BlockEditorState::caret_bounds` reports where the caret is drawn (for
  typewriter scrolling).
- Rich clipboard hooks: `BlockEditorEvent::Copied` after a copy or cut,
  and `BlockEditorState::apply_paste_markdown` to resolve an intercepted
  paste with Markdown converted from clipboard HTML.
