---
title: Lav dias fra Markdown i Washi
description: Vis en hvilken som helst note i Washi som præsentation: diasskift, layouts, temaer, billeder, kolonner og talernoter i Marp-syntaks, og eksportér dias til PDF.
nav: Dias
h1: Dias
lead: Enhver note kan vises som en præsentation. Skriv den i Markdown, tryk på en tast, og præsenter.
---

## Vis en note som dias {#play-a-note-as-slides}

Oversigt → Afspil præsentation (<kbd>cmd-alt-p</kbd>). Under præsentationen:

| Taster | Handling |
|---|---|
| <kbd>right</kbd> eller <kbd>space</kbd> | Næste dias |
| <kbd>left</kbd> | Forrige dias |
| <kbd>n</kbd> | Vis eller skjul talernoter |
| <kbd>escape</kbd> | Afslut præsentationen |

Arkiv → Eksporter → Dias (PDF) gemmer præsentationen som PDF med ét dias pr. side.

## Hvor dias begynder {#where-slides-start}

- `---` på sin egen linje starter et nyt dias.
- En note uden `---` får ét dias pr. overskrift med `#` og `##`, så en almindelig note kan vises som dias, som den er.
- Tekst, der ikke er plads til på et dias, skaleres ned.

```markdown
# Status for 4. kvartal

Salg og planer

---

## Det gik godt

- To nye markeder
- Kundeafgang nede på 2 %
```

## Start fra en skabelon {#start-from-a-template}

- Arkiv → **Ny præsentation** åbner en præsentation, der viser alle layouts. Ret teksten, og behold det, du skal bruge.
- Format → **Dias** indsætter ét layout ved markøren: Titeldias, Punktopstilling, To kolonner, Billede til venstre, Billede til højre, Afsnit eller Talernote.
- [Assistentens](/docs/assistant/) handling **Til dias** gør en note eller en markering til en præsentation.

## Direktiver {#directives}

Dias bruger syntaksen fra [Marp](https://marp.app). Indstillinger for hele præsentationen skrives i front matter øverst i noten:

```markdown
---
theme: gaia
paginate: true
footer: Status for 4. kvartal
---
```

| Direktiv | Værdier | Hvad det gør |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Præsentationens udseende |
| `paginate` | `true`, `false` | Diasnumre |
| `size` | `16:9`, `4:3` | Diasenes format |
| `header`, `footer` | enhver tekst | Tekst på hvert dias |
| `headingDivider` | `1` til `6` | Start et dias ved hver overskrift på dette niveau eller højere |
| `backgroundColor`, `color` | en CSS-farve | Farver på dias og tekst |
| `class` | `lead`, `invert`, `columns` | Et layout for diasene |

## Layouts {#layouts}

En klasse ændrer layoutet på ét dias. Skriv den i en HTML-kommentar på diaset:

```markdown
<!-- _class: lead -->
# Tak!
```

- `lead` centrerer diaset: godt til titler og afsnitsskift.
- `invert` bytter om på lyst og mørkt.
- `columns` sætter hver underoverskrift eller blok i sin egen kolonne.

`<!-- _class: … -->` med understregning gælder kun for dette dias. `<!-- class: … -->` uden understregning gælder for dette dias og alle efterfølgende.

## Billeder {#pictures}

| Du skriver | Du får |
|---|---|
| `![bg](photo.jpg)` | Billedet fylder diaset bag teksten |
| `![bg contain](photo.jpg)` | Hele billedet passer ind på diaset |
| `![bg left:40%](photo.jpg)` | Billedet fylder de venstre 40 %, teksten står til højre |
| `![bg right](photo.jpg)` | Billedet på højre halvdel |
| `![bg vertical](a.jpg)` | Flere baggrunde stablet oppefra og ned i stedet for side om side |
| `![w:300](chart.png)` | Billedet 300 pixel bredt |

## Talernoter {#speaker-notes}

Enhver anden HTML-kommentar er en talernote. Den vises ikke på diaset; tryk på <kbd>n</kbd> under præsentationen for at læse den.

```markdown
## Priser

- Gratis på alle platforme

<!-- Husk at nævne, at det er open source. -->
```

## Standarder for alle præsentationer {#defaults-for-every-deck}

Indstillinger → Dias angiver tema, mørke dias, format, skrifttype, diasnumre, sidehoved og sidefod for præsentationer, der ikke selv angiver dem. `{title}` i sidehoved eller sidefod erstattes af notens navn. Se [Indstillinger](/docs/settings/#slides).
