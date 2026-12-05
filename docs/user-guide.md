# User guide

This guide covers the desktop app (macOS, Windows and Linux). Shortcuts are
given for the Mac; on Windows and Linux use Ctrl where the Mac uses ⌘.

## Writing

Washi edits Markdown in place: `# Title` becomes a heading as you type, and
the Markdown stays in the file. Supported:

- headings, paragraphs, bold, italic, strikethrough, inline code, links;
- bulleted, numbered and task lists, nested;
- quotes and GitHub alerts (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`,
  `[!WARNING]`, `[!CAUTION]`);
- tables, edited cell by cell;
- code blocks with syntax highlighting;
- math in KaTeX syntax (`$…$`, `$$…$$`), chemistry with `\ce{…}`;
- Mermaid diagrams;
- pictures, footnotes (`[^1]`), a table of contents (`[TOC]`);
- superscript (`x^2^`) and, when turned on in Settings, subscript
  (`H~2~O`);
- the HTML that READMEs use: `<p align="center">`, `<img width>`,
  `<details>`, `<kbd>`, `<b>`, links and tables;
- `<video>`, `<audio>` and `<iframe>`, shown as cards that open on click.

When you save, blocks you did not edit are written back byte for byte, so
a file keeps its own style.

### Typing help

- Brackets and quotes close themselves, and wrap a selection. `*`, `` ` ``
  and `~` format a selection.
- Smart punctuation turns `--` into —, `...` into … and straight quotes into
  the language's quotes. It never acts inside code.
- `:smile:` becomes 😄; typing `:sm` offers a list.
- Misspelled words are underlined. Right-click one for suggestions, Learn
  or Ignore. Washi uses the system's spell checker on macOS and Windows,
  and Hunspell dictionaries on Linux.

### Links, pictures and HTML

- With the caret in a link, or after clicking a picture or an HTML block, a
  small panel shows its address, description or source. ⌘K opens it or
  makes a new link.
- Click a picture to set its size (Original, or 25–100% of the column) and
  description. A picture from the web can be saved to `assets/` next to the
  note.
- ⌘-click a link, or press ⌘↩ with the caret on it, to follow it:
  `[Plan](notes/plan.md#step-2)` opens a note at a heading, `[Ideas](ideas)`
  finds `ideas.md`, `#Heading` jumps within the note, and other files open
  in their apps.
- Wiki links: `[[Plan]]`, `[[Plan#Step 2]]` and `[[Plan|the plan]]` open the
  note of that name anywhere in the folder, or create it. Typing `[[` lists
  the notes. Exports turn them into ordinary links.

### Tables

Tab and Shift-Tab move between cells; Tab in the last cell adds a row.
Cells copied from Excel, Numbers or Google Sheets paste as a table.

### Code blocks

With the caret in a code block, a language button appears in its corner.
Line numbers can be turned on in Settings.

## Files and folders

- Notes open in tabs. The sidebar shows a folder and the note's outline;
  drag its edge to resize it.
- **Quick Open** (⌘P) finds a note by name. File → Open Recent lists recent
  files and folders.
- **Find and replace** (⌘F, ⌥⌘F) highlights every match as you type.
  Replace All is one undo step and keeps formatting.
- **Search in folder** (⇧⌘F) searches every note in the sidebar's folder,
  including unsaved edits.
- **Drag and drop.** Pictures dropped on a note are copied to `assets/`
  next to it; other files become links. Dropping notes or a folder opens
  them.
- Other text files (HTML, JSON, source code) open in the source view and
  are never rewritten as Markdown.
- **Hot exit.** Unsaved tabs survive quitting and crashes, and are restored
  on the next launch.

From a terminal on the Mac, `open -a Washi notes.md folder/` opens files as
tabs and a folder as the sidebar's root.

## Views

- **Source mode** shows the raw Markdown.
- **Focus mode** (F8) dims everything but the current paragraph.
- **Typewriter mode** keeps the current line in the middle of the window.
- Zoom with ⌘+, ⌘− and ⌘0.
- Light and dark themes follow the system, or pick one in Settings. Custom
  themes are JSON files in the `themes` folder of the data folder (see
  [Data folder](#data-folder)); `assets/themes/washi.json` is an example.
- The status bar counts words, characters, sentences and reading time.

## Export, print and share

- File → Export: HTML, Word (`.docx`), PDF and slides as PDF. Pictures,
  math, diagrams, footnotes and `[TOC]` are included.
- EPUB, LaTeX, OpenDocument and RTF go through Pandoc. Washi downloads
  Pandoc the first time it is needed, or from Settings → Files.
- File → Print typesets the note like the PDF export. On Windows and Linux
  the PDF opens in the system's viewer for printing.
- File → Share uses the system share menu (macOS only).
- Copying gives other apps formatted text. Pasting from Word, Google Docs,
  Pages or a web page gives clean Markdown.

## Assistant

⌘⇧A opens the assistant. Chat about the note, or apply one action to the
selection or the whole note: improve, fix grammar, simplify, shorten,
change the tone, tidy up, summarize, continue, translate, or turn it into
slides. Replace applies the answer as one undoable step.

Washi has no AI service of its own. It runs a command-line tool that is
already installed and signed in: Claude Code, Codex, Gemini CLI or Ollama.

## Git

When the sidebar's folder is a Git repository, the sidebar shows file
states, and the Git panel commits, pulls, pushes and syncs in one step. A
stopped rebase offers Continue and Abort. Washi runs the `git` command, so
your own configuration, keys and credential helpers apply.

## Slides

Any note can be played as slides: View → Play Slideshow (⌥⌘P). The syntax
is [Marp](https://marp.app)'s.

- File → New Presentation opens a deck that shows every layout.
- Format → Slide inserts a layout: title, bullets, two columns, picture left
  or right, section break, speaker note.
- The assistant's **To Slides** turns a note or a selection into a deck.
- `---` starts a new slide. A note without `---` gets a slide per `#` and
  `##` heading.

Directives go in the front matter or in HTML comments:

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

<!-- Any other comment is a speaker note. -->
```

- Classes: `lead` (centered), `invert` (dark), `columns` (one column per
  subheading or block). `<!-- class: … -->` applies to this and later
  slides, `<!-- _class: … -->` to this slide only.
- Also supported: `size: 4:3`, `headingDivider`, `header`,
  `backgroundColor`, `color`, `![bg](…)` with `contain`, `cover`, a
  percentage or `vertical`, and `![w:300](…)`.
- Text that does not fit is scaled down.
- Settings → Slides sets defaults for every deck: theme, dark slides, size,
  font, slide numbers, header and footer (`{title}` is the note's name). A
  deck's own directives take precedence.

During the show: → or Space for the next slide, ← for the previous one, N
for speaker notes, Esc to end.

## Settings and shortcuts

Every shortcut can be changed in Settings. Changes are stored in
`keymap.json` in the data folder:

```json
{
  "washi::ToggleSidebar": "cmd-shift-l",
  "washi::ToggleTheme": null,
  "washi::Save": ["cmd-s", "f2"]
}
```

A string or a list replaces the action's default shortcuts; `null` removes
them.

### Data folder

Settings, shortcuts, themes and unsaved tabs are kept in:

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Set `WASHI_SESSION_DIR` to another folder to run Washi with separate
settings and session, for example while testing a build.

## Mobile apps

Washi for iPhone, iPad and Android uses the same editor. Notes are kept on
the device (visible in the Files app on iOS), in iCloud Drive (iOS), or in a
Git repository synced over HTTPS or SSH, with Sign in with GitHub. On
tablets the note list stays beside the note, and keyboard shortcuts work
with a hardware keyboard.
