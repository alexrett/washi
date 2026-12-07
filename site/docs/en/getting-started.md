---
title: Getting started with Washi: install, open, write, save
description: Install Washi on Mac, Windows or Linux, open a folder of Markdown notes, write your first note, and learn how saving, tabs and Quick Open work.
nav: Getting started
h1: Getting started
lead: Install Washi, open a folder of notes, and write your first one in a few minutes.
---

## Install {#install}

| System | How |
|---|---|
| macOS 13 or later | Download the DMG, or run `brew install --cask alexrett/tap/washi`. See [Washi for Mac](/mac/). |
| Windows 10 or later, 64-bit | Get it from the [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), run the installer, or use the portable `washi.exe`. See [Washi for Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 or later) | Install the `.deb` or `.rpm` package, or unpack the archive. See [Washi for Linux](/linux/). |
| iPhone and iPad, iOS 17 or later | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 or later | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi is free on every platform. It has no account, no ads and no tracking.

## Open your notes {#open-your-notes}

Washi works with files that are already on your disk. There is no library to import into.

- **A folder.** File → Open Folder (<kbd>cmd-shift-o</kbd>) shows the folder in the sidebar. Click a note to open it.
- **A single file.** File → Open (<kbd>cmd-o</kbd>), or drag a file onto the window.
- **A recent file or folder.** File → Open Recent.
- **From a terminal on the Mac.** `open -a Washi notes.md folder/` opens the files as tabs and the folder in the sidebar.

To make Washi open `.md` files on double click, click **Make Default** in the bar that asks “Open Markdown files with Washi by default?”, or use Settings → Files → Markdown files. **Not Now** hides the bar for good; the Settings button stays.

## Write {#write}

Press <kbd>cmd-n</kbd> for a new tab and start typing. Markdown turns into formatting as you type:

```markdown
# Shopping list

- [ ] Bread
- [x] **Fresh** milk
```

Here `# ` becomes a heading, `- [ ] ` a checkbox and `**Fresh**` bold text. The file keeps the Markdown, so any other editor can read it. See [Writing in Markdown](/docs/writing/) for everything you can type.

## Save {#save}

- <kbd>cmd-s</kbd> saves. The first time, Washi asks for a name and a folder.
- <kbd>cmd-shift-s</kbd> saves a copy under another name.
- The status bar says **edited** while a note has unsaved changes and **saved** when it is on disk.

You can't lose unsaved text by quitting. Unsaved tabs are kept and come back on the next launch, even after a crash.

When you save, Washi writes back only the parts you changed. Blocks you didn't edit stay exactly as they were, byte for byte, so a file written in another editor keeps its style.

If a note changes on disk while it has unsaved edits in Washi, a bar asks which version to keep: **Load from Disk** or **Keep My Version**.

## Find a note {#find-a-note}

- **Quick Open** (<kbd>cmd-p</kbd>): type part of a note's name and press <kbd>enter</kbd>.
- **Search in folder** (<kbd>cmd-shift-f</kbd>): finds text in every note of the folder in the sidebar.
- **Find in the note** (<kbd>cmd-f</kbd>): highlights every match as you type.

## Tabs {#tabs}

- Every note opens in its own tab. <kbd>cmd-w</kbd> closes it.
- <kbd>ctrl-tab</kbd> and <kbd>ctrl-shift-tab</kbd>, or <kbd>cmd-shift-]</kbd> and <kbd>cmd-shift-[</kbd>, move between tabs.
- Right-click a tab, or use the Window menu, to close other tabs, tabs to the right or left, or all tabs.

## Next {#next}

- [Keyboard shortcuts](/docs/shortcuts/)
- [Settings](/docs/settings/)
- [Questions and answers](/docs/faq/)
