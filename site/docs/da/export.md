---
title: Eksportér Markdown til PDF, Word, HTML og EPUB i Washi
description: Sådan eksporterer du en note fra Washi til PDF, Word, HTML, dias, EPUB, LaTeX, OpenDocument eller RTF, udskriver og deler den og kopierer formateret tekst.
nav: Eksport, udskrivning, deling
h1: Eksport, udskrivning og deling
lead: Gør en note til en PDF, et Word-dokument, en webside eller en e-bog med billeder, formler og diagrammer.
---

## Eksport {#export}

Vælg Arkiv → Eksporter og derefter et format. Washi spørger, hvor filen skal gemmes.

| Format | Menupunkt | Bemærkninger |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Sat op som noten, med sideskift. |
| Word | Word (.docx)… | Kan åbnes i Word, Pages, Google Docs og LibreOffice. |
| HTML | HTML… | Én webside, du kan åbne i enhver browser eller lægge på et website. |
| Dias | Dias (PDF)… | Noten som præsentation, ét dias pr. side. Se [Dias](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | En e-bog til Apple Books, Kobo og andre læsere. |
| LaTeX | LaTeX (Pandoc)… | En `.tex`-fil til LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | En `.odt`-fil til LibreOffice. |
| RTF | RTF (Pandoc)… | Formateret tekst til ældre tekstbehandlingsprogrammer. |

Alle eksporter indeholder billeder, matematik, Mermaid-diagrammer, tabeller, fodnoter og indholdsfortegnelsen `[TOC]`. Wikilinks bliver til almindelige links.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument og RTF laves af [Pandoc](https://pandoc.org), et gratis konverteringsprogram. Første gang du vælger et af dem, tilbyder Washi at hente Pandoc, ca. 40 MB, og gemmer det til senere. Du kan også hente det på forhånd under Indstillinger → Filer → Pandoc.

PDF, Word, HTML og dias kræver ikke Pandoc.

## Udskriv {#print}

Arkiv → Udskriv sætter noten op på samme måde som PDF-eksporten.

- **macOS** viser den sædvanlige udskriftsdialog, hvor du også kan gemme som PDF.
- **Windows og Linux** åbner PDF'en i systemets PDF-fremviser; udskriv derfra.

## Del {#share}

På Mac sender Arkiv → Del noten via systemets delingsmenu: Mail, Beskeder, AirDrop, Noter og andre apps.

## Kopiér og indsæt {#copy-and-paste}

- Når du kopierer tekst fra Washi, får andre apps formateret tekst: fed forbliver fed i Mail, Word eller Google Docs.
- Når du indsætter fra Word, Google Docs, Pages eller en webside, får du ren Markdown uden sidens skrifttyper og farver.
- <kbd>cmd-shift-v</kbd> indsætter som almindelig tekst.

## På telefon og tablet {#on-the-phone-and-tablet}

Deleknappen i en note tilbyder **Del Markdown-fil**, **Eksporter som PDF**, **Eksporter som Word** og **Eksporter som HTML**.
