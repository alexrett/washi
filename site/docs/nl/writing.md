---
title: Markdown schrijven in Washi: syntaxis met voorbeelden
description: Wat je in Washi typt voor koppen, lijsten, taken, tabellen, code, formules, diagrammen, links, wikilinks, afbeeldingen, voetnoten en meldingen, met voorbeelden.
nav: Schrijven in Markdown
h1: Schrijven in Markdown
lead: Typ Markdown en Washi maakt het meteen op. Het bestand houdt de Markdown, zodat elke andere app het kan lezen.
---

## Hoe het werkt {#how-it-works}

Washi heeft geen apart voorbeeldvenster. Typ je `## ` aan het begin van een regel, dan wordt de regel meteen een kop. Sluit je `**bold**`, dan verdwijnen de sterretjes en wordt het woord vet. Eén keer <kbd>cmd-z</kbd> brengt de letterlijke tekst terug als je de sterretjes wilde houden.

Je kunt ook opmaken met sneltoetsen en het menu Opmaak, zonder Markdown te typen. Om de ruwe Markdown te zien en te bewerken, druk je op <kbd>cmd-/</kbd> voor de [bronmodus](/docs/views/#source-mode).

## Tekst {#text}

| Je typt | Je krijgt | Of druk op |
|---|---|---|
| `**bold**` | **bold** | <kbd>cmd-b</kbd> |
| `*italic*` | *italic* | <kbd>cmd-i</kbd> |
| `~~struck~~` | doorgehaald | <kbd>cmd-shift-x</kbd> |
| een backtick aan elke kant | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | gemarkeerd | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (superscript) | |
| `H~2~O` | H₂O (subscript, als dat aanstaat in Instellingen) | |
| `[Washi](https://washi.malikov.tech)` | een link | <kbd>cmd-k</kbd> |

Typ je `*`, `` ` `` of `~` terwijl er tekst geselecteerd is, dan wordt de selectie met dat teken omsloten. Haakjes en aanhalingstekens omsluiten een selectie ook.

<kbd>shift-enter</kbd> begint een nieuwe regel binnen dezelfde alinea.

## Koppen {#headings}

Typ aan het begin van een regel één tot zes `#` en een spatie:

```markdown
# Kop 1
## Kop 2
### Kop 3
```

Of druk op <kbd>cmd-1</kbd> tot en met <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> maakt van een kop weer gewone tekst. Koppen staan in het Overzicht van de navigatiekolom (<kbd>cmd-shift-2</kbd>); klik op een kop om erheen te gaan.

## Lijsten en taken {#lists-and-tasks}

| Je typt aan het begin van een regel | Je krijgt |
|---|---|
| `- ` of `* ` of `+ ` | een lijst met opsommingstekens |
| `1. ` | een genummerde lijst |
| `[ ] ` of `- [ ] ` | een open taak |
| `[x] ` | een afgevinkte taak |
| `> ` | een citaat |
| `---` en <kbd>enter</kbd> | een horizontale lijn |

- <kbd>tab</kbd> laat een lijstitem inspringen, <kbd>shift-tab</kbd> haalt het weer terug.
- <kbd>enter</kbd> op een leeg item beëindigt de lijst.
- Klik op een selectievakje om het af te vinken.
- Sneltoetsen uit het menu Opmaak: lijst met opsommingstekens <kbd>cmd-alt-u</kbd>, genummerde lijst <kbd>cmd-alt-o</kbd>, takenlijst <kbd>cmd-alt-x</kbd>, citaat <kbd>cmd-alt-q</kbd>.

## Meldingen {#alerts}

Meldingen in GitHub-stijl zijn citaten met een label op de eerste regel:

```markdown
> [!TIP]
> Druk op Esc om de typemachinemodus te verlaten.
```

De labels zijn `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` en `[!CAUTION]`. Elk krijgt een eigen kleur.

## Tabellen {#tables}

Typ een koprij en druk op <kbd>enter</kbd>:

```markdown
| Naam | Prijs |
```

Washi maakt een tabel met die koprij en een lege rij. Of voeg er een in met <kbd>cmd-alt-t</kbd>. Daarna:

- <kbd>tab</kbd> en <kbd>shift-tab</kbd> gaan van cel naar cel. <kbd>tab</kbd> in de laatste cel voegt een rij toe.
- <kbd>cmd-alt-up</kbd> en <kbd>cmd-alt-down</kbd> voegen een rij erboven of eronder in.
- <kbd>cmd-alt-left</kbd> en <kbd>cmd-alt-right</kbd> voegen een kolom links of rechts in.
- <kbd>cmd-alt-backspace</kbd> verwijdert de rij of kolom.
- De greep naast een rij of boven een kolom opent een menu: invoegen, verwijderen en uitlijning van de kolom.
- <kbd>cmd-enter</kbd> verlaat de tabel en gaat naar de regel erna.

Cellen die je kopieert uit Excel, Numbers of Google Sheets worden als tabel geplakt.

## Code {#code}

Typ drie backticks en de taal, en dan <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Of druk op <kbd>cmd-alt-c</kbd>. De code krijgt kleuren voor de taal. Staat de cursor in een codeblok, dan verschijnt in de hoek een knop voor de taal. Regelnummers zet je aan in [Instellingen](/docs/settings/#typing).

Om een codeblok te verlaten, druk je op <kbd>enter</kbd> op de lege laatste regel, of op de pijl omlaag aan het eind van een notitie.

## Formules {#math}

Formules gebruiken de syntaxis van LaTeX en worden getekend met KaTeX:

```markdown
In de tekst: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> voegt een wiskundeblok in. Scheikunde werkt met `\ce{…}`, bijvoorbeeld `$\ce{H2O}$`.

## Diagrammen {#diagrams}

Mermaid-codeblokken worden als diagram getekend:

````markdown
```mermaid
graph LR
  Idee --> Concept --> Klaar
```
````

Stroomdiagrammen, sequentiediagrammen, Gantt-diagrammen, cirkeldiagrammen en de andere Mermaid-typen werken.

## Links {#links}

- Selecteer tekst en druk op <kbd>cmd-k</kbd> om een link toe te voegen. Staat de cursor in een link, dan toont een klein paneel het adres; <kbd>cmd-k</kbd> opent het om te bewerken.
- <kbd>cmd|ctrl</kbd>-klik op een link, of zet de cursor erin en druk op <kbd>cmd-enter</kbd>, om hem te volgen.
- Links naar andere notities zijn relatief ten opzichte van de notitie: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` opent de notitie bij die kop. `[Ideas](ideas)` vindt `ideas.md`.
- `[Up](#top)` springt naar een kop in dezelfde notitie.
- Links naar andere bestanden openen die in hun eigen apps.

### Wikilinks {#wiki-links}

Zet de naam van een notitie tussen dubbele vierkante haken om ernaar te linken, waar in de map ze ook staat:

```markdown
Zie [[Plan]], [[Plan#Stap 2]] of [[Plan|het plan]].
```

Als je `[[` typt, verschijnt een lijst met de notities in de map. Bestaat er geen notitie met die naam, dan maakt het volgen van de link haar aan. Bij exporteren worden wikilinks gewone links.

## Afbeeldingen {#pictures}

```markdown
![Een kat op het toetsenbord](assets/cat.jpg)
```

- Sleep een afbeelding naar een notitie: ze wordt gekopieerd naar een map `assets` naast de notitie en gelinkt.
- Of gebruik Opmaak → Afbeelding… om er een te kiezen: ze komt op de plek van de cursor en wordt op dezelfde manier naar `assets` gekopieerd.
- Klik op een afbeelding om de grootte in te stellen (Origineel, of 25 tot 100% van de kolom) en de beschrijving.
- Een afbeelding van het web kun je met **Bewaar in assets** in `assets` opslaan, zodat de notitie ook offline werkt.

## Voetnoten en inhoudsopgave {#footnotes-and-contents}

```markdown
Washi bewaart gewone bestanden.[^1]

[^1]: Markdown, om precies te zijn.
```

Een regel met `[TOC]` toont een inhoudsopgave die uit de koppen wordt opgebouwd.

## HTML {#html}

De HTML die README-bestanden gebruiken, wordt weergegeven zoals op GitHub: `<p align="center">`, `<img width="200">`, `<details>` en `<summary>`, `<kbd>`, `<b>`, `<br>`, links en tabellen. `<video>`, `<audio>` en `<iframe>` verschijnen als kaarten die openen als je erop klikt. Klik op een HTML-blok om de bron te bewerken.

## Hulp bij typen {#typing-help}

Elk van deze functies kun je uitzetten in [Instellingen](/docs/settings/#typing).

| Functie | Voorbeeld |
|---|---|
| Haakjes en aanhalingstekens sluiten | `(` voegt `)` toe; `"` voegt het sluitende aanhalingsteken toe |
| Slimme interpunctie | `--` wordt —, `...` wordt …, `"text"` wordt “text” |
| Emoji-codes | `:smile:` wordt 😄; als je `:sm` typt, verschijnt een lijst |
| Spelling | verkeerd gespelde woorden krijgen rode puntjes; klik met de rechtermuisknop voor suggesties |

Slimme interpunctie verandert nooit tekst in code.

## Contextmenu {#right-click-menu}

Klik met de rechtermuisknop ergens op de pagina voor de opdrachten die je tijdens het schrijven nodig hebt:

- op een verkeerd gespeld woord eerst spellingsuggesties, dan **Leer spelling** en **Negeer spelling**;
- Knip, Kopieer, Plak en Plak als platte tekst;
- **Opmaak**: vet, cursief, doorgehaald, gemarkeerd, inline code en link;
- **Alineastijl**: normale tekst, koppen 1 tot en met 6, citaat en lijsten;
- **Voeg in**: tabel, afbeelding, codeblok, wiskundeblok en horizontale lijn;
- **Tabel**, in een tabel: rijen en kolommen toevoegen, of de rij of kolom bij de cursor verwijderen.

Een rechterklik verplaatst de cursor niet: de opdracht werkt op de selectie, of voegt in bij de cursor.

## Plakken {#pasting}

- Tekst uit Word, Google Docs, Pages of een webpagina wordt als nette Markdown geplakt.
- <kbd>cmd-shift-v</kbd> plakt als platte tekst, zonder opmaak.
- Kopieer je uit Washi, dan krijgen andere apps opgemaakte tekst.
