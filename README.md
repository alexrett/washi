# Washi

A native WYSIWYG Markdown editor for macOS, written in Rust on
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui). No web
view, no updater, and no lost text: unsaved edits survive even `kill -9`.

![Washi](assets/icon.png)

- **What you see is Markdown.** Headings, lists, task lists, quotes, tables
  you edit in place, code blocks with highlighting, math (KaTeX syntax) and
  Mermaid diagrams rendered natively, images. Saving keeps your file as you
  wrote it: blocks you didn't touch are written back byte for byte.
- **Source, typewriter and focus modes** (focus mode, F8, fades everything
  but the paragraph you are in), light and dark themes (or your own JSON
  themes), any font, document zoom with ⌘+ / ⌘− / ⌘0.
- **Typing help.** Brackets and quotes close themselves (and wrap a
  selection; `*`, `` ` ``, `~` format it). Smart punctuation turns `--` into
  —, `...` into … and straight quotes into the language's: « » in Cyrillic
  text, “ ” in Latin, or what you pick in Settings. Never inside code.
- **Print** (File → Print…): typeset as the PDF export, through the system
  print panel.
- **GitHub Markdown.** Alerts (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`,
  `[!WARNING]`, `[!CAUTION]`) in their colors, and the HTML READMEs use:
  `<p align="center">`, `<img width>`, tables, `<details>`, `<kbd>`, `<b>`,
  links. Exports carry all of it.
- **Footnotes and contents.** `[^1]` marks are raised and show their note
  when you hover (a click selects the note); the notes are drawn small, with
  their formatting, where they are written. A `[TOC]` line becomes a table of
  contents that follows your headings; click an entry to go there.
- **Superscript and subscript.** `x^2^` is drawn x²; `H~2~O` as H₂O when
  you turn it on in Settings (GitHub reads a single `~` as strikethrough).
- **Code blocks** get a language button in their corner while the caret is
  in them (pick or type a language), and line numbers if you want them.
- **Pictures**: click one for its panel — size (Original, 25–100% of the
  column), description, and, for a picture from the web, Save to assets to
  keep a copy next to the note.
- **Tables**: Tab and Shift-Tab go from cell to cell (Tab in the last cell adds
  a row); cells copied from Excel, Numbers or Google Sheets paste as a table.
- **Video, audio and embeds.** `<video>`, `<audio>` and `<iframe>` show as
  cards (a YouTube embed with its picture); a click opens them. In PDF and
  Word they become links.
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
- **Find and replace** (⌘F, ⌥⌘F): every match highlighted as you type,
  ↩ / ⌘G for the next one, Replace and Replace All (one undo step). It
  finds what you read on the page — or the Markdown in source mode — and
  keeps bold and links when it replaces.
- **Search in the folder** (⇧⌘F): every note in the sidebar's folder (open
  notes as they are, unsaved edits too), results by file with the line around
  each match; click one to open the note there.
- **Quick Open** (⌘P): type a few letters of a note's name. File → Open
  Recent lists the recent files and folders.
- **Drag and drop.** Drop pictures on the page and they are shown, copied into
  `assets/` next to the note; other files become links. Drop notes or a folder
  to open them.
- **Wiki links.** `[[Plan]]`, `[[Plan#Step 2]]` and `[[Plan|the plan]]` look
  like links and open the note of that name anywhere in the folder (or make
  it, next to the current note, when there is none); typing `[[` lists the
  notes. Exports turn them into ordinary links.
- **Emoji.** `:smile:` becomes 😄 as you type; `:sm` offers a list.
- **Spelling.** Misspelled words get red dots, checked with the Mac's own
  dictionaries (Russian and English mixed in one note too); right-click one
  for suggestions, Learn or Ignore.
- **Chemistry** in math: `$\ce{2H2 + O2 -> 2H2O}$`.
- **More exports through [Pandoc](https://pandoc.org):** EPUB, LaTeX,
  OpenDocument and RTF. Washi downloads Pandoc for you the first time (or
  from Settings → Files) — no Homebrew needed.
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
