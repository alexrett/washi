# Architecture

Washi is one Cargo workspace. The desktop and mobile apps share the editor,
the Markdown core and the renderers; each platform adds its own shell.

## Crates

| Crate | Package | Role |
|---|---|---|
| `crates/app` | `washi` | Desktop app: windows, tabs, sidebar, menus, settings, shortcuts, clipboard, print, spelling |
| `crates/mobile` | `washi-mobile` | iPhone, iPad and Android app: note list, editor, storage and sync settings |
| `crates/android` | `washi-android` | `libwashi.so` and the Gradle project that wraps it in an Android app |
| `crates/editor` | `editor` | Block-based WYSIWYG Markdown editor, a fork of `gpui-kit-markdown-editor` |
| `crates/shared` | `washi-shared` | GPUI pieces used by desktop and mobile: themes, pictures, HTTP, text direction, completion, git sync and GitHub sign-in |
| `crates/core` | `note-core` | No GUI: files, session, settings, keymap, source-preserving saves, HTML to Markdown, search |
| `crates/render` | `note-render` | No GUI: Mermaid (merman) and math (RaTeX) to SVG |
| `crates/export` | `note-export` | No GUI: HTML, Word, PDF (Typst) and slides |
| `crates/l10n` | `note-l10n` | Interface texts, one JSON file per language |
| `crates/ai` | `washi-ai` | No GUI: runs installed assistant CLIs (Claude Code, Codex, Gemini CLI, Ollama) |
| `crates/gitsync` | `washi-gitsync` | No GUI: Git through libgit2 and the GitHub API (no `git` command needed); on a computer it also uses git's and ssh's own setup |
| `crates/xtask` | `xtask` | Build helpers: icons, macOS language folders |

The GUI-free crates are tested with plain `cargo test`; they do not depend
on GPUI.

## UI framework

The UI is [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui)
(the crates.io release `gpui-pre`) with the
[gpui-kit](https://github.com/longbridge/gpui-kit) components. GPUI is not
at 1.0 yet and changes often, so versions are pinned exactly in
`Cargo.toml` and upgraded on purpose.

### Vendored crates

`vendor/` holds patched copies of upstream crates, wired in through
`[patch.crates-io]` in the workspace `Cargo.toml`. Each has a `WASHI.md`
that names its source, its license and every change:

| Copy | Why |
|---|---|
| `vendor/gpui-pre` | Right-to-left text: bidirectional line breaking and reordering, and a left-to-right base for code |
| `vendor/gpui-base` | Lists, tasks and quotes mirror in right-to-left text; code blocks stay left to right |
| `vendor/gpui-pre-ios` | iOS backend fixes |
| `vendor/gpui-pre-wgpu` | The wgpu renderer with OpenGL on Android |
| `vendor/gpui-android` | GPUI's Android backend, from a community port of Zed |
| `vendor/cosmic-text` | A number at the start of a right-to-left line was dropped |
| `vendor/docx-rs` | Uses zip 9.0.5 instead of zip 8, which has security advisories, until docx-rs releases it |

## Saving without reformatting

The editor serializes a document into one canonical Markdown form. Writing
that form back would restyle every block of a file. `note_core::preserve`
instead writes each top-level block that did not change byte for byte from
the original file, and the canonical form only for changed blocks. Blocks
are matched with a longest common subsequence.

As a safety net, the merged text must parse to the same document as the
edited text; if it does not, the canonical text is saved. Merging changes
only how unchanged parts are spelled, never what the document says.

## Hot exit

`note_core::session` keeps every open tab and unsaved text in the session
folder (inside the [data folder](user-guide.md#data-folder)):

```text
session.json          open tabs, active tab, interface state
buffers/<id>.md       unsaved text of a tab, present only while unsaved
buffers/<id>.base.md  the file text that unsaved text started from
```

- Every file is written atomically: a temporary file, fsync, rename.
- A buffer file is the source of truth: if it exists, the tab is unsaved.
  A crash between writing a buffer and writing `session.json` loses
  nothing.
- If `session.json` is missing or unreadable, leftover buffers come back as
  recovered tabs instead of being deleted.

Unsaved text is written 300 ms after typing stops, so even `kill -9` loses
at most that much typing.

## Platforms

| Platform | Shell | Notes |
|---|---|---|
| macOS | `crates/app` | Native menus, share menu, system spell checker, print panel |
| Windows | `crates/app` | Windows spell checker; printing opens the PDF in the system viewer |
| Linux | `crates/app` | Wayland or X11; Hunspell spelling; file dialogs through xdg-desktop-portal |
| iPhone, iPad | `crates/mobile` | Files app folder, iCloud Drive, Git sync |
| Android | `crates/mobile` in `crates/android` | Git sync; GameActivity host |

Settings and texts for every interface language are in
`crates/l10n/locales/<lang>.json`; `en.json` is the source.
