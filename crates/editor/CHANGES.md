# Changes from gpui-kit-markdown-editor 0.4.1

This crate started as a copy of gpui-kit-markdown-editor 0.4.1 (see
`NOTICE`). The git history of `crates/editor` records every change since
then. In summary, the fork adds:

- **Source-preserving saves:** `canonicalize` exposes the serializer that
  `note-core` uses to write unchanged blocks back byte for byte.
- **Front matter** (`---` YAML, `+++` TOML) kept as an opaque source block.
- **Rendered previews** for math (`$…$`, `$$…$$`) and Mermaid diagrams,
  drawn by `note-render`.
- **Pictures** with sizes, descriptions and web images; **video, audio and
  embeds** as cards.
- **GitHub alerts, footnotes, `[TOC]`, wiki links,** superscript and
  subscript, and the HTML that READMEs use.
- **Tables:** column widths that fit their text, Tab navigation, pasting
  cells from spreadsheets.
- **Code blocks:** a language picker and optional line numbers.
- **Find and replace, spelling marks** and typing help (paired brackets and
  quotes, smart punctuation, emoji).
- **Editing panels** for links, pictures and HTML blocks.
- **Rich clipboard hooks:** `BlockEditorEvent::Copied`, and
  `apply_paste_markdown` for pastes converted from HTML.
- **Typewriter scrolling** (`caret_bounds`) and source mode support.
- **Right-to-left text:** blocks follow the direction of their text; code
  stays left to right.
- Unique element ids for extra nodes, which GPUI's accessibility tree
  requires.
