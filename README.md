# Washi

A native WYSIWYG Markdown editor for macOS, written in Rust on
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui). No web
view, no updater, and no lost text: unsaved edits survive even `kill -9`.

![Washi](assets/icon.png)

- **What you see is Markdown.** Headings, lists, task lists, quotes, tables
  you edit in place, code blocks with highlighting, math (KaTeX syntax) and
  Mermaid diagrams rendered natively, images. Saving keeps your file as you
  wrote it: blocks you didn't touch are written back byte for byte.
- **Source and typewriter modes**, light and dark themes (or your own JSON
  themes), any font, document zoom with ⌘+ / ⌘− / ⌘0.
- **GitHub Markdown.** Alerts (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`,
  `[!WARNING]`, `[!CAUTION]`) in their colors, and the HTML READMEs use:
  `<p align="center">`, `<img width>`, tables, `<details>`, `<kbd>`, `<b>`,
  links. Exports carry all of it.
- **Links, pictures and HTML edited in place.** With the caret in a link,
  or a picture or HTML block clicked, a small panel shows its address,
  description or source; ↩ applies. ⌘K opens it, or makes a new link.
- **Rich clipboard.** Paste from Word, Google Docs, Pages or the web and get
  clean Markdown; copy and get formatted text in other apps.
- **Export** to HTML, Word (.docx) and PDF, with images, math, diagrams,
  footnotes and `[TOC]`.
- **Assistant** (⌘⇧A). Chat about the document, or one click to improve,
  fix grammar, simplify, shorten, change the tone, tidy up, summarize,
  continue or translate the selection or the whole document. Washi uses
  the AI tool you already have — Claude Code, Codex, Gemini CLI or Ollama —
  so there are no keys or accounts of its own. Answers appear first; Replace
  applies them as one undoable step.
- **Git.** Keep notes in a repository: file states in the sidebar, commit,
  pull, push and one-button Sync; a stopped rebase offers Continue and Abort.
- **Slides.** Write a deck in [Marp](https://marp.app)'s Markdown, or let the
  assistant make one from your text; play it full screen (⌥⌘P) or export it
  to PDF. See [Slides](#slides).
- **Share** through AirDrop, Messages, Mail and the rest of the system menu.
- **Tabs, a folder sidebar and an outline.** Drag the sidebar's edge to
  resize it. Right-click a tab to close the others, the ones to its right or
  left, or all. Every shortcut can be changed.
- **Links between notes.** ⌘-click a link (or ⌘↩ with the caret on it):
  `[Plan](notes/plan.md#Step-2)` opens that note at its heading, `[Ideas](ideas)`
  finds `ideas.md`, `#Heading` jumps within the document, pictures and PDFs
  open in their apps, web links in the browser.
- **Word count** in the status bar: words, characters, sentences and
  reading time.
- **Other text files** (HTML, JSON, code) open in the source view, never
  rewritten as Markdown. Binary files aren't opened.
- **Hot exit.** Quit or crash with unsaved tabs; they are all back next time.
- **34 languages** — every language macOS offers.

## Install

```sh
brew install --cask alexrett/tap/washi
```

Or download `Washi.dmg` from [Releases](https://github.com/alexrett/washi/releases).
Apple silicon, macOS 13 or later.

To open `.md` files with Washi on double click, press Make Default in the
banner Washi shows on first launch, or in Settings → Files.

From the terminal: `open -a Washi notes.md folder/`. If Washi is already
running, files open as tabs and a folder becomes the sidebar's root.

## Slides

Any document can be played as slides: View → Play Slideshow (⌥⌘P) or the ▶
button. To start one, File → New Presentation opens a deck showing every
layout; Format → Slide inserts a layout (title, bullets, two columns, picture
left or right, section break, speaker note) after the current paragraph. The
assistant's **To Slides** turns the document (or the selection) into a deck in
a new tab: one idea per slide, the rest as speaker notes.

Settings → Slides sets the theme, dark slides, the size, the font, slide
numbers, and a header and footer for every deck (`{title}` is the document's
name). A deck's own directives win. `---` starts a new slide; a document without one gets a slide per `#`
and `##` heading. Directives go in the front matter or in comments, as in
Marp:

```markdown
---
theme: gaia          # default, gaia or uncover
paginate: true
footer: Q4 review
---

<!-- _class: lead -->
# Title slide

---

![bg left:40%](photo.jpg)

## Picture on the left, text on the right

<!-- Any other comment is a speaker note (N during the show). -->
```

Classes: `lead` (centered), `invert` (dark; light when slides are dark), `columns` (a column per
subheading, or per block). `<!-- class: … -->` applies to this slide and the
next ones, `<!-- _class: … -->` to this one only. Also `size: 4:3`,
`headingDivider`, `header`, `backgroundColor`, `color`, `![bg](…)` with
`contain`, `cover`, a percentage or `vertical`, and `![w:300](…)`. Too much
text on a slide is scaled down to fit. File → Export → Slides (PDF) saves the
same pages.

During the show: → / Space / click for the next slide, ← for the previous,
N for notes, Esc to end.

## Build

```sh
scripts/bundle.sh          # dist/app.noindex/Washi.app and dist/Washi.dmg
scripts/dev-bundle.sh [file.md]   # debug build as an .app (bundle id dev.malikov.washi.dev)
cargo test --workspace
cargo run -p note-export --example slides -- deck.md out/   # slides as PNGs
cargo run -p xtask -- icon        # assets/icon.svg → assets/AppIcon.icns
```

`bundle.sh` signs with your Developer ID certificate when there is one and
notarizes when told how (see the script's header); otherwise it signs ad hoc.

`WASHI_SESSION_DIR=<dir>` runs with a separate session (and settings next to
it), leaving your real one alone.

## Inside

| Crate | |
|---|---|
| `crates/app` | window, tabs, sidebar, menus, settings, shortcuts, clipboard |
| `crates/editor` | fork of `gpui-kit-markdown-editor`: blocks, math, diagram previews |
| `crates/core` | session (hot exit), source-preserving saves, settings, keymap, HTML → Markdown |
| `crates/render` | Mermaid (merman) and math (RaTeX) to SVG |
| `crates/export` | HTML, DOCX, PDF (Typst) |
| `crates/l10n` | UI texts: one JSON per language |
| `crates/ai` | runs installed AI command-line tools |
| `crates/git` | git through the `git` command |
| `crates/xtask` | icon and language folders for the bundle |

Translations live in `crates/l10n/locales/<lang>.json`; `en.json` is the
source. Fixes are welcome.

## License

Apache-2.0. `crates/editor` is a fork of
[gpui-kit-markdown-editor](https://github.com/wabzqem/gpui-kit-markdown-editor);
see its `NOTICE`.
