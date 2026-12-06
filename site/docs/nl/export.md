---
title: Markdown exporteren naar PDF, Word, HTML en EPUB in Washi
description: Exporteer een notitie in Washi naar PDF, Word, HTML, dia’s, EPUB, LaTeX, OpenDocument of RTF, druk haar af, deel haar en kopieer opgemaakte tekst.
nav: Exporteren, afdrukken, delen
h1: Exporteren, afdrukken en delen
lead: Maak van een notitie een PDF, een Word-document, een webpagina of een e-book, met afbeeldingen, formules en diagrammen.
---

## Exporteren {#export}

Archief → Exporteer, en kies dan een formaat. Washi vraagt waar het bestand moet worden bewaard.

| Formaat | Menu-item | Opmerkingen |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Opgemaakt zoals de notitie, met pagina-einden. |
| Word | Word (.docx)… | Opent in Word, Pages, Google Docs en LibreOffice. |
| HTML | HTML… | Eén webpagina die je in elke browser kunt openen of op een site kunt zetten. |
| Dia’s | Dia’s (PDF)… | De notitie als presentatie, één dia per pagina. Zie [Dia’s](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Een e-book voor Apple Books, Kobo en andere e-readers. |
| LaTeX | LaTeX (Pandoc)… | Een `.tex`-bestand voor LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Een `.odt`-bestand voor LibreOffice. |
| RTF | RTF (Pandoc)… | Opgemaakte tekst voor oudere tekstverwerkers. |

Elke export bevat afbeeldingen, formules, Mermaid-diagrammen, tabellen, voetnoten en de inhoudsopgave van `[TOC]`. Wikilinks worden gewone links.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument en RTF worden gemaakt door [Pandoc](https://pandoc.org), een gratis conversieprogramma. De eerste keer dat je een van deze formaten kiest, biedt Washi aan Pandoc te downloaden, ongeveer 40 MB, en bewaart het voor later. Je kunt het ook vooraf ophalen in Instellingen → Bestanden → Pandoc.

PDF, Word, HTML en dia’s hebben Pandoc niet nodig.

## Afdrukken {#print}

Archief → Druk af maakt de notitie op zoals de PDF-export dat doet.

- **macOS** toont het gewone afdrukvenster, waar je ook als PDF kunt bewaren.
- **Windows en Linux** openen de PDF in de PDF-viewer van het systeem; druk vanaf daar af.

## Delen {#share}

Op de Mac stuurt Archief → Deel de notitie via het deelmenu van het systeem: Mail, Berichten, AirDrop, Notities en andere apps.

## Kopiëren en plakken {#copy-and-paste}

- Kopieer je tekst uit Washi, dan krijgen andere apps opgemaakte tekst: vet blijft vet in Mail, Word of Google Docs.
- Plak je uit Word, Google Docs, Pages of een webpagina, dan krijg je nette Markdown, zonder de lettertypen en kleuren van de pagina.
- <kbd>cmd-shift-v</kbd> plakt als platte tekst.

## Op de telefoon en tablet {#on-the-phone-and-tablet}

De deelknop in een notitie biedt **Deel Markdown-bestand**, **Exporteer als PDF**, **Exporteer als Word** en **Exporteer als HTML**.
