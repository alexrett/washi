---
title: Washin näkymät: lähdekoodi-, keskittymis- ja konetila
description: Näin Washin lähdekooditila, keskittymistila, kirjoituskonetila, sivupalkki, zoomaus ja tilarivi toimivat, ja näin teet oman väriteeman.
nav: Näkymät ja teemat
h1: Näkymät ja teemat
lead: Tapoja katsoa muistiinpanoa: muotoiltuna tai raakana, kaiken ympäröivän kanssa tai ilman mitään, vaaleana tai tummana.
---

## Ikkuna {#the-window}

- **Välilehdet** ylhäällä: yksi kutakin avointa muistiinpanoa kohden.
- **Sivupalkki** vasemmalla, kolmella välilehdellä: **Tiedostot** (<kbd>cmd-shift-1</kbd>), **Jäsennys** (<kbd>cmd-shift-2</kbd>) ja **Etsi** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> näyttää tai kätkee sen. Muuta sen leveyttä vetämällä reunasta.
- **Muistiinpano** keskellä, palstassa, jonka leveys määräytyy [Palstan leveys](/docs/settings/#text) -asetuksesta.
- **Tilarivi** alhaalla: onko muistiinpano tallennettu, sen sanat, merkit, lauseet ja lukuaika sekä painikkeet lähdekooditilalle, kirjoituskonetilalle, teemalle ja avustajalle.
- **Avustaja** oikealla, kun se on auki (<kbd>cmd-shift-a</kbd>).

## Lähdekooditila {#source-mode}

<kbd>cmd-/</kbd> näyttää muistiinpanon raakana Markdownina, ja jokainen `#`, `*` ja `|` on näkyvissä. Palaa muotoiltuun näkymään painamalla samaa uudelleen. Tilarivillä lukee **lähdekoodi**, kun tila on päällä.

Lähdekooditila koskee yhtä välilehteä: muut muistiinpanot pysyvät muotoiltuina. Muotoilun pikanäppäimet ja Muoto-valikko toimivat vain muotoillussa näkymässä.

Tiedostot, jotka eivät ole Markdownia, kuten HTML, JSON tai lähdekoodi, avautuvat aina lähdekooditilaan. Washi ei koskaan kirjoita niitä uudelleen Markdowniksi.

## Kirjoituskonetila {#typewriter-mode}

<kbd>f9</kbd> ottaa kirjoituskonetilan käyttöön ja poistaa sen käytöstä. Se löytyy myös kohdasta Näytä → Kirjoituskonetila ja tilarivin painikkeesta.

Kirjoituskonetilassa:

- rivi, jolle kirjoitat, pysyy ikkunan keskellä kuin kirjoituskoneessa;
- välilehdet, sivupalkki, tilarivi ja avustaja kätketään, joten jäljelle jää vain teksti.

> **Saat kaiken takaisin painamalla Esc** (tai uudelleen F9). Voit myös osoittaa ikkunan oikean yläkulman himmeää painiketta tai napsauttaa sivua hiiren oikealla painikkeella ja valita **Poistu kirjoituskonetilasta**.

## Keskittymistila {#focus-mode}

<kbd>f8</kbd> himmentää kaikki kappaleet paitsi sen, jota kirjoitat. Palauta muut painamalla samaa uudelleen. Se löytyy myös kohdasta Näytä → Keskittymistila.

Keskittymistila ja kirjoituskonetila toimivat yhdessä: ota molemmat käyttöön, niin sivulla on vain yksi kirkas kappale keskellä eikä mitään muuta.

## Zoomaus {#zoom}

| Toiminto | Pikanäppäin |
|---|---|
| Lähennä | <kbd>cmd-=</kbd> |
| Loitonna | <kbd>cmd--</kbd> |
| Todellinen koko | <kbd>cmd-0</kbd> |

Zoomaus muuttaa vain muistiinpanoa: välilehdet ja sivupalkki pysyvät ennallaan. Pysyvää muutosta varten aseta [Tekstin koko](/docs/settings/#text).

## Vaalea ja tumma {#light-and-dark}

<kbd>cmd-shift-l</kbd> tai tilarivin aurinko- ja kuupainike vaihtaa vaalean ja tumman teeman välillä. Jos haluat seurata järjestelmää tai käyttää aina samaa, valitse kohdassa Asetukset → Teema.

## Omat teemat {#custom-themes}

Teema on JSON-tiedosto [datakansion](/docs/settings/#data-folder) `themes`-kansiossa. Washi lukee kansiota käydessään: tallenna tiedosto sinne, niin sen teemat ilmestyvät kohtaan Asetukset → Teema.

Aloita lähdekoodin esimerkistä [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Tiedostossa on joukko teemoja:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` on `light` tai `dark`.
- `colors` ottaa heksavärejä; kahdeksannumeroinen väri, kuten `#C2410C33`, on osittain läpinäkyvä.
- Pois jättämäsi värit saavat tilan oletusvärit.
- Esimerkkitiedostossa on kaikkien värien nimet, `title_bar.background`-väristä `primary.background`-väriin.

## Oikeinkirjoitus {#spelling}

Väärin kirjoitetut sanat saavat punaiset pisteet. Napsauta sanaa hiiren oikealla painikkeella, niin saat ehdotukset sekä valinnat **Opi oikeinkirjoitus** ja **Ohita oikeinkirjoitus**. Voit poistaa sen käytöstä kohdassa Asetukset → [Tarkista oikeinkirjoitus](/docs/settings/#typing).
