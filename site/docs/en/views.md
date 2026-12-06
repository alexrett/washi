---
title: Washi views: source, focus and typewriter modes, themes
description: How source mode, focus mode, typewriter mode, the sidebar, zoom and the status bar work in Washi, and how to make a custom color theme.
nav: Views and themes
h1: Views and themes
lead: Ways to look at a note: formatted or raw, with everything around it or nothing at all, light or dark.
---

## The window {#the-window}

- **Tabs** along the top: one per open note.
- **The sidebar** on the left, with three tabs: **Files** (<kbd>cmd-shift-1</kbd>), **Outline** (<kbd>cmd-shift-2</kbd>) and **Search** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> shows or hides it. Drag its edge to change its width.
- **The note** in the middle, in a column as wide as the [Column Width](/docs/settings/#text) setting.
- **The status bar** at the bottom: whether the note is saved, its words, characters, sentences and reading time, and buttons for source mode, typewriter mode, the theme and the assistant.
- **The assistant** on the right, when it is open (<kbd>cmd-shift-a</kbd>).

## Source mode {#source-mode}

<kbd>cmd-/</kbd> shows the note as raw Markdown, with every `#`, `*` and `|` visible. Press it again to return to the formatted view. The status bar says **source** while it is on.

Source mode is per tab: other notes stay formatted. Formatting shortcuts and the Format menu work only in the formatted view.

Files that aren't Markdown, such as HTML, JSON or source code, always open in source mode. Washi never rewrites them as Markdown.

## Typewriter mode {#typewriter-mode}

<kbd>f9</kbd> turns typewriter mode on and off. It is also in View → Typewriter Mode, and on a button in the status bar.

In typewriter mode:

- the line you type on stays in the middle of the window, as on a typewriter;
- the tabs, the sidebar, the status bar and the assistant are hidden, so only the text is left.

> **To get everything back, press F9 again.** On the Mac, View → Typewriter Mode in the menu bar also works. On Windows and Linux the menu is hidden with the tabs, so F9 is the way out.

## Focus mode {#focus-mode}

<kbd>f8</kbd> dims every paragraph but the one you are writing. Press it again to bring the rest back. It is also in View → Focus Mode.

Focus mode and typewriter mode work together: turn on both for a page with one bright paragraph in the middle and nothing else.

## Zoom {#zoom}

| Action | Shortcut |
|---|---|
| Zoom in | <kbd>cmd-=</kbd> |
| Zoom out | <kbd>cmd--</kbd> |
| Actual size | <kbd>cmd-0</kbd> |

Zoom changes the note only: the tabs and sidebar keep their size. For a lasting change, set the [Text Size](/docs/settings/#text).

## Light and dark {#light-and-dark}

<kbd>cmd-shift-l</kbd>, or the sun and moon button in the status bar, switches between the light and dark theme. To follow the system, or to always use one, choose in Settings → Theme.

## Custom themes {#custom-themes}

A theme is a JSON file in the `themes` folder of the [data folder](/docs/settings/#data-folder). Washi reads the folder while it runs: save a file there and its themes appear in Settings → Theme.

Start from the example in the source code, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). A file holds a set of themes:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` is `light` or `dark`.
- `colors` takes hex colors; an eight-digit color like `#C2410C33` is partly transparent.
- Colors you leave out get the default ones for the mode.
- The example file lists every color name, from `title_bar.background` to `primary.background`.

## Spelling {#spelling}

Misspelled words get red dots. Right-click one for suggestions, **Learn Spelling** or **Ignore Spelling**. To turn it off, use Settings → [Check spelling](/docs/settings/#typing).
