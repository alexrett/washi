---
title: Gör bildspel av Markdown i Washi
description: Spela upp en anteckning i Washi som bildspel: bildbrytningar, layouter, teman, bilder, kolumner och talaranteckningar i Marp-syntax, och export till PDF.
nav: Bildspel
h1: Bildspel
lead: Vilken anteckning som helst kan spelas upp som bildspel. Skriv i Markdown, tryck på en tangent och presentera.
---

## Spela upp en anteckning som bildspel {#play-a-note-as-slides}

Innehåll → Spela upp bildspel (<kbd>cmd-alt-p</kbd>). Under visningen:

| Tangenter | Åtgärd |
|---|---|
| <kbd>right</kbd> eller <kbd>space</kbd> | Nästa bild |
| <kbd>left</kbd> | Föregående bild |
| <kbd>n</kbd> | Visa eller dölj talaranteckningar |
| <kbd>escape</kbd> | Avsluta visningen |

Arkiv → Exportera → Bilder (PDF) sparar presentationen som PDF, en bild per sida.

## Var bilderna börjar {#where-slides-start}

- `---` på en egen rad börjar en ny bild.
- En anteckning utan `---` får en bild per rubrik med `#` och `##`, så en vanlig anteckning kan spelas upp som bildspel som den är.
- Text som inte får plats på en bild skalas ned.

```markdown
# Kvartal 4 i korthet

Försäljning och planer

---

## Det här gick bra

- Två nya marknader
- Kundbortfallet ned till 2 %
```

## Utgå från en mall {#start-from-a-template}

- Arkiv → **Ny presentation** öppnar en presentation som visar alla layouter. Ändra texten och behåll det du behöver.
- Format → **Bild** infogar en layout vid markören: Titelbild, Punktlista, Två kolumner, Bild till vänster, Bild till höger, Avsnitt eller Talaranteckning.
- [Assistentens](/docs/assistant/) åtgärd **Till bilder** gör om en anteckning eller en markering till en presentation.

## Direktiv {#directives}

Bildspelen använder syntaxen från [Marp](https://marp.app). Inställningar för hela presentationen skrivs i front matter högst upp i anteckningen:

```markdown
---
theme: gaia
paginate: true
footer: Kvartal 4 i korthet
---
```

| Direktiv | Värden | Vad det gör |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Presentationens utseende |
| `paginate` | `true`, `false` | Bildnummer |
| `size` | `16:9`, `4:3` | Bildernas format |
| `header`, `footer` | valfri text | Text på varje bild |
| `headingDivider` | `1` till `6` | Börjar en bild vid varje rubrik på den här nivån eller högre |
| `backgroundColor`, `color` | en CSS-färg | Färgen på bilderna och texten |
| `class` | `lead`, `invert`, `columns` | En layout för bilderna |

## Layouter {#layouts}

En klass ändrar layouten för en bild. Skriv den i en HTML-kommentar på bilden:

```markdown
<!-- _class: lead -->
# Tack!
```

- `lead` centrerar bilden: bra för titlar och avsnittsbrytningar.
- `invert` byter plats på ljust och mörkt.
- `columns` lägger varje underrubrik eller block i en egen kolumn.

`<!-- _class: … -->` med understreck gäller bara den här bilden. `<!-- class: … -->` utan understreck gäller den här bilden och alla bilder efter den.

## Bilder i bildspel {#pictures}

| Du skriver | Du får |
|---|---|
| `![bg](photo.jpg)` | Bilden täcker hela ytan bakom texten |
| `![bg contain](photo.jpg)` | Hela bilden ryms på ytan |
| `![bg left:40%](photo.jpg)` | Bilden fyller vänstra 40 %, texten står till höger |
| `![bg right](photo.jpg)` | Bilden på högra halvan |
| `![bg vertical](a.jpg)` | Flera bakgrunder staplade uppifrån och ned i stället för sida vid sida |
| `![w:300](chart.png)` | Bilden blir 300 pixlar bred |

## Talaranteckningar {#speaker-notes}

Alla andra HTML-kommentarer är talaranteckningar. De visas inte på bilden; tryck på <kbd>n</kbd> under visningen för att läsa dem.

```markdown
## Priser

- Gratis på alla plattformar

<!-- Påminn dem om att det är öppen källkod. -->
```

## Standardvärden för alla presentationer {#defaults-for-every-deck}

Inställningar → Bilder anger tema, mörka bilder, format, typsnitt, bildnummer, sidhuvud och sidfot för presentationer som inte anger egna. `{title}` i sidhuvudet eller sidfoten ersätts med anteckningens namn. Se [Inställningar](/docs/settings/#slides).
