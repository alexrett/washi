---
title: The Washi assistant: edit notes with your own AI tool
description: Use Claude Code, Codex, Gemini CLI or Ollama in Washi to improve, shorten, translate or summarize a note, or turn it into slides. No AI service of its own.
nav: Assistant
h1: Assistant
lead: Ask about a note, or let an AI tool improve, shorten or translate it. Washi uses a tool you already have; it has no AI service of its own.
---

The assistant is in the desktop app on the Mac, Windows and Linux.

## What you need {#what-you-need}

One of these command-line tools, installed and signed in on the computer:

| Tool | Where to get it |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), which runs models on your own computer, offline |

Washi finds the tool by itself. If it finds none, the assistant says so; install one and reopen Washi. With more than one, choose in Settings → Assistant, or with **Choose Assistant…** in the assistant's menu.

Your text goes only to the tool you picked, under your own account. With Ollama, it doesn't leave the computer.

## Open it {#open-it}

<kbd>cmd-shift-a</kbd>, View → Assistant, or the sparkles button in the status bar. It opens beside the note.

## Ask {#ask}

Type a question about the note and press <kbd>enter</kbd>, for example:

- “What are the open questions in this plan?”
- “Write three titles for this post.”
- “Is the tone of the second paragraph too harsh?”

**Stop** ends an answer early. **Clear Conversation** starts over.

## Actions {#actions}

Select text to work on that part only; with nothing selected, an action works on the whole note.

| Action | What it does |
|---|---|
| Improve | Clearer, smoother wording with the same meaning |
| Fix Grammar | Spelling, grammar and punctuation only |
| Simplify | Shorter words and sentences |
| Shorter | The same points in fewer words |
| Longer | More detail and examples |
| More Formal | A business tone |
| More Friendly | A warmer, more casual tone |
| Tidy Up Formatting | Consistent headings, lists and spacing in the Markdown |
| Summarize | A short summary |
| Continue Writing | Carries on from where the text ends |
| Translate… | Into the language you pick |
| To Slides | Turns the text into a [slide deck](/docs/slides/) |

## Use the answer {#use-the-answer}

Under each answer are the buttons that fit it:

- **Replace** puts an action's result in place of the selection or the note.
- **Insert After** adds it after the text, for **Continue Writing**.
- **Open in New Tab** puts it in a new note, as **To Slides** does with its deck.
- **Insert** puts the answer to a question at the caret, or in place of the selection.
- **Copy** copies it.

One <kbd>cmd-z</kbd> undoes what the assistant changed. Edits work in the formatted view, not in source mode.

If you changed the text while the assistant was working, Washi won't replace it; copy the answer instead.

## Choose a model {#choose-a-model}

Settings → Assistant → **Model for …** takes a model name for each tool, for example `sonnet` for Claude Code or `llama3.2` for Ollama. Leave it empty for the tool's own default.
