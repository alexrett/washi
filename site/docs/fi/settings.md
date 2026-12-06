---
title: Washin asetukset: jokainen vaihtoehto esimerkein
description: Jokainen Washin asetus, sen oletus ja mitä se muuttaa: teema, fontit, tekstin koko, palstan leveys, kirjoitusapu, lainausmerkit, diat, avustaja ja tiedostot.
nav: Asetukset
h1: Asetukset
lead: Jokainen Washin Asetusten vaihtoehto, sen alkuperäinen arvo ja mitä se muuttaa.
---

Avaa Asetukset painamalla <kbd>cmd-,</kbd>, Macilla Washi-valikosta ja Windowsissa ja Linuxissa ☰-valikosta. Muutokset tulevat voimaan heti; Tallenna-painiketta ei ole. Asetuksissa on kaksi sivua: **Yleiset**, joka kuvataan tässä, ja **Pikanäppäimet**, joka kuvataan kohdassa [Pikanäppäimet](/docs/shortcuts/#change-a-shortcut).

## Ulkoasu {#appearance}

| Asetus | Oletus | Mitä se tekee |
|---|---|---|
| Teema | Järjestelmä | **Järjestelmä** seuraa tietokoneesi vaaleaa tai tummaa tilaa. **Vaalea** ja **Tumma** lukitsevat toisen. Myös themes-kansion omat teemat näkyvät tässä. |
| Kieli | Järjestelmä | Valikkojen ja viestien kieli. Washi puhuu 34 kieltä. |

<kbd>cmd-shift-l</kbd> vaihtaa vaalean ja tumman välillä milloin tahansa. Oman teeman tekemisestä kerrotaan kohdassa [Omat teemat](/docs/views/#custom-themes).

## Teksti {#text}

| Asetus | Oletus | Mitä se tekee |
|---|---|---|
| Tekstin fontti | Järjestelmä | Muistiinpanon tekstin fontti. Mikä tahansa tietokoneeseen asennettu fontti. |
| Koodin fontti | Järjestelmän tasalevyinen | Koodilohkojen, tekstin sisäisen koodin ja lähdekooditilan fontti. |
| Tekstin koko | 16 | Tekstin koko pisteinä 100 %:n zoomauksella, 10–32. |
| Palstan leveys | 48 | Tekstipalstan leveys em-yksikköinä, 30–120. Yhteen em-yksikköön mahtuu noin kaksi merkkiä, joten arvolla 48 riville mahtuu noin 96 merkkiä. |

Esimerkki: kun Tekstin koko on 18 ja Palstan leveys 40, teksti on suurempaa ja rivit lyhyempiä, mikä on helpompi lukea isolla näytöllä. Zoomaus (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) muuttaa muistiinpanon kokoa hetkellisesti muuttamatta näitä asetuksia.

## Kirjoittaminen {#typing}

| Asetus | Oletus | Mitä se tekee | Esimerkki |
|---|---|---|---|
| Rivinumerot koodilohkoissa | Pois | Numeroi jokaisen koodilohkon rivit. | |
| Yläindeksi ^x^ | Päällä | Sirkumfleksien välinen teksti piirretään yläindeksinä. Viennissä siitä tulee `<sup>`. | `x^2^` → x² |
| Alaindeksi ~x~ | Pois | Yksittäisten tildejen välinen teksti piirretään alaindeksinä. Aluksi pois, koska GitHub tulkitsee yksittäisen `~`-merkin yliviivaukseksi. | `H~2~O` → H₂O |
| Sulje sulkeet ja lainausmerkit | Päällä | Kun kirjoitat avaavan sulkeen tai lainausmerkin, sulkeva lisätään. Jos tekstiä on valittuna, se kääritään, ja `*`, `` ` `` ja `~` muotoilevat sen. | `(` → `()` |
| Älykäs välimerkitys | Päällä | Muuttaa kirjoituskoneen merkit typografisiksi. Ei koskaan koodissa. | `--` → —, `...` → …, `it's` → it’s |
| Lainausmerkit | Kielen mukaan | Lainausmerkit, joita älykäs välimerkitys käyttää. | katso alta |
| Emojikoodit | Päällä | Muuttaa kaksoispisteiden välisen koodin emojiksi ja näyttää luettelon kirjoittaessasi. | `:tada:` → 🎉 |
| Tarkista oikeinkirjoitus | Päällä | Merkitsee väärin kirjoitetut sanat punaisilla pisteillä. Napsauta sanaa hiiren oikealla painikkeella, niin saat ehdotukset sekä valinnat **Opi oikeinkirjoitus** ja **Ohita oikeinkirjoitus**. | |

### Lainausmerkit {#quotes}

| Valinta | `"quote"` kirjoitettuna antaa |
|---|---|
| Kielen mukaan | Washin kielen merkit alla olevan luettelon mukaan |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Suorat | "quote", muuttamattomana |

**Kielen mukaan** seuraa Washin valikkojen kieltä (Asetukset → Kieli), ei muistiinpanon kieltä. Venäjä, ukraina, ranska, espanja, italia, portugali, katalaani, kreikka, norja, arabia, persia ja vietnam saavat merkit « ». Saksa, tšekki, slovakki, puola, romania, kroatia, unkari, tanska, bulgaria ja liettua saavat merkit „ “. Kaikki muut kielet saavat merkit “ ”.

### Oikeinkirjoituksen sanakirjat {#spelling-dictionaries}

- **macOS** käyttää Macin omia sanakirjoja. Opettamasi sanat ovat yhteisiä muiden Mac-sovellusten kanssa.
- **Windows** käyttää Windowsin omia oikolukijoita niille kielille, jotka on lisätty Windowsin asetuksissa.
- **Linux** käyttää Hunspell-sanakirjoja kansiosta `/usr/share/hunspell` ja vastaavista kansioista. Asenna omien kieliesi sanakirjat, esimerkiksi `sudo apt install hunspell-de-de` tai `sudo dnf install hunspell-de`.

Jokainen kirjoitusjärjestelmä tarkistetaan omalla kielellään, joten samassa muistiinpanossa sekä venäjä että englanti tarkistetaan.

## Diat {#slides}

Oletukset kaikille diaesityksille. Esityksen omat asetukset sen front matterissa voittavat. Katso [Diat](/docs/slides/).

| Asetus | Oletus | Mitä se tekee |
|---|---|---|
| Teema | Klassinen | **Klassinen**, **Lämmin (Gaia)** tai **Keskitetty (Uncover)**: Marpin kolme teemaa. |
| Tummat diat | Pois | Vaalea teksti tummilla dioilla. Dia, jolla on luokka `invert`, on silloin vaalea. |
| Koko | 16:9 | 16:9 tai 4:3. |
| Diojen fontti | Sama kuin tekstissä | Fontti vain dioille. |
| Dianumerot | Päällä | Numerot jokaisen dian kulmassa. |
| Ylätunniste | tyhjä | Teksti jokaisen dian yläreunassa. `{title}` korvataan muistiinpanon nimellä. |
| Alatunniste | tyhjä | Teksti jokaisen dian alareunassa, ja `{title}` toimii kuten ylätunnisteessa. |

Esimerkki: Alatunniste `{title} · ACME` muistiinpanossa nimeltä `Q4 review.md` näyttää jokaisessa diassa ”Q4 review · ACME”.

## Avustaja {#assistant}

| Asetus | Oletus | Mitä se tekee |
|---|---|---|
| Avustaja | Automaattinen | Mitä tekoälytyökalua käytetään: Claude Code, Codex, Gemini CLI vai Ollama. **Automaattinen** ottaa ensimmäisen tietokoneelta löytyvän. |
| Malli (…) | tyhjä | Mallin nimi kyseiselle työkalulle. Tyhjänä käytetään työkalun omaa oletusta. |

Tekstisi lähetetään vain valitsemallesi työkalulle. Katso [Avustaja](/docs/assistant/).

## Tiedostot {#files}

| Asetus | Mitä se tekee |
|---|---|
| Markdown-tiedostot | Näyttää, avaako Washi `.md`-tiedostot kaksoisosoituksella, ja siinä on painike, jolla Washista tulee oletussovellus. Näkyy järjestelmissä, joissa Washi pystyy tarkistamaan tämän. |
| Pandoc | Näyttää, onko Pandoc asennettu, ja siinä on painike sen lataamiseen. Pandocia tarvitaan vain EPUB-, LaTeX-, OpenDocument- ja RTF-vientiin. |

## Datakansio {#data-folder}

Asetukset, pikanäppäimet, omat teemat ja tallentamattomat välilehdet säilytetään yhdessä kansiossa:

| Järjestelmä | Kansio |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Sen sisällä:

- `settings.json`: tämän sivun asetukset.
- `keymap.json`: omat pikanäppäimesi. Katso [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: omat teemat.

Jos haluat aloittaa alusta oletusasetuksilla, lopeta Washi ja poista `settings.json`. Jos tiedostoa ei voi lukea, Washi käynnistyy oletuksilla ja säilyttää rikkinäisen tiedoston nimellä `settings.json.bad`.

### settings.json {#settingsjson}

Tiedostoa voi muokata käsin, kun Washi on suljettu. Jokainen avain on valinnainen:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` tai oman teeman nimi.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` tai `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` tarkoittaa järjestelmän valintaa tai Automaattista.
- `offer_default_app`: `false` piilottaa palkin, joka tarjoaa Markdown-tiedostojen avaamista Washilla.

### Erilliset asetukset testausta varten {#separate-settings-for-testing}

Aseta ympäristömuuttuja `WASHI_SESSION_DIR` osoittamaan toiseen kansioon, niin Washi käyttää omia asetuksiaan ja tallentamattomia välilehtiään, esimerkiksi kun haluat kokeilla uutta versiota koskematta omiisi:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
