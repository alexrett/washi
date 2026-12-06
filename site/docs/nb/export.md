---
title: Eksporter Markdown til PDF, Word, HTML og EPUB i Washi
description: Slik eksporterer du et notat i Washi til PDF, Word, HTML, lysbilder, EPUB, LaTeX, OpenDocument eller RTF, skriver det ut, deler det og kopierer formatert tekst.
nav: Eksport, utskrift, deling
h1: Eksport, utskrift og deling
lead: Gjør et notat om til en PDF, et Word-dokument, en nettside eller en e-bok, med bilder, formler og diagrammer.
---

## Eksport {#export}

Arkiv → Eksporter, og velg et format. Washi spør hvor filen skal lagres.

| Format | Menyvalg | Merknader |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Satt som notatet, med sideskift. |
| Word | Word (.docx)… | Åpnes i Word, Pages, Google Docs og LibreOffice. |
| HTML | HTML… | Én nettside du kan åpne i en hvilken som helst nettleser eller legge ut på et nettsted. |
| Lysbilder | Lysbilder (PDF) … | Notatet som en lysbildefremvisning, ett lysbilde per side. Se [Lysbilder](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | En e-bok for Apple Books, Kobo og andre lesere. |
| LaTeX | LaTeX (Pandoc)… | En `.tex`-fil for LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | En `.odt`-fil for LibreOffice. |
| RTF | RTF (Pandoc)… | Formatert tekst for eldre tekstbehandlere. |

All eksport tar med bilder, formler, Mermaid-diagrammer, tabeller, fotnoter og innholdsfortegnelsen fra `[TOC]`. Wikilenker blir vanlige lenker.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument og RTF lages av [Pandoc](https://pandoc.org), et gratis konverteringsprogram. Første gang du velger et av dem, tilbyr Washi å laste ned Pandoc, omtrent 40 MB, og beholder det til senere. Du kan også hente det på forhånd under Innstillinger → Filer → Pandoc.

PDF, Word, HTML og lysbilder trenger ikke Pandoc.

## Utskrift {#print}

Arkiv → Skriv ut setter notatet på samme måte som PDF-eksporten.

- **macOS** viser den vanlige utskriftsdialogen, der du også kan arkivere som PDF.
- **Windows og Linux** åpner PDF-en i systemets PDF-viser; skriv ut derfra.

## Deling {#share}

På Mac sender Arkiv → Del notatet via systemets delingsmeny: Mail, Meldinger, AirDrop, Notater og andre apper.

## Kopier og lim inn {#copy-and-paste}

- Når du kopierer tekst fra Washi, får andre apper formatert tekst: fet tekst forblir fet i Mail, Word eller Google Docs.
- Når du limer inn fra Word, Google Docs, Pages eller en nettside, får du ren Markdown, uten sidens skrifter og farger.
- <kbd>cmd-shift-v</kbd> limer inn som ren tekst.

## På telefon og nettbrett {#on-the-phone-and-tablet}

Delingsknappen i et notat tilbyr **Del Markdown-fil**, **Eksporter som PDF**, **Eksporter som Word** og **Eksporter som HTML**.
