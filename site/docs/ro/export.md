---
title: Exportă Markdown în PDF, Word, HTML și EPUB cu Washi
description: Cum exporți o notiță Washi în PDF, Word, HTML, diapozitive, EPUB, LaTeX, OpenDocument sau RTF, cum o tipărești, o partajezi și copiezi text formatat.
nav: Export, tipărire, partajare
h1: Export, tipărire și partajare
lead: Transformă o notiță într-un PDF, un document Word, o pagină web sau o carte electronică, cu imaginile, formulele și diagramele ei.
---

## Export {#export}

Fișier → Exportă, apoi alege un format. Washi te întreabă unde să salveze fișierul.

| Format | Element de meniu | Observații |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Paginat ca notița, cu salturi de pagină. |
| Word | Word (.docx)… | Se deschide în Word, Pages, Google Docs și LibreOffice. |
| HTML | HTML… | O singură pagină web pe care o deschizi în orice browser sau o pui pe un site. |
| Diapozitive | Diapozitive (PDF)… | Notița ca prezentare, câte un diapozitiv pe pagină. Vezi [Diapozitive](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | O carte electronică pentru Apple Books, Kobo și alte cititoare. |
| LaTeX | LaTeX (Pandoc)… | Un fișier `.tex` pentru LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Un fișier `.odt` pentru LibreOffice. |
| RTF | RTF (Pandoc)… | Text formatat pentru procesoare de text mai vechi. |

Fiecare export include imaginile, formulele, diagramele Mermaid, tabelele, notele de subsol și cuprinsul `[TOC]`. Linkurile wiki devin linkuri obișnuite.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument și RTF sunt create de [Pandoc](https://pandoc.org), un convertor gratuit. Prima dată când alegi unul dintre ele, Washi se oferă să descarce Pandoc, aproximativ 40 MB, și îl păstrează pentru mai târziu. Îl poți obține și din timp, în Configurări → Fișiere → Pandoc.

PDF, Word, HTML și diapozitivele nu au nevoie de Pandoc.

## Tipărire {#print}

Fișier → Tipărește paginează notița la fel ca exportul în PDF.

- **macOS** afișează dialogul obișnuit de tipărire, din care poți și salva ca PDF.
- **Windows și Linux** deschid PDF-ul în vizualizatorul de PDF al sistemului; tipărește de acolo.

## Partajare {#share}

Pe Mac, Fișier → Partajează trimite notița prin meniul de partajare al sistemului: Mail, Mesaje, AirDrop, Notițe și alte aplicații.

## Copiere și lipire {#copy-and-paste}

- Textul copiat din Washi ajunge în alte aplicații formatat: aldinul rămâne aldin în Mail, Word sau Google Docs.
- Lipirea din Word, Google Docs, Pages sau dintr-o pagină web dă Markdown curat, fără fonturile și culorile paginii.
- <kbd>cmd-shift-v</kbd> lipește ca text simplu.

## Pe telefon și tabletă {#on-the-phone-and-tablet}

Butonul de partajare dintr-o notiță oferă **Distribuie fișierul Markdown**, **Exportă în PDF**, **Exportă în Word** și **Exportă în HTML**.
