---
title: Esportare Markdown in PDF, Word, HTML ed EPUB con Washi
description: Esporta una nota di Washi in PDF, Word, HTML, diapositive, EPUB, LaTeX, OpenDocument o RTF, stampala, condividila e copia testo formattato in altre app.
nav: Esportare, stampare, condividere
h1: Esportare, stampare e condividere
lead: Trasforma una nota in un PDF, un documento Word, una pagina web o un e-book, con immagini, formule e diagrammi.
---

## Esportare {#export}

Archivio → Esporta, poi scegli un formato. Washi chiede dove salvare il file.

| Formato | Voce di menu | Note |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Impaginato come la nota, con interruzioni di pagina. |
| Word | Word (.docx)… | Si apre in Word, Pages, Google Docs e LibreOffice. |
| HTML | HTML… | Un'unica pagina web da aprire in qualsiasi browser o pubblicare su un sito. |
| Diapositive | Diapositive (PDF)… | La nota come presentazione, una diapositiva per pagina. Vedi [Diapositive](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Un e-book per Apple Books, Kobo e altri lettori. |
| LaTeX | LaTeX (Pandoc)… | Un file `.tex` per LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Un file `.odt` per LibreOffice. |
| RTF | RTF (Pandoc)… | Testo formattato per i programmi di videoscrittura meno recenti. |

Ogni esportazione include immagini, formule, diagrammi Mermaid, tabelle, note a piè di pagina e l'indice `[TOC]`. I link wiki diventano link normali.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument e RTF vengono creati da [Pandoc](https://pandoc.org), un convertitore gratuito. La prima volta che scegli uno di questi formati, Washi propone di scaricare Pandoc, circa 40 MB, e lo conserva per dopo. Puoi anche scaricarlo in anticipo in Impostazioni → File → Pandoc.

PDF, Word, HTML e diapositive non richiedono Pandoc.

## Stampare {#print}

Archivio → Stampa impagina la nota come l'esportazione in PDF.

- **macOS** mostra la solita finestra di stampa, dove puoi anche salvare in PDF.
- **Windows e Linux** aprono il PDF nel visualizzatore PDF del sistema; stampa da lì.

## Condividere {#share}

Su Mac, Archivio → Condividi invia la nota tramite il menu di condivisione del sistema: Mail, Messaggi, AirDrop, Note e altre app.

## Copiare e incollare {#copy-and-paste}

- Copiando testo da Washi, le altre app ricevono testo formattato: il grassetto resta grassetto in Mail, Word o Google Docs.
- Incollando da Word, Google Docs, Pages o da una pagina web si ottiene Markdown pulito, senza i font e i colori della pagina.
- <kbd>cmd-shift-v</kbd> incolla come testo semplice.

## Su telefono e tablet {#on-the-phone-and-tablet}

Il pulsante di condivisione in una nota offre **Condividi file Markdown**, **Esporta come PDF**, **Esporta come Word** ed **Esporta come HTML**.
