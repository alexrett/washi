---
title: Izvoz Markdowna u PDF, Word, HTML i EPUB u Washiju
description: Kako izvesti bilješku iz Washija u PDF, Word, HTML, slajdove, EPUB, LaTeX, OpenDocument ili RTF, ispisati je, podijeliti i kopirati oblikovani tekst.
nav: Izvoz, ispis, dijeljenje
h1: Izvoz, ispis i dijeljenje
lead: Pretvorite bilješku u PDF, Word dokument, web-stranicu ili e-knjigu, sa slikama, formulama i dijagramima.
---

## Izvoz {#export}

Datoteka → Eksportiraj, zatim odaberite format. Washi pita gdje spremiti datoteku.

| Format | Stavka izbornika | Napomene |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Složen kao bilješka, s prijelomima stranica. |
| Word | Word (.docx)… | Otvara se u Wordu, Pagesu, Google Docsu i LibreOfficeu. |
| HTML | HTML… | Jedna web-stranica koju možete otvoriti u bilo kojem pregledniku ili staviti na web-mjesto. |
| Slajdovi | Slajdovi (PDF)… | Bilješka kao prezentacija, jedan slajd po stranici. Pogledajte [Slajdove](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-knjiga za Apple Books, Kobo i druge čitače. |
| LaTeX | LaTeX (Pandoc)… | Datoteka `.tex` za LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Datoteka `.odt` za LibreOffice. |
| RTF | RTF (Pandoc)… | Obogaćeni tekst za starije programe za obradu teksta. |

Svaki izvoz uključuje slike, formule, Mermaid dijagrame, tablice, fusnote i sadržaj `[TOC]`. Wiki poveznice postaju obične poveznice.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument i RTF izrađuje [Pandoc](https://pandoc.org), besplatan pretvarač. Kad prvi put odaberete jedan od tih formata, Washi nudi preuzimanje Pandoca, oko 40 MB, i zadržava ga za kasnije. Možete ga preuzeti i unaprijed u Postavke → Datoteke → Pandoc.

PDF, Word, HTML i slajdovi ne trebaju Pandoc.

## Ispis {#print}

Datoteka → Ispis slaže bilješku jednako kao izvoz u PDF.

- **macOS** prikazuje uobičajeni dijalog za ispis, u kojem možete i spremiti kao PDF.
- **Windows i Linux** otvaraju PDF u sistemskom pregledniku PDF-a; ispišite iz njega.

## Dijeljenje {#share}

Na Macu Datoteka → Dijeli šalje bilješku putem sistemskog izbornika za dijeljenje: Mail, Poruke, AirDrop, Bilješke i druge aplikacije.

## Kopiranje i lijepljenje {#copy-and-paste}

- Tekst kopiran iz Washija drugim aplikacijama dolazi oblikovan: podebljano ostaje podebljano u Mailu, Wordu ili Google Docsu.
- Lijepljenje iz Worda, Google Docsa, Pagesa ili s web-stranice daje čist Markdown, bez fontova i boja stranice.
- <kbd>cmd-shift-v</kbd> lijepi kao običan tekst.

## Na telefonu i tabletu {#on-the-phone-and-tablet}

Gumb za dijeljenje u bilješci nudi **Dijeli datoteku Markdown**, **Izvezi kao PDF**, **Izvezi kao Word** i **Izvezi kao HTML**.
