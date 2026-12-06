---
title: About Washi — a free Markdown editor for every device
description: Why Washi exists, what it promises, how it is built in Rust on GPUI, and what comes next. Free on five platforms, open source, no tracking.
nav: About
h1: About Washi
lead: A Markdown editor I wanted for myself, on every device I own, free and with nothing to sign up for.
---

## Why I made it {#why}

I used Typora for years and was mostly happy with it. Then I asked myself whether it gave me everything I needed, and the answer was no, twice.

- I wanted the same editor on my phone, and Typora has no mobile app.
- A license works on three devices. Adding a new one means giving one of them up. And why should a text editor cost money at all?

There are other editors, of course. Obsidian is a good one, but sync and publishing are [paid services](/obsidian-alternative/). Everyone seems to have written their own editor by now, but the ones I tried were either paid or missing something I use every day.

So I wrote Washi. It is the editor I write in every day now.

## What Washi promises {#promises}

- **Free, on every platform.** Mac, Windows, Linux, iPhone and iPad, and Android. No trial, no paid tier, no license keys. This is not going to become a commercial product.
- **Your notes are plain files.** Every note is a `.md` file in a folder you choose. Any other editor opens them, today and in twenty years.
- **No account, no tracking.** No telemetry, no analytics, no ads. The app talks to the network only when you ask it to: to sync with Git, show a picture from the web that a note links to, or download Pandoc.
- **No automatic updates.** New versions come from the store, Homebrew or GitHub when you choose to install them.
- **Open source.** The code is on [GitHub](https://github.com/alexrett/washi). If you don't trust a build, build it yourself.

## What it can do {#features}

- Markdown that looks like the finished text while you type: tables, task lists, code with highlighting, footnotes, links between notes. One key switches to the source.
- Formulas in LaTeX, and Mermaid diagrams drawn right in the note.
- Export to PDF, Word, HTML, EPUB and LaTeX.
- The spelling checker of your own system, in your own languages.
- Simple slides written in Markdown, in the [Marp](https://marp.app/) style.
- An assistant that uses the AI tool you already have, such as Claude Code, Codex, Gemini CLI or Ollama, right inside the desktop app. Washi has no AI service of its own.
- Little to distract you: almost everything has a keyboard shortcut, there is a focus mode and a typewriter mode, and the text size changes with a keystroke.
- Light and dark color schemes, and themes of your own.
- Nothing to save by hand. Start typing and the note is already kept in the app until you give it a place on disk, the way Sublime Text does it.
- Three ways to have your notes on several devices:
  - send a note through any app on your device;
  - keep the folder in iCloud Drive, Dropbox, OneDrive or any other folder sync;
  - sync with Git. Git is built into the phone and tablet apps. On a computer Washi uses the Git you have, with a helper in the app.
- Work in progress: a layout for the foldable iPhone Duo.

Everything is described step by step in the [user guide](/docs/).

## How it is built {#how}

Washi is written in Rust and draws its own interface with [GPUI](https://www.gpui.rs/), the framework behind the [Zed](https://zed.dev/) editor. There is no web page inside: it starts fast and stays light.

One codebase serves all five platforms. GPUI runs on Mac, Windows and Linux; for iPhone, iPad and Android, Washi carries its own ports of it. The interface is translated into 34 languages, and so is this site.

The first line was written on November 29, 2026, and version 1.0 came out the same day. In its first week Washi had 14 releases. Most of the code was written together with an AI coding assistant: every self-respecting developer has to write a text editor at some point, and this is mine.

Every release is built for all five platforms on GitHub's free build machines. That takes time, so releases will come every two to four weeks.

## What comes next {#next}

- Smaller apps: the builds still carry a lot of debugging information.
- Faster opening of large files.
- Polish on every platform. Most of my testing is on the Mac and iPhone; Windows, Linux and Android work, but they need more attention.
- A better feel overall, in small details.
- More automated tests on every platform.

## Thanks {#thanks}

Washi would not exist without the Zed team and community and their GPUI. It also stands on [Typst](https://typst.app/) for PDF and slides, RaTeX for formulas, merman for Mermaid, cosmic-text for text, syntect and tree-sitter for code highlighting, libgit2 for Git on phones, [Pandoc](https://pandoc.org/) for EPUB and LaTeX, and many other open-source projects.

## Join in {#join}

If this way of doing things is close to you, welcome. Use Washi, [report problems and ideas](https://github.com/alexrett/washi/issues), and send changes on [GitHub](https://github.com/alexrett/washi). Writing text should be comfortable, on any device, and free.
