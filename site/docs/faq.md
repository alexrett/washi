---
title: Washi questions and answers: quick fixes and how-tos
description: Quick answers for Washi: leave typewriter or focus mode, get the sidebar back, see raw Markdown, undo formatting, find files, sync, export and more.
nav: Questions and answers
h1: Questions and answers
lead: Short answers to what people ask most. Shortcuts are shown for your system.
faq: true
---

## Something disappeared

### The tabs, sidebar and status bar are gone. How do I get them back?

You are in typewriter mode. Press <kbd>f9</kbd> to leave it. On the Mac, View → Typewriter Mode in the menu bar works too. See [Typewriter mode](/docs/views/#typewriter-mode).

### Everything except one paragraph is faded. How do I undo that?

That is focus mode. Press <kbd>f8</kbd>, or choose View → Focus Mode.

### The sidebar is gone. How do I show it again?

Press <kbd>cmd-\</kbd>, or choose View → Show or Hide Sidebar. If the tabs are gone too, press <kbd>f9</kbd> first.

### I see `#`, `**` and `|` instead of formatting. How do I go back?

The note is in source mode. Press <kbd>cmd-/</kbd> to see it formatted again. Files that aren't Markdown, such as `.txt`, `.json` or `.html`, always open as source.

### The text suddenly got very big or very small.

Press <kbd>cmd-0</kbd> to go back to the actual size. To change the size for good, use Settings → Text Size.

### The assistant panel is in the way.

Press <kbd>cmd-shift-a</kbd> to hide it.

## Writing

### I typed `**` or `#` and want to keep it as text, not formatting.

Press <kbd>cmd-z</kbd> right after it turns into formatting: one undo brings back exactly what you typed.

### How do I get out of a code block?

Press <kbd>enter</kbd> on the empty last line of the block, or the down arrow at the end of the note.

### How do I get out of a table?

Press <kbd>cmd-enter</kbd>. The caret moves to the line after the table.

### How do I end a list?

Press <kbd>enter</kbd> on an empty item.

### How do I make a line break without a new paragraph?

Press <kbd>shift-enter</kbd>.

### How do I turn a heading back into normal text?

Press <kbd>cmd-alt-0</kbd>, or choose Format → Paragraph.

### Dashes and quotes change as I type. How do I stop it?

Turn off Settings → **Smart punctuation**. To keep it but change the quote marks, use Settings → **Quotes**. Right after a change, <kbd>cmd-z</kbd> undoes it for that one place.

### A bracket I type adds a second one. How do I stop it?

Turn off Settings → **Close brackets and quotes**.

### `H~2~O` shows as strikethrough or as plain text. How do I get subscript?

Turn on Settings → **Subscript ~x~**. It is off at first because GitHub reads a single `~` as strikethrough.

### How do I paste without formatting?

Press <kbd>cmd-shift-v</kbd>.

### Words are underlined in red. How do I turn off spell checking?

Turn off Settings → **Check spelling**. To accept one word, right-click it and choose **Learn Spelling**.

### Spell checking doesn't work on Linux.

Washi uses the Hunspell dictionaries of the system. Install the ones for your languages, for example `sudo apt install hunspell-en-us hunspell-ru`, and restart Washi.

## Files

### Where are my notes saved?

Where you save them: Washi works with ordinary `.md` files in your own folders. A new note asks for a place the first time you press <kbd>cmd-s</kbd>. Notes are never kept in a hidden database.

### I quit without saving. Is my text lost?

No. Unsaved tabs are kept and come back the next time Washi starts, even after a crash.

### A note changed on disk while I had it open. What now?

If you have no unsaved edits, Washi loads the new version by itself. If you do, a bar asks you to choose: **Load from Disk** takes the file on disk, **Keep My Version** keeps your edits.

### How do I make Washi open Markdown files on double click?

Click **Make Default** in the bar that offers it, or go to Settings → Files → Markdown files.

### Where do pictures go when I drop them into a note?

Into an `assets` folder next to the note, with a link in the note. Your note and its pictures stay together.

### How do I find a note when I don't remember where it is?

Open its folder in the sidebar, then press <kbd>cmd-p</kbd> to find it by name, or <kbd>cmd-shift-f</kbd> to search the text of every note.

### Where are the settings and shortcuts stored?

In the data folder: `~/Library/Application Support/dev.malikov.washi` on the Mac, `%APPDATA%\dev.malikov.washi` on Windows and `~/.local/share/dev.malikov.washi` on Linux. See [Data folder](/docs/settings/#data-folder).

### How do I reset all settings?

Quit Washi, delete `settings.json` from the data folder, and start Washi again. To reset only shortcuts, use **Reset All** on the Shortcuts page of Settings.

## Shortcuts

### How do I change a shortcut?

Settings → Shortcuts, find the command, click **Change** and press the new keys. See [Change a shortcut](/docs/shortcuts/#change-a-shortcut).

### A shortcut doesn't work.

Another app may take it first, or a command of Washi may use the same keys: Settings → Shortcuts shows “Also used by” for such keys. Formatting shortcuts don't work in source mode; press <kbd>cmd-/</kbd> to leave it.

### F8 and F9 don't work on my keyboard.

On many laptops the F keys control brightness and volume. Hold Fn while pressing them, or give the commands other keys in Settings → Shortcuts: Typewriter Mode and Focus Mode.

## Sync and Git

### How do I use the same notes on my computer and my phone?

Keep them in a Git repository and use [Git sync](/docs/git/), or, between Apple devices, in iCloud Drive.

### “Git isn't installed”. What do I do?

Install Git: on the Mac run `xcode-select --install` in Terminal, on Windows install Git for Windows, on Linux install the `git` package.

### “Git couldn't sign in to the remote”. What do I do?

Git on this computer has no access to the repository yet. Sign in once in a terminal, for example with `gh auth login` and `gh auth setup-git`, or set up an SSH key. See [Signing in](/docs/git/#signing-in).

### Pull stopped with conflicts.

Open the notes marked `!`, keep the text you want between the `<<<<<<<` and `>>>>>>>` lines, delete the marker lines, save, and press **Continue**. **Abort** cancels the pull.

### My phone made a file called “(conflict …)”.

The note changed on two devices before they synced. Your version stayed in place and the other one was saved beside it. Compare them, keep what you want, and delete the copy.

## Export and slides

### Export to EPUB asks to download something.

EPUB, LaTeX, OpenDocument and RTF need Pandoc, a free converter of about 40 MB. Washi downloads it once and keeps it. PDF, Word and HTML don't need it.

### How do I print?

File → Print. On Windows and Linux the note opens as a PDF in the system's viewer, and you print from there.

### How do I turn a note into slides?

View → Play Slideshow (<kbd>cmd-alt-p</kbd>). Lines with `---` split the slides; without them, every `#` and `##` heading starts one. See [Slides](/docs/slides/).

### How do I see my speaker notes during a slideshow?

Press <kbd>n</kbd>. Speaker notes are HTML comments on a slide: `<!-- like this -->`.

## Assistant

### The assistant says no assistant was found.

Install and sign in to one of Claude Code, Codex, Gemini CLI or Ollama, then reopen Washi. See [Assistant](/docs/assistant/).

### Does Washi send my notes anywhere?

Only if you use the assistant, and then only to the AI tool you picked, under your own account. With Ollama, nothing leaves the computer. Washi itself has no servers, accounts or tracking.

### The assistant's Replace button doesn't work.

The text changed while the assistant was working, or the note is in source mode. Press <kbd>cmd-/</kbd> to leave source mode, or copy the answer and paste it yourself.
