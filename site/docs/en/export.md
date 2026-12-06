---
title: Export Markdown to PDF, Word, HTML and EPUB in Washi
description: How to export a Washi note to PDF, Word, HTML, slides, EPUB, LaTeX, OpenDocument or RTF, print it, share it, and copy formatted text to other apps.
nav: Export, print, share
h1: Export, print and share
lead: Turn a note into a PDF, a Word document, a web page or an e-book, with its pictures, formulas and diagrams.
---

## Export {#export}

File → Export, then pick a format. Washi asks where to save the file.

| Format | Menu item | Notes |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Typeset like the note, with page breaks. |
| Word | Word (.docx)… | Opens in Word, Pages, Google Docs and LibreOffice. |
| HTML | HTML… | One web page you can open in any browser or put on a site. |
| Slides | Slides (PDF)… | The note as a slideshow, one slide per page. See [Slides](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | An e-book for Apple Books, Kobo and other readers. |
| LaTeX | LaTeX (Pandoc)… | A `.tex` file for LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | An `.odt` file for LibreOffice. |
| RTF | RTF (Pandoc)… | Rich text for older word processors. |

Every export includes pictures, math, Mermaid diagrams, tables, footnotes and the `[TOC]` table of contents. Wiki links become ordinary links.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument and RTF are made by [Pandoc](https://pandoc.org), a free converter. The first time you pick one of them, Washi offers to download Pandoc, about 40 MB, and keeps it for later. You can also get it ahead of time in Settings → Files → Pandoc.

PDF, Word, HTML and slides don't need Pandoc.

## Print {#print}

File → Print typesets the note as the PDF export does.

- **macOS** shows the usual print dialog, where you can also save as PDF.
- **Windows and Linux** open the PDF in the system's PDF viewer; print from there.

## Share {#share}

On the Mac, File → Share sends the note with the system's share menu: Mail, Messages, AirDrop, Notes and other apps.

## Copy and paste {#copy-and-paste}

- Copying text from Washi gives other apps formatted text: bold stays bold in Mail, Word or Google Docs.
- Pasting from Word, Google Docs, Pages or a web page gives clean Markdown, without the page's fonts and colors.
- <kbd>cmd-shift-v</kbd> pastes as plain text.

## On the phone and tablet {#on-the-phone-and-tablet}

The share button in a note offers **Share Markdown File**, **Export as PDF**, **Export as Word** and **Export as HTML**.
