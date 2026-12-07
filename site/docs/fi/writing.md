---
title: Markdownin kirjoittaminen Washissa: syntaksi esimerkein
description: Mitä Washiin kirjoitetaan otsikoille, luetteloille, tehtäville, taulukoille, koodille, kaavoille, kaavioille, linkeille, kuville, alaviitteille ja huomioille.
nav: Markdownin kirjoittaminen
h1: Markdownin kirjoittaminen
lead: Kirjoita Markdownia, ja Washi muotoilee sen saman tien. Tiedostoon jää Markdown, joten mikä tahansa muu sovellus pystyy lukemaan sen.
---

## Miten se toimii {#how-it-works}

Washissa ei ole erillistä esikatselua. Kun kirjoitat rivin alkuun `## `, rivistä tulee heti otsikko. Kun suljet `**bold**`, tähdet katoavat ja sana lihavoituu. Yksi <kbd>cmd-z</kbd> palauttaa kirjoittamasi tekstin, jos halusit tähdet näkyviin.

Voit myös muotoilla pikanäppäimillä ja Muoto-valikosta kirjoittamatta lainkaan Markdownia. Kun haluat nähdä ja muokata raakaa Markdownia, siirry [lähdekooditilaan](/docs/views/#source-mode) painamalla <kbd>cmd-/</kbd>.

## Teksti {#text}

| Kirjoitat | Saat | Tai paina |
|---|---|---|
| `**bold**` | **lihavoitu** | <kbd>cmd-b</kbd> |
| `*italic*` | *kursivoitu* | <kbd>cmd-i</kbd> |
| `~~struck~~` | yliviivattu | <kbd>cmd-shift-x</kbd> |
| gravis kummallekin puolelle | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | korostettu | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (yläindeksi) | |
| `H~2~O` | H₂O (alaindeksi, kun se on otettu käyttöön Asetuksissa) | |
| `[Washi](https://washi.malikov.tech)` | linkki | <kbd>cmd-k</kbd> |

Kun tekstiä on valittuna, merkki `*`, `` ` `` tai `~` kääritään valinnan ympärille. Myös sulkeet ja lainausmerkit kääritään valinnan ympärille.

<kbd>shift-enter</kbd> aloittaa uuden rivin samassa kappaleessa.

## Otsikot {#headings}

Kirjoita rivin alkuun yhdestä kuuteen `#`-merkkiä ja välilyönti:

```markdown
# Otsikko 1
## Otsikko 2
### Otsikko 3
```

Tai paina <kbd>cmd-1</kbd>–<kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> muuttaa otsikon takaisin tavalliseksi tekstiksi. Otsikot näkyvät sivupalkin Jäsennyksessä (<kbd>cmd-shift-2</kbd>); siirry otsikkoon osoittamalla sitä.

## Luettelot ja tehtävät {#lists-and-tasks}

| Kirjoitat rivin alkuun | Saat |
|---|---|
| `- ` tai `* ` tai `+ ` | luettelomerkein merkityn luettelon |
| `1. ` | numeroidun luettelon |
| `[ ] ` tai `- [ ] ` | tekemättömän tehtävän |
| `[x] ` | tehdyn tehtävän |
| `> ` | lainauksen |
| `---` ja <kbd>enter</kbd> | vaakaviivan |

- <kbd>tab</kbd> sisentää luettelon kohdan, <kbd>shift-tab</kbd> siirtää sen takaisin ulos.
- <kbd>enter</kbd> tyhjässä kohdassa päättää luettelon.
- Rastita valintaruutu osoittamalla sitä.
- Muoto-valikon pikanäppäimet: luettelomerkit <kbd>cmd-alt-u</kbd>, numeroitu luettelo <kbd>cmd-alt-o</kbd>, tarkistuslista <kbd>cmd-alt-x</kbd>, lainaus <kbd>cmd-alt-q</kbd>.

## Huomiot {#alerts}

GitHub-tyyliset huomiot ovat lainauksia, joiden ensimmäisellä rivillä on tunniste:

```markdown
> [!TIP]
> Poistu kirjoituskonetilasta painamalla Esc.
```

Tunnisteet ovat `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` ja `[!CAUTION]`. Jokainen piirretään omalla värillään.

## Taulukot {#tables}

Kirjoita otsikkorivi ja paina <kbd>enter</kbd>:

```markdown
| Nimi | Hinta |
```

Washi tekee taulukon, jossa on tämä otsikkorivi ja yksi tyhjä rivi. Voit myös lisätä taulukon painamalla <kbd>cmd-alt-t</kbd>. Sitten:

- <kbd>tab</kbd> ja <kbd>shift-tab</kbd> siirtävät solusta toiseen. <kbd>tab</kbd> viimeisessä solussa lisää rivin.
- <kbd>cmd-alt-up</kbd> ja <kbd>cmd-alt-down</kbd> lisäävät rivin ylä- tai alapuolelle.
- <kbd>cmd-alt-left</kbd> ja <kbd>cmd-alt-right</kbd> lisäävät sarakkeen vasemmalle tai oikealle.
- <kbd>cmd-alt-backspace</kbd> poistaa rivin tai sarakkeen.
- Rivin vieressä tai sarakkeen yläpuolella oleva kahva avaa valikon: lisäys, poisto ja sarakkeen tasaus.
- <kbd>cmd-enter</kbd> siirtää taulukosta sen jälkeiselle riville.

Excelistä, Numbersista tai Google Sheetsistä kopioidut solut liitetään taulukkona.

## Koodi {#code}

Kirjoita kolme gravista ja kielen nimi ja paina sitten <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Tai paina <kbd>cmd-alt-c</kbd>. Koodi väritetään kielen mukaan. Kun kohdistin on koodilohkossa, sen kulmaan ilmestyy kielen painike. Rivinumerot voi ottaa käyttöön [Asetuksissa](/docs/settings/#typing).

Pääset pois koodilohkosta painamalla <kbd>enter</kbd> sen tyhjällä viimeisellä rivillä tai alanuolta muistiinpanon lopussa.

## Kaavat {#math}

Kaavat kirjoitetaan LaTeX-syntaksilla ja piirretään KaTeXilla:

```markdown
Tekstissä: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> lisää kaavalohkon. Kemian kaavat toimivat muodossa `\ce{…}`, esimerkiksi `$\ce{H2O}$`.

## Kaaviot {#diagrams}

Mermaid-koodilohkot piirretään kaavioina:

````markdown
```mermaid
graph LR
  Idea --> Luonnos --> Valmis
```
````

Vuokaaviot, sekvenssikaaviot, Gantt-kaaviot, piirakkakaaviot ja muut Mermaidin kaaviotyypit toimivat.

## Linkit {#links}

- Valitse tekstiä ja lisää linkki painamalla <kbd>cmd-k</kbd>. Kun kohdistin on linkissä, pieni paneeli näyttää sen osoitteen; <kbd>cmd-k</kbd> avaa sen muokattavaksi.
- Seuraa linkkiä osoittamalla sitä <kbd>cmd|ctrl</kbd>-näppäin pohjassa tai viemällä kohdistin siihen ja painamalla <kbd>cmd-enter</kbd>.
- Linkit muihin muistiinpanoihin ovat suhteessa muistiinpanoon: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` avaa muistiinpanon kyseisen otsikon kohdalta. `[Ideas](ideas)` löytää tiedoston `ideas.md`.
- `[Up](#top)` siirtyy saman muistiinpanon otsikkoon.
- Linkit muihin tiedostoihin avaavat ne niiden omissa sovelluksissa.

### Wikilinkit {#wiki-links}

Kirjoita muistiinpanon nimi kaksinkertaisiin hakasulkeisiin, niin voit linkittää siihen mistä tahansa kansiossa:

```markdown
Katso [[Suunnitelma]], [[Suunnitelma#Vaihe 2]] tai [[Suunnitelma|suunnitelma]].
```

Kun kirjoitat `[[`, näet luettelon kansion muistiinpanoista. Jos sen nimistä muistiinpanoa ei ole, linkin seuraaminen luo sen. Viennissä wikilinkeistä tulee tavallisia linkkejä.

## Kuvat {#pictures}

```markdown
![Kissa näppäimistöllä](assets/cat.jpg)
```

- Pudota kuva muistiinpanoon: se kopioidaan muistiinpanon viereiseen `assets`-kansioon ja linkitetään.
- Voit myös valita kuvan kohdasta Muoto → Kuva…: se lisätään kohdistimen kohdalle ja kopioidaan `assets`-kansioon samalla tavalla.
- Osoita kuvaa, niin voit asettaa sen koon (Alkuperäinen tai 25–100 % palstasta) ja kuvauksen.
- Verkosta haetun kuvan voi tallentaa `assets`-kansioon valitsemalla **Tallenna assets-kansioon**, jolloin muistiinpano toimii ilman verkkoyhteyttä.

## Alaviitteet ja sisällysluettelo {#footnotes-and-contents}

```markdown
Washi tallentaa tavallisia tiedostoja.[^1]

[^1]: Tarkalleen ottaen Markdownia.
```

Rivi, jolla on `[TOC]`, näyttää otsikoista kootun sisällysluettelon.

## HTML {#html}

README-tiedostoissa käytetty HTML piirretään kuten GitHubissa: `<p align="center">`, `<img width="200">`, `<details>` ja `<summary>`, `<kbd>`, `<b>`, `<br>`, linkit ja taulukot. `<video>`, `<audio>` ja `<iframe>` näkyvät kortteina, jotka avautuvat osoittamalla. Muokkaa HTML-lohkon lähdekoodia osoittamalla lohkoa.

## Apua kirjoittamiseen {#typing-help}

Jokaisen näistä voi poistaa käytöstä [Asetuksissa](/docs/settings/#typing).

| Ominaisuus | Esimerkki |
|---|---|
| Sulje sulkeet ja lainausmerkit | `(` lisää `)`; `"` lisää sulkevan lainausmerkin |
| Älykäs välimerkitys | `--` muuttuu muotoon —, `...` muotoon …, `"text"` muotoon “text” |
| Emojikoodit | `:smile:` muuttuu muotoon 😄; kun kirjoitat `:sm`, näet luettelon |
| Oikeinkirjoitus | väärin kirjoitetut sanat saavat punaiset pisteet; ehdotukset saat hiiren oikealla painikkeella |

Älykäs välimerkitys ei koskaan muuta koodin sisällä olevaa tekstiä.

## Pikavalikko {#right-click-menu}

Napsauta sivua missä tahansa hiiren oikealla painikkeella, niin saat komennot, joita tarvitset kirjoittaessasi:

- väärin kirjoitetun sanan kohdalla ensin korjausehdotukset, sitten **Opi oikeinkirjoitus** ja **Ohita oikeinkirjoitus**;
- Leikkaa, Kopioi, Sijoita ja Sijoita pelkkänä tekstinä;
- **Muoto**: lihavointi, kursivointi, yliviivaus, korostus, koodi tekstissä ja linkki;
- **Kappaletyyli**: tavallinen teksti, otsikot 1–6, lainaus ja luettelot;
- **Lisää**: taulukko, kuva, koodilohko, kaavalohko ja vaakaviiva;
- **Taulukko**, kun kohdistin on taulukossa: lisää rivejä ja sarakkeita tai poista rivi tai sarake kohdistimen kohdalta.

Napsautus hiiren oikealla painikkeella ei siirrä kohdistinta: komento kohdistuu valintaan tai lisää kohdistimen kohdalle.

## Liittäminen {#pasting}

- Wordista, Google Docsista, Pagesista tai verkkosivulta kopioitu teksti liitetään siistinä Markdownina.
- <kbd>cmd-shift-v</kbd> liittää pelkkänä tekstinä ilman muotoilua.
- Kun kopioit Washista, muut sovellukset saavat muotoiltua tekstiä.
