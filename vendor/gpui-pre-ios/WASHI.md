# gpui-pre-ios 0.3.14, patched for Washi

A copy of the crates.io release (Apache-2.0, from zed-industries/zed), used by
`crates/mobile` through `[patch.crates-io]` in the workspace `Cargo.toml`.

Changes:
- `src/ios/text_input.rs`: the text view answers `paste:` (⌘V and the edit
  menu) and hands the pasteboard text to the input handler's `paste`.
- `src/ios/text_input.rs` + `src/ios/window.rs`: Backspace at the start of the
  input's text (where UIKit's `deleteBackward` has nothing to delete) is
  sent to GPUI as a Backspace key, so a block editor can merge blocks.
- `src/ios/text_input.rs`: `paste:` with only a picture on the pasteboard
  still reaches the handler (with empty text), so the app can insert it.
- `src/ios/text_input.rs` + `src/ios/window.rs`: `copy:`, `cut:` and
  `selectAll:` (⌘C, ⌘X, ⌘A on a hardware keyboard) are sent to GPUI as those
  keystrokes.
- `src/ios/text_input.rs` + `src/ios/window.rs`: Return (a "\n" typed while
  no text is being composed) is sent to GPUI as an Enter key, never also as
  text: the app decides what Enter does (split a block, submit a field), and a
  submit that moves focus would otherwise hand the line break to the next
  input.
- `src/ios/text_input.rs`: the space bar held down (the keyboard's trackpad)
  moves the caret. `beginFloatingCursorAtPoint:` and its siblings put the caret
  under the finger inside the text the input reports (one editor block), and
  send arrow keys toward the finger past it, so the caret crosses blocks.
