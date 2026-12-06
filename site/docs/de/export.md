---
title: Markdown als PDF, Word, HTML und EPUB exportieren in Washi
description: So exportierst du eine Notiz aus Washi als PDF, Word, HTML, Folien, EPUB, LaTeX, OpenDocument oder RTF, druckst, teilst sie und kopierst formatierten Text.
nav: Exportieren, drucken, teilen
h1: Exportieren, drucken und teilen
lead: Mach aus einer Notiz ein PDF, ein Word-Dokument, eine Webseite oder ein E-Book, mit Bildern, Formeln und Diagrammen.
---

## Exportieren {#export}

Ablage → Exportieren, dann ein Format wählen. Washi fragt, wo die Datei gesichert werden soll.

| Format | Menüeintrag | Hinweise |
|---|---|---|
| PDF | PDF … (<kbd>cmd-shift-e</kbd>) | Gesetzt wie die Notiz, mit Seitenumbrüchen. |
| Word | Word (.docx) … | Öffnet sich in Word, Pages, Google Docs und LibreOffice. |
| HTML | HTML … | Eine Webseite, die du in jedem Browser öffnen oder auf eine Website stellen kannst. |
| Folien | Folien (PDF) … | Die Notiz als Präsentation, eine Folie pro Seite. Siehe [Folien](/docs/slides/). |
| EPUB | EPUB (Pandoc) … | Ein E-Book für Apple Books, Kobo und andere Reader. |
| LaTeX | LaTeX (Pandoc) … | Eine `.tex`-Datei für LaTeX. |
| OpenDocument | OpenDocument (Pandoc) … | Eine `.odt`-Datei für LibreOffice. |
| RTF | RTF (Pandoc) … | Rich Text für ältere Textverarbeitungen. |

Jeder Export enthält Bilder, Formeln, Mermaid-Diagramme, Tabellen, Fußnoten und das Inhaltsverzeichnis aus `[TOC]`. Wiki-Links werden zu normalen Links.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument und RTF werden von [Pandoc](https://pandoc.org) erstellt, einem kostenlosen Konverter. Wählst du eines davon zum ersten Mal, bietet Washi an, Pandoc herunterzuladen (etwa 40 MB), und behält es für später. Du kannst es auch vorab unter Einstellungen → Dateien → Pandoc holen.

PDF, Word, HTML und Folien brauchen kein Pandoc.

## Drucken {#print}

Ablage → Drucken setzt die Notiz wie der PDF-Export.

- **macOS** zeigt den gewohnten Druckdialog, in dem du auch als PDF sichern kannst.
- **Windows und Linux** öffnen das PDF im PDF-Viewer des Systems; drucke von dort.

## Teilen {#share}

Auf dem Mac sendet Ablage → Teilen die Notiz über das Teilen-Menü des Systems: Mail, Nachrichten, AirDrop, Notizen und andere Apps.

## Kopieren und einsetzen {#copy-and-paste}

- Kopierst du Text aus Washi, erhalten andere Apps formatierten Text: Fett bleibt fett in Mail, Word oder Google Docs.
- Setzt du aus Word, Google Docs, Pages oder einer Webseite ein, erhältst du sauberes Markdown ohne Schriften und Farben der Quelle.
- <kbd>cmd-shift-v</kbd> setzt reinen Text ein.

## Auf Telefon und Tablet {#on-the-phone-and-tablet}

Die Teilen-Schaltfläche in einer Notiz bietet **Markdown-Datei teilen**, **Als PDF exportieren**, **Als Word exportieren** und **Als HTML exportieren**.
