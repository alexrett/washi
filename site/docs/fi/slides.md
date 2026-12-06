---
title: Tee dioja Markdownista Washissa
description: Esitä Washin muistiinpano diaesityksenä: diojen vaihdot, asettelut, teemat, kuvat, sarakkeet ja puhujan muistiinpanot Marp-syntaksilla, ja vienti PDF:ksi.
nav: Diat
h1: Diat
lead: Minkä tahansa muistiinpanon voi esittää diaesityksenä. Kirjoita se Markdownilla, paina näppäintä ja esitä.
---

## Esitä muistiinpano dioina {#play-a-note-as-slides}

Näytä → Toista diaesitys (<kbd>cmd-alt-p</kbd>). Esityksen aikana:

| Näppäimet | Toiminto |
|---|---|
| <kbd>right</kbd> tai <kbd>space</kbd> | Seuraava dia |
| <kbd>left</kbd> | Edellinen dia |
| <kbd>n</kbd> | Näytä tai kätke puhujan muistiinpanot |
| <kbd>escape</kbd> | Lopeta esitys |

Arkisto → Vie → Diat (PDF) tallentaa esityksen PDF-tiedostona, yksi dia sivua kohden.

## Mistä diat alkavat {#where-slides-start}

- `---` omalla rivillään aloittaa uuden dian.
- Muistiinpano, jossa ei ole yhtään `---`-riviä, saa yhden dian kutakin `#`- ja `##`-otsikkoa kohden, joten tavallisen muistiinpanon voi esittää dioina sellaisenaan.
- Teksti, joka ei mahdu diaan, pienennetään.

```markdown
# Q4-katsaus

Myynti ja suunnitelmat

---

## Mikä onnistui

- Kaksi uutta markkina-aluetta
- Asiakaspoistuma laski 2 %:iin
```

## Aloita mallista {#start-from-a-template}

- Arkisto → **Uusi esitys** avaa esityksen, jossa on kaikki asettelut. Muuta tekstit ja säilytä tarvitsemasi.
- Muoto → **Dia** lisää kohdistimen kohdalle yhden asettelun: Otsikkodia, Luettelo, Kaksi saraketta, Kuva vasemmalla, Kuva oikealla, Osio tai Puhujan muistiinpano.
- [Avustajan](/docs/assistant/) toiminto **Dioiksi** tekee muistiinpanosta tai valinnasta esityksen.

## Direktiivit {#directives}

Diat käyttävät [Marpin](https://marp.app) syntaksia. Koko esityksen asetukset kirjoitetaan muistiinpanon alussa olevaan front matteriin:

```markdown
---
theme: gaia
paginate: true
footer: Q4-katsaus
---
```

| Direktiivi | Arvot | Mitä se tekee |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Esityksen ulkoasu |
| `paginate` | `true`, `false` | Dianumerot |
| `size` | `16:9`, `4:3` | Diojen muoto |
| `header`, `footer` | mikä tahansa teksti | Teksti jokaisessa diassa |
| `headingDivider` | `1`–`6` | Aloita dia jokaisesta tämän tai ylemmän tason otsikosta |
| `backgroundColor`, `color` | CSS-väri | Diojen ja tekstin värit |
| `class` | `lead`, `invert`, `columns` | Diojen asettelu |

## Asettelut {#layouts}

Luokka muuttaa yhden dian asettelua. Kirjoita se dialle HTML-kommenttiin:

```markdown
<!-- _class: lead -->
# Kiitos!
```

- `lead` keskittää dian: sopii otsikoille ja osioiden vaihdoille.
- `invert` vaihtaa vaalean ja tumman keskenään.
- `columns` sijoittaa jokaisen alaotsikon tai lohkon omaan sarakkeeseensa.

`<!-- _class: … -->` alaviivan kanssa koskee vain tätä diaa. `<!-- class: … -->` ilman alaviivaa koskee tätä ja kaikkia seuraavia dioja.

## Kuvat {#pictures}

| Kirjoitat | Saat |
|---|---|
| `![bg](photo.jpg)` | Kuva täyttää dian tekstin takana |
| `![bg contain](photo.jpg)` | Koko kuva mahtuu diaan |
| `![bg left:40%](photo.jpg)` | Kuva täyttää vasemmat 40 %, teksti on oikealla |
| `![bg right](photo.jpg)` | Kuva oikealla puoliskolla |
| `![bg vertical](a.jpg)` | Useita taustoja päällekkäin ylhäältä alas rinnakkain asettelun sijaan |
| `![w:300](chart.png)` | Kuva 300 pikselin levyisenä |

## Puhujan muistiinpanot {#speaker-notes}

Mikä tahansa muu HTML-kommentti on puhujan muistiinpano. Sitä ei näytetä diassa; lue se painamalla esityksen aikana <kbd>n</kbd>.

```markdown
## Hinnoittelu

- Ilmainen kaikilla alustoilla

<!-- Muistuta, että se on avointa lähdekoodia. -->
```

## Oletukset kaikille esityksille {#defaults-for-every-deck}

Asetukset → Diat määrää teeman, tummat diat, koon, fontin, dianumerot, ylätunnisteen ja alatunnisteen esityksille, jotka eivät määrää niitä itse. Ylä- tai alatunnisteessa `{title}` korvataan muistiinpanon nimellä. Katso [Asetukset](/docs/settings/#slides).
