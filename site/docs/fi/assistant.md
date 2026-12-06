---
title: Washin avustaja: muokkaa omalla tekoälytyökalullasi
description: Paranna, lyhennä, käännä tai tiivistä muistiinpano tai tee siitä diat Claude Coden, Codexin, Gemini CLI:n tai Ollaman avulla. Ei omaa tekoälypalvelua.
nav: Avustaja
h1: Avustaja
lead: Kysy muistiinpanosta tai anna tekoälytyökalun parantaa, lyhentää tai kääntää se. Washi käyttää työkalua, joka sinulla jo on; sillä ei ole omaa tekoälypalvelua.
---

Avustaja on työpöytäsovelluksessa Macilla, Windowsilla ja Linuxilla.

## Mitä tarvitset {#what-you-need}

Yhden näistä komentorivityökaluista, asennettuna ja sisäänkirjautuneena tietokoneella:

| Työkalu | Mistä sen saa |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), joka ajaa malleja omalla tietokoneellasi ilman verkkoyhteyttä |

Washi löytää työkalun itse. Jos se ei löydä yhtään, avustaja kertoo sen; asenna jokin ja avaa Washi uudelleen. Jos työkaluja on useampi, valitse kohdassa Asetukset → Avustaja tai avustajan valikon kohdasta **Valitse avustaja…**.

Tekstisi lähetetään vain valitsemallesi työkalulle omalla tililläsi. Ollamaa käytettäessä se ei poistu tietokoneelta.

## Avaa se {#open-it}

<kbd>cmd-shift-a</kbd>, Näytä → Avustaja tai tilarivin kipinäpainike. Se avautuu muistiinpanon viereen.

## Kysy {#ask}

Kirjoita kysymys muistiinpanosta ja paina <kbd>enter</kbd>, esimerkiksi:

- ”Mitkä kysymykset tässä suunnitelmassa ovat vielä avoinna?”
- ”Kirjoita tälle julkaisulle kolme otsikkoa.”
- ”Onko toisen kappaleen sävy liian tyly?”

**Pysäytä** lopettaa vastauksen kesken. **Tyhjennä keskustelu** aloittaa alusta.

## Toiminnot {#actions}

Valitse tekstiä, jos haluat käsitellä vain sitä osaa; jos mitään ei ole valittuna, toiminto koskee koko muistiinpanoa.

| Toiminto | Mitä se tekee |
|---|---|
| Paranna | Selkeämpi ja sujuvampi sanamuoto samalla merkityksellä |
| Korjaa kielioppi | Vain oikeinkirjoitus, kielioppi ja välimerkit |
| Yksinkertaista | Lyhyemmät sanat ja lauseet |
| Lyhyemmäksi | Samat asiat vähemmillä sanoilla |
| Pidemmäksi | Lisää yksityiskohtia ja esimerkkejä |
| Muodollisemmaksi | Asiallinen sävy |
| Ystävällisemmäksi | Lämpimämpi, rennompi sävy |
| Siisti muotoilu | Yhtenäiset otsikot, luettelot ja välit Markdownissa |
| Tiivistä | Lyhyt tiivistelmä |
| Jatka kirjoittamista | Jatkaa siitä, mihin teksti päättyy |
| Käännä… | Valitsemallesi kielelle |
| Dioiksi | Tekee tekstistä [diaesityksen](/docs/slides/) |

## Käytä vastausta {#use-the-answer}

Jokaisen vastauksen alla ovat siihen sopivat painikkeet:

- **Korvaa** sijoittaa toiminnon tuloksen valinnan tai muistiinpanon tilalle.
- **Lisää perään** lisää sen tekstin perään, toimintoa **Jatka kirjoittamista** varten.
- **Avaa uudessa välilehdessä** sijoittaa sen uuteen muistiinpanoon, kuten **Dioiksi** tekee esitykselleen.
- **Lisää** sijoittaa kysymyksen vastauksen kohdistimen kohdalle tai valinnan tilalle.
- **Kopioi** kopioi sen.

Yksi <kbd>cmd-z</kbd> peruu avustajan tekemän muutoksen. Muokkaukset toimivat muotoillussa näkymässä, eivät lähdekooditilassa.

Jos muutit tekstiä avustajan työskennellessä, Washi ei korvaa sitä; kopioi vastaus sen sijaan.

## Valitse malli {#choose-a-model}

Asetukset → Avustaja → **Malli (…)** ottaa mallin nimen kullekin työkalulle, esimerkiksi `sonnet` Claude Codelle tai `llama3.2` Ollamalle. Jätä tyhjäksi, niin käytetään työkalun omaa oletusta.
