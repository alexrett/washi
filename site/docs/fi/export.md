---
title: Vie Markdown PDF-, Word-, HTML- ja EPUB-muotoon Washissa
description: Näin viet Washin muistiinpanon PDF-, Word-, HTML-, dia-, EPUB-, LaTeX-, OpenDocument- tai RTF-muotoon, tulostat ja jaat sen ja kopioit muotoiltua tekstiä.
nav: Vienti, tulostus, jako
h1: Vienti, tulostus ja jakaminen
lead: Tee muistiinpanosta PDF, Word-asiakirja, verkkosivu tai e-kirja kuvineen, kaavoineen ja kaavioineen.
---

## Vienti {#export}

Valitse Arkisto → Vie ja sitten muoto. Washi kysyy, minne tiedosto tallennetaan.

| Muoto | Valikon kohta | Huomioita |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Taitettu kuten muistiinpano, sivunvaihtoineen. |
| Word | Word (.docx)… | Avautuu Wordissa, Pagesissa, Google Docsissa ja LibreOfficessa. |
| HTML | HTML… | Yksi verkkosivu, jonka voit avata millä tahansa selaimella tai julkaista sivustolla. |
| Diat | Diat (PDF)… | Muistiinpano diaesityksenä, yksi dia sivua kohden. Katso [Diat](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-kirja Apple Booksiin, Koboon ja muihin lukulaitteisiin. |
| LaTeX | LaTeX (Pandoc)… | `.tex`-tiedosto LaTeXia varten. |
| OpenDocument | OpenDocument (Pandoc)… | `.odt`-tiedosto LibreOfficea varten. |
| RTF | RTF (Pandoc)… | Muotoiltua tekstiä vanhemmille tekstinkäsittelyohjelmille. |

Jokaisessa viennissä ovat mukana kuvat, kaavat, Mermaid-kaaviot, taulukot, alaviitteet ja `[TOC]`-sisällysluettelo. Wikilinkeistä tulee tavallisia linkkejä.

## Pandoc {#pandoc}

EPUB-, LaTeX-, OpenDocument- ja RTF-tiedostot tekee [Pandoc](https://pandoc.org), ilmainen muunnin. Kun valitset jonkin niistä ensimmäistä kertaa, Washi tarjoutuu lataamaan Pandocin (noin 40 Mt) ja säilyttää sen myöhempää käyttöä varten. Voit myös hankkia sen etukäteen kohdassa Asetukset → Tiedostot → Pandoc.

PDF, Word, HTML ja diat eivät tarvitse Pandocia.

## Tulostus {#print}

Arkisto → Tulosta taittaa muistiinpanon samoin kuin PDF-vienti.

- **macOS** näyttää tavallisen tulostusikkunan, jossa voit myös tallentaa PDF-tiedostona.
- **Windows ja Linux** avaavat PDF:n järjestelmän PDF-katseluohjelmassa; tulosta sieltä.

## Jakaminen {#share}

Macilla Arkisto → Jaa lähettää muistiinpanon järjestelmän jakovalikon kautta: Mail, Viestit, AirDrop, Muistiinpanot ja muut sovellukset.

## Kopioi ja liitä {#copy-and-paste}

- Kun kopioit tekstiä Washista, muut sovellukset saavat muotoiltua tekstiä: lihavointi säilyy Mailissa, Wordissa tai Google Docsissa.
- Kun liität Wordista, Google Docsista, Pagesista tai verkkosivulta, saat siistiä Markdownia ilman sivun fontteja ja värejä.
- <kbd>cmd-shift-v</kbd> liittää pelkkänä tekstinä.

## Puhelimella ja tabletilla {#on-the-phone-and-tablet}

Muistiinpanon jakopainike tarjoaa vaihtoehdot **Jaa Markdown-tiedosto**, **Vie PDF-muodossa**, **Vie Word-muodossa** ja **Vie HTML-muodossa**.
