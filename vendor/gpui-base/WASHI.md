# gpui-base, Washi's copy

`gpui-base` 0.11.0 from crates.io (part of gpui-kit, Apache-2.0), used by
`[patch.crates-io]` in the workspace `Cargo.toml`. Tests and benches were
left out, and their `[[test]]` and `[[bench]]` sections with them.

Changes, all in `src/text/node.rs`, for right-to-left text (Arabic,
Hebrew). A block's direction is its text's (`BlockNode::is_rtl`: the first
letter with a strong direction), so a Hebrew note mirrors in an English
interface and an English note doesn't in a Hebrew one.

- List items: a right-to-left item has its marker or task checkbox on the
  right, and its continuation paragraphs and nested lists indent from the
  right.
- Quotes: a right-to-left quote has its bar on the right.
- Tables: a right-to-left table runs its columns from the right, with the
  dividers on the matching side.

The editor (`crates/editor`, `task_checkbox_at`) takes a click on either
side of a task's first line as a click on its checkbox.

- Code blocks: `text_ltr_base` and left alignment, so a line of code that
  is mostly Arabic or Hebrew (a comment) still reads from the left.
