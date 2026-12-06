---
title: Washi iPhonelle, iPadille ja Androidille: käyttöohje
description: Missä Washi pitää muistiinpanot iPhonella, iPadilla ja Androidilla, niiden järjestely, haku, muotoilu ja vienti sekä synkronointi iCloud Drivella tai Gitillä.
nav: Mobiilisovellukset
h1: Mobiilisovellukset
lead: Washi iPhonelle, iPadille ja Androidille käyttää samaa editoria kuin työpöytäsovellus. Muistiinpanot ovat sielläkin tavallisia Markdown-tiedostoja.
---

## Missä muistiinpanot säilytetään {#where-notes-are-kept}

Valitse kohdassa Asetukset → **Muistiinpanojen sijainti**:

| Valinta | Missä | Sopii |
|---|---|---|
| Tällä iPhonella, Tällä iPadilla, Tässä puhelimessa tai Tässä tabletissa | Kansio laitteella. iOS:ssä se näkyy Tiedostot-apissa Washin alla. | Muistiinpanoille vain tällä laitteella |
| iCloud Drive (iPhone ja iPad) | Washin kansio iCloud Drivessa | Samoille muistiinpanoille iPhonella, iPadilla ja Macilla |
| Git-arkisto | Repositoriosi klooni | Samoille muistiinpanoille kaikilla laitteilla, myös Androidilla, Windowsilla ja Linuxilla |

iCloud Drivea varten kirjaudu iCloudiin ja ota iCloud Drive käyttöön laitteen asetuksissa. Gitistä kerrotaan kohdassa [Git iPhonella, iPadilla ja Androidilla](/docs/git/#on-iphone-ipad-and-android).

## Muistiinpanot ja kansiot {#notes-and-folders}

- Kirjoita uusi muistiinpano napauttamalla kynää. **Uusi kansio** luo kansion.
- Avaa kansio napauttamalla sitä ja muokkaa muistiinpanoa napauttamalla sitä.
- Muistiinpanon tai kansion **⋯**-painike avaa sen valikon: **Nimeä uudelleen**, **Siirrä kansioon**, **Jaa** ja **Poista**.
- Poistoa ei voi perua, ja kansion poistaminen poistaa myös sen muistiinpanot. Gitiä käytettäessä ne ovat yhä historiassa.

## Haku {#search}

Muistiinpanoluettelon hakukenttä etsii kaikista kansioista: ensin muistiinpanojen nimistä, sitten tekstistä.

## Kirjoittaminen {#writing}

Editori toimii kuten tietokoneella: kirjoita Markdownia, ja se muuttuu muotoiluksi. Katso [Markdownin kirjoittaminen](/docs/writing/).

Näppäimistön yläpuolella olevassa palkissa on:

- painikkeet yleisimmille muotoiluille, kuten lihavoinnille, kursiiville ja luetteloille;
- **Tekstityyli**: tavallinen teksti tai otsikko 1–6;
- **Lisää**: taulukko, koodilohko, kaavalohko, vaakaviiva, linkki tai kuva leikepöydältä;
- taulukossa **+ Rivi**, **+ Sarake**, **− Rivi** ja **− Sarake**;
- väärin kirjoitetun sanan kohdalla ehdotukset, **Opi oikeinkirjoitus** ja **Ohita oikeinkirjoitus**.

Kun haluat lisätä kuvan, kopioi se ensin (Kuvat-apissa: Jaa → Kopioi) ja valitse sitten **Lisää → Kuva leikepöydältä**.

Napauta linkkiä tai kuvaa ja sitten **Muokkaa**, jos haluat muuttaa sitä, tai **Avaa**, jos haluat seurata linkkiä.

## Muistiinpanon valikko {#a-notes-menu}

Muistiinpanon yläreunan valikossa on:

- **Etsi muistiinpanosta**
- **Sisältö**: muistiinpanon otsikot; siirry otsikkoon napauttamalla sitä.
- **Markdown-lähde** ja **Muotoiltu näkymä**, joilla vaihdat raa'an Markdownin ja muotoilun välillä.
- **Jaa Markdown-tiedosto**, **Vie PDF-muodossa**, **Vie Word-muodossa** ja **Vie HTML-muodossa**.

Lukiessasi muistiinpanon alareunan palkki näyttää sen sanamäärän ja lukuajan.

## iPad ja Android-tabletit {#ipad-and-android-tablets}

- Muistiinpanoluettelo pysyy avoimen muistiinpanon vieressä.
- Fyysisellä näppäimistöllä Macin [pikanäppäimet](/docs/shortcuts/) toimivat, esimerkiksi ⌘B lihavoi iPadilla ja Ctrl+B Androidilla.

## Asetukset {#settings}

Puhelimen ja tabletin asetuksissa ovat työpöytäsovelluksen ulkoasu, teksti ja kirjoitusapu (sulkeiden sulkeminen, älykäs välimerkitys, emojikoodit, rivinumerot koodissa), muistiinpanojen sijainti ja Git. Mitä kukin vaihtoehto tekee, kerrotaan kohdassa [Asetukset](/docs/settings/).
