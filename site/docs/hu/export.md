---
title: Markdown exportálása PDF-be, Wordbe, HTML-be és EPUB-ba
description: Washi-jegyzet exportálása PDF, Word, HTML, diák, EPUB, LaTeX, OpenDocument vagy RTF formátumba, nyomtatás, megosztás és formázott szöveg másolása.
nav: Exportálás, nyomtatás, megosztás
h1: Exportálás, nyomtatás és megosztás
lead: Készítsen a jegyzetből PDF-et, Word-dokumentumot, weboldalt vagy e-könyvet, a képekkel, képletekkel és diagramokkal együtt.
---

## Exportálás {#export}

Válassza a Fájl → Exportálás menüt, majd egy formátumot. A Washi megkérdezi, hová mentse a fájlt.

| Formátum | Menüpont | Megjegyzés |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Úgy szedve, mint a jegyzet, oldaltörésekkel. |
| Word | Word (.docx)… | Megnyílik a Wordben, a Pagesben, a Google Dokumentumokban és a LibreOffice-ban. |
| HTML | HTML… | Egyetlen weboldal, amely bármely böngészőben megnyitható vagy feltehető egy webhelyre. |
| Diák | Diák (PDF)… | A jegyzet diavetítésként, oldalanként egy diával. Lásd: [Diák](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-könyv az Apple Books, a Kobo és más olvasók számára. |
| LaTeX | LaTeX (Pandoc)… | `.tex` fájl LaTeX-hez. |
| OpenDocument | OpenDocument (Pandoc)… | `.odt` fájl a LibreOffice-hoz. |
| RTF | RTF (Pandoc)… | Formázott szöveg régebbi szövegszerkesztőkhöz. |

Minden exportálás tartalmazza a képeket, a képleteket, a Mermaid-diagramokat, a táblázatokat, a lábjegyzeteket és a `[TOC]` tartalomjegyzéket. A wikihivatkozásokból közönséges hivatkozások lesznek.

## Pandoc {#pandoc}

Az EPUB, LaTeX, OpenDocument és RTF fájlokat a [Pandoc](https://pandoc.org), egy ingyenes konverter készíti. Amikor először választja ezek egyikét, a Washi felajánlja a Pandoc letöltését (kb. 40 MB), és megtartja későbbre. Előre is beszerezheti a Beállítások → Fájlok → Pandoc lehetőségnél.

A PDF, a Word, a HTML és a diák exportálásához nem kell Pandoc.

## Nyomtatás {#print}

A Fájl → Nyomtatás ugyanúgy szedi a jegyzetet, mint a PDF-exportálás.

- **macOS** alatt a szokásos nyomtatási párbeszédablak jelenik meg, ahol PDF-ként is menthet.
- **Windowson és Linuxon** a PDF a rendszer PDF-megjelenítőjében nyílik meg; onnan nyomtathat.

## Megosztás {#share}

Macen a Fájl → Megosztás a rendszer megosztási menüjével küldi el a jegyzetet: Mail, Üzenetek, AirDrop, Jegyzetek és más alkalmazások.

## Másolás és beillesztés {#copy-and-paste}

- A Washiból másolt szöveg más alkalmazásokban formázott marad: a félkövér a Mailben, a Wordben vagy a Google Dokumentumokban is félkövér.
- A Wordből, a Google Dokumentumokból, a Pagesből vagy weboldalról beillesztett szöveg tiszta Markdown lesz, az oldal betűtípusai és színei nélkül.
- A <kbd>cmd-shift-v</kbd> egyszerű szövegként illeszt be.

## Telefonon és táblagépen {#on-the-phone-and-tablet}

A jegyzet megosztás gombja a következőket kínálja: **Markdown-fájl megosztása**, **Exportálás PDF-ként**, **Exportálás Wordként** és **Exportálás HTML-ként**.
