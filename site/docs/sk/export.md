---
title: Export Markdownu do PDF, Wordu, HTML a EPUB vo Washi
description: Ako exportovať poznámku z Washi do PDF, Wordu, HTML, snímok, EPUB, LaTeXu, OpenDocument či RTF, vytlačiť ju, zdieľať a kopírovať formátovaný text.
nav: Export, tlač, zdieľanie
h1: Export, tlač a zdieľanie
lead: Urobte z poznámky PDF, dokument Wordu, webovú stránku alebo e-knihu, aj s obrázkami, vzorcami a diagramami.
---

## Export {#export}

Súbor → Exportovať a vyberte formát. Washi sa opýta, kam súbor uložiť.

| Formát | Položka ponuky | Poznámky |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Vysádzané ako poznámka, so zalomením strán. |
| Word | Word (.docx)… | Otvorí sa vo Worde, Pages, Google Docs aj LibreOffice. |
| HTML | HTML… | Jedna webová stránka, ktorú otvoríte v ľubovoľnom prehliadači alebo zverejníte na webe. |
| Snímky | Snímky (PDF)… | Poznámka ako prezentácia, jedna snímka na stranu. Pozrite [Prezentácie](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-kniha pre Apple Books, Kobo a iné čítačky. |
| LaTeX | LaTeX (Pandoc)… | Súbor `.tex` pre LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Súbor `.odt` pre LibreOffice. |
| RTF | RTF (Pandoc)… | Formátovaný text pre staršie textové editory. |

Každý export obsahuje obrázky, matematiku, diagramy Mermaid, tabuľky, poznámky pod čiarou a obsah `[TOC]`. Wiki odkazy sa zmenia na bežné odkazy.

## Pandoc {#pandoc}

Formáty EPUB, LaTeX, OpenDocument a RTF vytvára [Pandoc](https://pandoc.org), bezplatný konvertor. Keď niektorý z nich vyberiete prvýkrát, Washi ponúkne stiahnutie Pandocu (asi 40 MB) a ponechá si ho na neskôr. Môžete ho získať aj vopred v Nastavenia → Súbory → Pandoc.

PDF, Word, HTML a snímky Pandoc nepotrebujú.

## Tlač {#print}

Súbor → Tlačiť vysadí poznámku rovnako ako export do PDF.

- **macOS** zobrazí bežný dialóg tlače, kde môžete aj uložiť PDF.
- **Windows a Linux** otvoria PDF v systémovom prehliadači PDF; tlačte odtiaľ.

## Zdieľanie {#share}

Na Macu Súbor → Zdieľať odošle poznámku cez systémovú ponuku zdieľania: Mail, Správy, AirDrop, Poznámky a ďalšie aplikácie.

## Kopírovanie a vkladanie {#copy-and-paste}

- Pri kopírovaní textu z Washi dostanú ostatné aplikácie formátovaný text: tučné písmo zostane tučné v Maile, Worde aj Google Docs.
- Vloženie z Wordu, Google Docs, Pages alebo webovej stránky dá čistý Markdown, bez písiem a farieb stránky.
- <kbd>cmd-shift-v</kbd> vloží obyčajný text.

## V telefóne a tablete {#on-the-phone-and-tablet}

Tlačidlo zdieľania v poznámke ponúka **Zdieľať súbor Markdown**, **Exportovať ako PDF**, **Exportovať ako Word** a **Exportovať ako HTML**.
