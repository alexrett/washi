---
title: Eksport Markdown do PDF, Worda, HTML i EPUB w Washi
description: Jak wyeksportować notatkę Washi do PDF, Worda, HTML, slajdów, EPUB, LaTeX, OpenDocument lub RTF, wydrukować ją, udostępnić i skopiować sformatowany tekst.
nav: Eksport, druk, udostępnianie
h1: Eksport, drukowanie i udostępnianie
lead: Zamień notatkę w PDF, dokument Worda, stronę internetową lub e-book, razem z obrazami, wzorami i diagramami.
---

## Eksport {#export}

Plik → Eksportuj, a potem wybierz format. Washi zapyta, gdzie zapisać plik.

| Format | Pozycja menu | Uwagi |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Złożony tak jak notatka, z podziałem na strony. |
| Word | Word (.docx)… | Otwiera się w Wordzie, Pages, Google Docs i LibreOffice. |
| HTML | HTML… | Jedna strona internetowa, którą otworzysz w dowolnej przeglądarce lub umieścisz na stronie. |
| Slajdy | Slajdy (PDF)… | Notatka jako pokaz slajdów, po jednym slajdzie na stronę. Zobacz [Slajdy](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-book dla Apple Books, Kobo i innych czytników. |
| LaTeX | LaTeX (Pandoc)… | Plik `.tex` dla LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Plik `.odt` dla LibreOffice. |
| RTF | RTF (Pandoc)… | Tekst sformatowany dla starszych edytorów tekstu. |

Każdy eksport zawiera obrazy, wzory, diagramy Mermaid, tabele, przypisy i spis treści `[TOC]`. Linki wiki stają się zwykłymi linkami.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument i RTF tworzy [Pandoc](https://pandoc.org), darmowy konwerter. Gdy pierwszy raz wybierzesz jeden z tych formatów, Washi zaproponuje pobranie programu Pandoc (około 40 MB) i zachowa go na później. Możesz go też pobrać wcześniej w Ustawienia → Pliki → Pandoc.

PDF, Word, HTML i slajdy nie wymagają programu Pandoc.

## Drukowanie {#print}

Plik → Drukuj… składa notatkę tak samo jak eksport do PDF.

- **macOS** pokazuje zwykłe okno drukowania, w którym można też zapisać PDF.
- **Windows i Linux** otwierają PDF w systemowej przeglądarce PDF; drukuj stamtąd.

## Udostępnianie {#share}

Na Macu Plik → Udostępnij… wysyła notatkę przez systemowe menu udostępniania: do Poczty, Wiadomości, AirDrop, Notatek i innych aplikacji.

## Kopiowanie i wklejanie {#copy-and-paste}

- Tekst skopiowany z Washi trafia do innych aplikacji sformatowany: pogrubienie pozostaje pogrubieniem w Poczcie, Wordzie czy Google Docs.
- Wklejanie z Worda, Google Docs, Pages lub strony internetowej daje czysty Markdown, bez czcionek i kolorów strony.
- <kbd>cmd-shift-v</kbd> wkleja zwykły tekst.

## Na telefonie i tablecie {#on-the-phone-and-tablet}

Przycisk udostępniania w notatce oferuje **Udostępnij plik Markdown**, **Eksportuj do PDF**, **Eksportuj do Worda** i **Eksportuj do HTML**.
