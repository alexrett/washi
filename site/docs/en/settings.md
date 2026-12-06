---
title: Washi settings: every option explained with examples
description: Every Washi setting, its default and what it changes: theme, fonts, text size, column width, typing help, quotes, slides, the assistant and files.
nav: Settings
h1: Settings
lead: Every option in Washi's Settings, what it is set to at first, and what it changes.
---

Open Settings with <kbd>cmd-,</kbd>, or from the Washi menu on the Mac and the ☰ menu on Windows and Linux. Changes apply at once; there is no Save button. Settings has two pages: **General**, described here, and **Shortcuts**, described in [Keyboard shortcuts](/docs/shortcuts/#change-a-shortcut).

## Appearance {#appearance}

| Setting | Default | What it does |
|---|---|---|
| Theme | System | **System** follows the light or dark mode of your computer. **Light** and **Dark** fix one. Custom themes from the themes folder appear here too. |
| Language | System | The language of menus and messages. Washi speaks 34 languages. |

<kbd>cmd-shift-l</kbd> switches between light and dark at any time. To make your own theme, see [Custom themes](/docs/views/#custom-themes).

## Text {#text}

| Setting | Default | What it does |
|---|---|---|
| Text Font | System | The font of the note's text. Any font installed on the computer. |
| Code Font | System Monospaced | The font of code blocks, inline code and source mode. |
| Text Size | 16 | The text size in points at 100% zoom, from 10 to 32. |
| Column Width | 48 | The width of the text column in em, from 30 to 120. One em holds about two characters, so 48 fits about 96 characters on a line. |

Example: with Text Size 18 and Column Width 40, the text is larger and the lines are shorter, which is easier to read on a big screen. Zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) changes the size of the note for the moment without changing these settings.

## Typing {#typing}

| Setting | Default | What it does | Example |
|---|---|---|---|
| Line numbers in code blocks | Off | Numbers the lines of every code block. | |
| Superscript ^x^ | On | Text between carets is drawn raised. Exports write it as `<sup>`. | `x^2^` → x² |
| Subscript ~x~ | Off | Text between single tildes is drawn lowered. Off at first because GitHub reads a single `~` as strikethrough. | `H~2~O` → H₂O |
| Close brackets and quotes | On | Typing an opening bracket or quote adds the closing one. With text selected, it wraps the text, and `*`, `` ` `` and `~` format it. | `(` → `()` |
| Smart punctuation | On | Turns typewriter marks into typographic ones. Never inside code. | `--` → —, `...` → …, `it's` → it’s |
| Quotes | By language | The quotes smart punctuation types. | see below |
| Emoji shortcodes | On | Turns a code between colons into an emoji, and offers a list as you type. | `:tada:` → 🎉 |
| Check spelling | On | Underlines misspelled words with red dots. Right-click one for suggestions, **Learn Spelling** or **Ignore Spelling**. | |

### Quotes {#quotes}

| Choice | Typing `"quote"` gives |
|---|---|
| By language | the marks of Washi's language, from the list below |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Straight | "quote", unchanged |

**By language** follows the language of Washi's menus (Settings → Language), not the language of the note. Russian, Ukrainian, French, Spanish, Italian, Portuguese, Catalan, Greek, Norwegian, Arabic, Persian and Vietnamese get « ». German, Czech, Slovak, Polish, Romanian, Croatian, Hungarian, Danish, Bulgarian and Lithuanian get „ “. Every other language gets “ ”.

### Spelling dictionaries {#spelling-dictionaries}

- **macOS** uses the Mac's own dictionaries. Words you learn are shared with other Mac apps.
- **Windows** uses Windows' own spell checkers, for the languages added in Windows Settings.
- **Linux** uses Hunspell dictionaries from `/usr/share/hunspell` and similar folders. Install the ones for your languages, for example `sudo apt install hunspell-de-de` or `sudo dnf install hunspell-de`.

Each writing system is checked in its own language, so Russian and English in one note are both checked.

## Slides {#slides}

Defaults for every slideshow. A deck's own settings in its front matter win. See [Slides](/docs/slides/).

| Setting | Default | What it does |
|---|---|---|
| Theme | Classic | **Classic**, **Warm (Gaia)** or **Centered (Uncover)**: Marp's three themes. |
| Dark slides | Off | Light text on dark slides. A slide with the `invert` class is then light. |
| Size | 16:9 | 16:9 or 4:3. |
| Slide font | Same as the text | A font for slides only. |
| Slide numbers | On | Numbers in the corner of each slide. |
| Header | empty | Text at the top of every slide. `{title}` is replaced by the note's name. |
| Footer | empty | Text at the bottom of every slide, with `{title}` as in the header. |

Example: Footer `{title} · ACME` on a note called `Q4 review.md` shows “Q4 review · ACME” on every slide.

## Assistant {#assistant}

| Setting | Default | What it does |
|---|---|---|
| Assistant | Automatic | Which AI tool to use: Claude Code, Codex, Gemini CLI or Ollama. **Automatic** takes the first one found on the computer. |
| Model for … | empty | A model name for that tool. Empty uses the tool's own default. |

Your text goes only to the tool you pick. See [Assistant](/docs/assistant/).

## Files {#files}

| Setting | What it does |
|---|---|
| Markdown files | Shows whether Washi opens `.md` files on double click, with a button to make it the default app. Shown on systems where Washi can check this. |
| Pandoc | Shows whether Pandoc is installed, with a button to download it. Pandoc is needed only to export EPUB, LaTeX, OpenDocument and RTF. |

## Data folder {#data-folder}

Settings, shortcuts, custom themes and unsaved tabs are kept in one folder:

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Inside it:

- `settings.json`: the settings on this page.
- `keymap.json`: your own shortcuts. See [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: custom themes.

To start over with the default settings, quit Washi and delete `settings.json`. If the file can't be read, Washi starts with the defaults and keeps the broken file as `settings.json.bad`.

### settings.json {#settingsjson}

The file can be edited by hand while Washi is closed. Every key is optional:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` or the name of a custom theme.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` or `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` means the system's choice or Automatic.
- `offer_default_app`: `false` hides the bar that offers to open Markdown files with Washi.

### Separate settings for testing {#separate-settings-for-testing}

Set the environment variable `WASHI_SESSION_DIR` to another folder to run Washi with its own settings and unsaved tabs, for example to try a new build without touching your own:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
