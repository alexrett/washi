---
title: Exportera Markdown till PDF, Word, HTML och EPUB i Washi
description: Så exporterar du en anteckning i Washi till PDF, Word, HTML, bilder, EPUB, LaTeX, OpenDocument eller RTF, skriver ut, delar och kopierar formaterad text.
nav: Exportera, skriv ut, dela
h1: Exportera, skriva ut och dela
lead: Gör om en anteckning till en PDF, ett Word-dokument, en webbsida eller en e-bok, med bilder, formler och diagram.
---

## Exportera {#export}

Arkiv → Exportera, och välj sedan ett format. Washi frågar var filen ska sparas.

| Format | Menyalternativ | Kommentar |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Ser ut som anteckningen, med sidbrytningar. |
| Word | Word (.docx)… | Öppnas i Word, Pages, Google Docs och LibreOffice. |
| HTML | HTML… | En enda webbsida som du kan öppna i valfri webbläsare eller lägga på en webbplats. |
| Bilder | Bilder (PDF)… | Anteckningen som bildspel, en bild per sida. Se [Bildspel](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | En e-bok för Apple Books, Kobo och andra läsare. |
| LaTeX | LaTeX (Pandoc)… | En `.tex`-fil för LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | En `.odt`-fil för LibreOffice. |
| RTF | RTF (Pandoc)… | Formaterad text för äldre ordbehandlare. |

Varje export innehåller bilder, formler, Mermaid-diagram, tabeller, fotnoter och innehållsförteckningen `[TOC]`. Wikilänkar blir vanliga länkar.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument och RTF skapas av [Pandoc](https://pandoc.org), ett gratis konverteringsprogram. Första gången du väljer något av dem erbjuder Washi att hämta Pandoc, cirka 40 MB, och sparar det till senare. Du kan också hämta det i förväg under Inställningar → Filer → Pandoc.

PDF, Word, HTML och bilder behöver inte Pandoc.

## Skriv ut {#print}

Arkiv → Skriv ut formaterar anteckningen på samma sätt som PDF-exporten.

- **macOS** visar den vanliga utskriftsdialogen, där du också kan spara som PDF.
- **Windows och Linux** öppnar PDF-filen i systemets PDF-visare; skriv ut därifrån.

## Dela {#share}

På Mac skickar Arkiv → Dela anteckningen via systemets delningsmeny: Mail, Meddelanden, AirDrop, Anteckningar och andra appar.

## Kopiera och klistra in {#copy-and-paste}

- När du kopierar text från Washi får andra appar formaterad text: fet stil förblir fet i Mail, Word eller Google Docs.
- När du klistrar in från Word, Google Docs, Pages eller en webbsida får du ren Markdown, utan sidans typsnitt och färger.
- <kbd>cmd-shift-v</kbd> klistrar in som ren text.

## På telefon och surfplatta {#on-the-phone-and-tablet}

Delningsknappen i en anteckning erbjuder **Dela Markdown-fil**, **Exportera som PDF**, **Exportera som Word** och **Exportera som HTML**.
