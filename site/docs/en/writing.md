---
title: Writing Markdown in Washi: syntax with examples
description: What to type in Washi for headings, lists, tasks, tables, code, math, diagrams, links, wiki links, pictures, footnotes and alerts, with examples.
nav: Writing in Markdown
h1: Writing in Markdown
lead: Type Markdown and Washi formats it as you go. The file keeps the Markdown, so every other app can read it.
---

## How it works {#how-it-works}

Washi has no separate preview. When you type `## ` at the start of a line, the line becomes a heading at once. When you close `**bold**`, the asterisks disappear and the word turns bold. One <kbd>cmd-z</kbd> brings back the literal text if you wanted the asterisks.

You can also format with shortcuts and the Format menu, without typing any Markdown. To see and edit the raw Markdown, press <kbd>cmd-/</kbd> for [source mode](/docs/views/#source-mode).

## Text {#text}

| You type | You get | Or press |
|---|---|---|
| `**bold**` | **bold** | <kbd>cmd-b</kbd> |
| `*italic*` | *italic* | <kbd>cmd-i</kbd> |
| `~~struck~~` | struck through | <kbd>cmd-shift-x</kbd> |
| a backtick on each side | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | highlighted | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (superscript) | |
| `H~2~O` | H₂O (subscript, when turned on in Settings) | |
| `[Washi](https://washi.malikov.tech)` | a link | <kbd>cmd-k</kbd> |

With text selected, typing `*`, `` ` `` or `~` wraps the selection in that mark. Brackets and quotes also wrap a selection.

<kbd>shift-enter</kbd> starts a new line inside the same paragraph.

## Headings {#headings}

Type one to six `#` and a space at the start of a line:

```markdown
# Heading 1
## Heading 2
### Heading 3
```

Or press <kbd>cmd-1</kbd> to <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> turns a heading back into normal text. Headings appear in the sidebar's Outline (<kbd>cmd-shift-2</kbd>); click one to jump there.

## Lists and tasks {#lists-and-tasks}

| You type at the start of a line | You get |
|---|---|
| `- ` or `* ` or `+ ` | a bulleted list |
| `1. ` | a numbered list |
| `[ ] ` or `- [ ] ` | an unchecked task |
| `[x] ` | a checked task |
| `> ` | a quote |
| `---` and <kbd>enter</kbd> | a horizontal line |

- <kbd>tab</kbd> indents a list item, <kbd>shift-tab</kbd> moves it back out.
- <kbd>enter</kbd> on an empty item ends the list.
- Click a checkbox to tick it.
- Format menu shortcuts: bulleted list <kbd>cmd-alt-u</kbd>, numbered list <kbd>cmd-alt-o</kbd>, task list <kbd>cmd-alt-x</kbd>, quote <kbd>cmd-alt-q</kbd>.

## Alerts {#alerts}

GitHub-style alerts are quotes with a label in the first line:

```markdown
> [!TIP]
> Press Esc to leave typewriter mode.
```

The labels are `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` and `[!CAUTION]`. Each is drawn in its own color.

## Tables {#tables}

Type a header row and press <kbd>enter</kbd>:

```markdown
| Name | Price |
```

Washi makes a table with that header and an empty row. Or insert one with <kbd>cmd-alt-t</kbd>. Then:

- <kbd>tab</kbd> and <kbd>shift-tab</kbd> move between cells. <kbd>tab</kbd> in the last cell adds a row.
- <kbd>cmd-alt-up</kbd> and <kbd>cmd-alt-down</kbd> insert a row above or below.
- <kbd>cmd-alt-left</kbd> and <kbd>cmd-alt-right</kbd> insert a column to the left or right.
- <kbd>cmd-alt-backspace</kbd> deletes the row or column.
- The handle beside a row or above a column opens a menu: insert, delete and column alignment.
- <kbd>cmd-enter</kbd> leaves the table for the line after it.

Cells copied from Excel, Numbers or Google Sheets paste as a table.

## Code {#code}

Type three backticks and the language, then <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Or press <kbd>cmd-alt-c</kbd>. The code is colored for its language. With the caret in a code block, a language button appears in its corner. Line numbers can be turned on in [Settings](/docs/settings/#typing).

To leave a code block, press <kbd>enter</kbd> on its empty last line, or the down arrow at the end of a note.

## Math {#math}

Formulas use LaTeX syntax, drawn with KaTeX:

```markdown
Inline: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> inserts a math block. Chemistry works with `\ce{…}`, for example `$\ce{H2O}$`.

## Diagrams {#diagrams}

Mermaid code blocks are drawn as diagrams:

````markdown
```mermaid
graph LR
  Idea --> Draft --> Done
```
````

Flowcharts, sequence diagrams, Gantt charts, pie charts and the other Mermaid types work.

## Links {#links}

- Select text and press <kbd>cmd-k</kbd> to add a link. With the caret in a link, a small panel shows its address; <kbd>cmd-k</kbd> opens it for editing.
- <kbd>cmd|ctrl</kbd>-click a link, or put the caret in it and press <kbd>cmd-enter</kbd>, to follow it.
- Links to other notes are relative to the note: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` opens the note at that heading. `[Ideas](ideas)` finds `ideas.md`.
- `[Up](#top)` jumps to a heading in the same note.
- Links to other files open them in their own apps.

### Wiki links {#wiki-links}

Write a note's name in double brackets to link to it anywhere in the folder:

```markdown
See [[Plan]], [[Plan#Step 2]] or [[Plan|the plan]].
```

Typing `[[` lists the notes in the folder. If no note has that name, following the link creates it. Exports turn wiki links into ordinary links.

## Pictures {#pictures}

```markdown
![A cat on the keyboard](assets/cat.jpg)
```

- Drop a picture onto a note: it is copied into an `assets` folder next to the note and linked.
- Or choose Format → Picture… to pick one: it goes in at the caret, copied into `assets` the same way.
- Click a picture to set its size (Original, or 25 to 100% of the column) and its description.
- A picture from the web can be saved into `assets` with **Save to assets**, so the note works offline.

## Footnotes and contents {#footnotes-and-contents}

```markdown
Washi saves plain files.[^1]

[^1]: Markdown, to be exact.
```

A line with `[TOC]` shows a table of contents built from the headings.

## HTML {#html}

The HTML that README files use is drawn as on GitHub: `<p align="center">`, `<img width="200">`, `<details>` and `<summary>`, `<kbd>`, `<b>`, `<br>`, links and tables. `<video>`, `<audio>` and `<iframe>` show as cards that open on click. Click an HTML block to edit its source.

## Typing help {#typing-help}

Each of these can be turned off in [Settings](/docs/settings/#typing).

| Feature | Example |
|---|---|
| Close brackets and quotes | `(` adds `)`; `"` adds the closing quote |
| Smart punctuation | `--` becomes —, `...` becomes …, `"text"` becomes “text” |
| Emoji shortcodes | `:smile:` becomes 😄; typing `:sm` offers a list |
| Spelling | misspelled words get red dots; right-click for suggestions |

Smart punctuation never changes text inside code.

## Right-click menu {#right-click-menu}

Right-click anywhere in the page for the commands you need while writing:

- on a misspelled word, spelling suggestions first, then **Learn Spelling** and **Ignore Spelling**;
- Cut, Copy, Paste and Paste as Plain Text;
- **Format**: bold, italic, strikethrough, highlight, inline code and link;
- **Paragraph Style**: normal text, headings 1 to 6, quote and lists;
- **Insert**: table, picture, code block, math block and horizontal rule;
- **Table**, inside a table: add rows and columns, or delete the one at the caret.

A right click doesn't move the caret: the command works on the selection, or inserts at the caret.

## Pasting {#pasting}

- Text copied from Word, Google Docs, Pages or a web page pastes as clean Markdown.
- <kbd>cmd-shift-v</kbd> pastes as plain text, without formatting.
- Copying from Washi gives other apps formatted text.
