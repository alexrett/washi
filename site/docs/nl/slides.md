---
title: Dia’s maken van Markdown in Washi
description: Speel elke notitie in Washi af als presentatie: dia-einden, indelingen, thema’s, afbeeldingen, kolommen en sprekersnotities in Marp-syntaxis, en PDF-export.
nav: Dia’s
h1: Dia’s
lead: Elke notitie kun je als presentatie afspelen. Schrijf haar in Markdown, druk op een toets en presenteer.
---

## Een notitie als dia’s afspelen {#play-a-note-as-slides}

Weergave → Presentatie afspelen (<kbd>cmd-alt-p</kbd>). Tijdens de presentatie:

| Toetsen | Actie |
|---|---|
| <kbd>right</kbd> of <kbd>space</kbd> | Volgende dia |
| <kbd>left</kbd> | Vorige dia |
| <kbd>n</kbd> | Sprekersnotities tonen of verbergen |
| <kbd>escape</kbd> | De presentatie beëindigen |

Archief → Exporteer → Dia’s (PDF) bewaart de presentatie als PDF, één dia per pagina.

## Waar dia’s beginnen {#where-slides-start}

- `---` op een eigen regel begint een nieuwe dia.
- Een notitie zonder `---` krijgt één dia per kop `#` en `##`, zodat een gewone notitie meteen als dia’s af te spelen is.
- Tekst die niet op een dia past, wordt verkleind.

```markdown
# Evaluatie Q4

Verkoop en plannen

---

## Wat goed ging

- Twee nieuwe markten
- Klantverloop omlaag naar 2%
```

## Beginnen met een sjabloon {#start-from-a-template}

- Archief → **Nieuwe presentatie** opent een presentatie die elke indeling laat zien. Verander de tekst en houd wat je nodig hebt.
- Opmaak → **Dia** voegt één indeling in bij de cursor: Titeldia, Opsomming, Twee kolommen, Afbeelding links, Afbeelding rechts, Sectie of Sprekersnotitie.
- De actie **Naar dia’s** van de [assistent](/docs/assistant/) maakt van een notitie of een selectie een presentatie.

## Directieven {#directives}

Dia’s gebruiken de syntaxis van [Marp](https://marp.app). Instellingen voor de hele presentatie staan in de front matter bovenaan de notitie:

```markdown
---
theme: gaia
paginate: true
footer: Evaluatie Q4
---
```

| Directief | Waarden | Wat het doet |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Het uiterlijk van de presentatie |
| `paginate` | `true`, `false` | Dianummers |
| `size` | `16:9`, `4:3` | De vorm van de dia’s |
| `header`, `footer` | elke tekst | Tekst op elke dia |
| `headingDivider` | `1` tot `6` | Begint een dia bij elke kop van dit niveau of hoger |
| `backgroundColor`, `color` | een CSS-kleur | Kleuren van de dia’s en de tekst |
| `class` | `lead`, `invert`, `columns` | Een indeling voor de dia’s |

## Indelingen {#layouts}

Een klasse verandert de indeling van één dia. Zet haar in een HTML-commentaar op de dia:

```markdown
<!-- _class: lead -->
# Bedankt!
```

- `lead` centreert de dia: goed voor titels en sectie-einden.
- `invert` wisselt licht en donker om.
- `columns` zet elke subkop of elk blok in een eigen kolom.

`<!-- _class: … -->` met een liggend streepje geldt alleen voor deze dia. `<!-- class: … -->` zonder streepje geldt voor deze dia en elke dia erna.

## Afbeeldingen {#pictures}

| Je schrijft | Je krijgt |
|---|---|
| `![bg](photo.jpg)` | De afbeelding vult de dia achter de tekst |
| `![bg contain](photo.jpg)` | De hele afbeelding past op de dia |
| `![bg left:40%](photo.jpg)` | De afbeelding vult de linker 40%, de tekst staat rechts |
| `![bg right](photo.jpg)` | De afbeelding op de rechterhelft |
| `![bg vertical](a.jpg)` | Meerdere achtergronden van boven naar beneden gestapeld in plaats van naast elkaar |
| `![w:300](chart.png)` | De afbeelding 300 pixels breed |

## Sprekersnotities {#speaker-notes}

Elk ander HTML-commentaar is een sprekersnotitie. Het staat niet op de dia; druk tijdens de presentatie op <kbd>n</kbd> om het te lezen.

```markdown
## Prijs

- Gratis op elk platform

<!-- Herinner ze eraan dat het open source is. -->
```

## Standaardwaarden voor elke presentatie {#defaults-for-every-deck}

Instellingen → Dia’s bepaalt het thema, donkere dia’s, het formaat, het lettertype, dianummers, de koptekst en de voettekst voor presentaties die die niet zelf instellen. `{title}` in de koptekst of voettekst wordt vervangen door de naam van de notitie. Zie [Instellingen](/docs/settings/#slides).
