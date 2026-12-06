---
title: Export Markdownu do PDF, Wordu, HTML a EPUB ve Washi
description: Jak exportovat poznámku z Washi do PDF, Wordu, HTML, snímků, EPUB, LaTeXu, OpenDocument nebo RTF, vytisknout ji, sdílet a kopírovat formátovaný text.
nav: Export, tisk, sdílení
h1: Export, tisk a sdílení
lead: Udělejte z poznámky PDF, dokument Wordu, webovou stránku nebo e-knihu, i s obrázky, vzorci a diagramy.
---

## Export {#export}

Soubor → Exportovat a vyberte formát. Washi se zeptá, kam soubor uložit.

| Formát | Položka nabídky | Poznámka |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Vysázené jako poznámka, se zalomením stránek. |
| Word | Word (.docx)… | Otevře se ve Wordu, Pages, Google Docs i LibreOffice. |
| HTML | HTML… | Jedna webová stránka, kterou otevřete v libovolném prohlížeči nebo dáte na web. |
| Snímky | Snímky (PDF)… | Poznámka jako prezentace, jeden snímek na stránku. Viz [Prezentace](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-kniha pro Apple Books, Kobo a další čtečky. |
| LaTeX | LaTeX (Pandoc)… | Soubor `.tex` pro LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Soubor `.odt` pro LibreOffice. |
| RTF | RTF (Pandoc)… | Formátovaný text pro starší textové editory. |

Každý export obsahuje obrázky, vzorce, diagramy Mermaid, tabulky, poznámky pod čarou a obsah `[TOC]`. Wiki odkazy se změní v běžné odkazy.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument a RTF vytváří [Pandoc](https://pandoc.org), bezplatný převodník. Když poprvé vyberete některý z nich, Washi nabídne stažení Pandocu (asi 40 MB) a ponechá si ho pro příště. Můžete ho stáhnout i předem v Nastavení → Soubory → Pandoc.

PDF, Word, HTML a snímky Pandoc nepotřebují.

## Tisk {#print}

Soubor → Tisk vysází poznámku stejně jako export do PDF.

- **macOS** zobrazí obvyklý dialog tisku, kde můžete poznámku také uložit jako PDF.
- **Windows a Linux** otevřou PDF v systémovém prohlížeči PDF; tiskněte odtud.

## Sdílení {#share}

Na Macu Soubor → Sdílet odešle poznámku přes systémovou nabídku sdílení: Mail, Zprávy, AirDrop, Poznámky a další aplikace.

## Kopírování a vkládání {#copy-and-paste}

- Při kopírování textu z Washi dostanou ostatní aplikace formátovaný text: tučné zůstane tučné v Mailu, Wordu i Google Docs.
- Vložením z Wordu, Google Docs, Pages nebo webové stránky dostanete čistý Markdown bez písem a barev stránky.
- <kbd>cmd-shift-v</kbd> vloží prostý text.

## Na telefonu a tabletu {#on-the-phone-and-tablet}

Tlačítko sdílení v poznámce nabízí **Sdílet soubor Markdown**, **Exportovat do PDF**, **Exportovat do Wordu** a **Exportovat do HTML**.
