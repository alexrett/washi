# Changes from upstream gpui-kit-markdown-editor 0.4.1

- Front matter (`---` YAML), math blocks (`$$`) and inline math (`$`) are
  kept as opaque source atoms instead of being turned into a heading, a code
  block or escaped text. `markdown_editor::extensions()` enables front matter.
- `markdown_editor::canonicalize` exposes the model's Markdown serializer for
  source-preserving saves (see `crates/core`).
