---
title: Skriv Markdown i Washi: syntaks med eksempler
description: Hvad du skriver i Washi for overskrifter, lister, opgaver, tabeller, kode, matematik, diagrammer, links, wikilinks, billeder, fodnoter og infobokse.
nav: Skriv i Markdown
h1: Skriv i Markdown
lead: Skriv Markdown, så formaterer Washi det undervejs. Filen beholder Markdown, så alle andre apps kan læse den.
---

## Sådan virker det {#how-it-works}

Washi har ingen separat eksempelvisning. Når du skriver `## ` i starten af en linje, bliver linjen straks til en overskrift. Når du lukker `**bold**`, forsvinder stjernerne, og ordet bliver fedt. Et enkelt <kbd>cmd-z</kbd> henter den bogstavelige tekst tilbage, hvis du ville have stjernerne.

Du kan også formatere med genveje og menuen Format uden at skrive Markdown. Tryk på <kbd>cmd-/</kbd> for [kildetekst](/docs/views/#source-mode), hvis du vil se og redigere den rå Markdown.

## Tekst {#text}

| Du skriver | Du får | Eller tryk |
|---|---|---|
| `**bold**` | **fed** | <kbd>cmd-b</kbd> |
| `*italic*` | *kursiv* | <kbd>cmd-i</kbd> |
| `~~struck~~` | gennemstreget | <kbd>cmd-shift-x</kbd> |
| en backtick på hver side | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | fremhævet | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (hævet skrift) | |
| `H~2~O` | H₂O (sænket skrift, når det er slået til i Indstillinger) | |
| `[Washi](https://washi.malikov.tech)` | et link | <kbd>cmd-k</kbd> |

Når der er markeret tekst, omgiver `*`, `` ` `` eller `~` markeringen med det tegn. Parenteser og anførselstegn omgiver også en markering.

<kbd>shift-enter</kbd> starter en ny linje i samme afsnit.

## Overskrifter {#headings}

Skriv et til seks `#` og et mellemrum i starten af en linje:

```markdown
# Overskrift 1
## Overskrift 2
### Overskrift 3
```

Eller tryk på <kbd>cmd-1</kbd> til <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> gør en overskrift til almindelig tekst igen. Overskrifter vises i sidepanelets Disposition (<kbd>cmd-shift-2</kbd>); klik på en for at hoppe dertil.

## Lister og opgaver {#lists-and-tasks}

| Du skriver i starten af en linje | Du får |
|---|---|
| `- ` eller `* ` eller `+ ` | en punktopstilling |
| `1. ` | en nummereret liste |
| `[ ] ` eller `- [ ] ` | en opgave, der ikke er afkrydset |
| `[x] ` | en afkrydset opgave |
| `> ` | et citat |
| `---` og <kbd>enter</kbd> | en vandret linje |

- <kbd>tab</kbd> rykker et listepunkt ind, <kbd>shift-tab</kbd> rykker det ud igen.
- <kbd>enter</kbd> på et tomt punkt afslutter listen.
- Klik på et afkrydsningsfelt for at sætte et flueben.
- Genveje i menuen Format: punktopstilling <kbd>cmd-alt-u</kbd>, nummereret liste <kbd>cmd-alt-o</kbd>, tjekliste <kbd>cmd-alt-x</kbd>, citat <kbd>cmd-alt-q</kbd>.

## Infobokse {#alerts}

Infobokse som på GitHub er citater med en etiket i første linje:

```markdown
> [!TIP]
> Tryk på Esc for at forlade skrivemaskinetilstand.
```

Etiketterne er `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` og `[!CAUTION]`. Hver vises i sin egen farve.

## Tabeller {#tables}

Skriv en overskriftsrække, og tryk på <kbd>enter</kbd>:

```markdown
| Navn | Pris |
```

Washi laver en tabel med den overskrift og en tom række. Du kan også indsætte en med <kbd>cmd-alt-t</kbd>. Derefter:

- <kbd>tab</kbd> og <kbd>shift-tab</kbd> flytter mellem celler. <kbd>tab</kbd> i den sidste celle tilføjer en række.
- <kbd>cmd-alt-up</kbd> og <kbd>cmd-alt-down</kbd> indsætter en række ovenfor eller nedenfor.
- <kbd>cmd-alt-left</kbd> og <kbd>cmd-alt-right</kbd> indsætter en kolonne til venstre eller højre.
- <kbd>cmd-alt-backspace</kbd> sletter rækken eller kolonnen.
- Håndtaget ved siden af en række eller over en kolonne åbner en menu: indsæt, slet og kolonnejustering.
- <kbd>cmd-enter</kbd> forlader tabellen og går til linjen efter den.

Celler kopieret fra Excel, Numbers eller Google Sheets indsættes som en tabel.

## Kode {#code}

Skriv tre backticks og sproget, og tryk så på <kbd>enter</kbd>:

````markdown
```python
print("hej")
```
````

Eller tryk på <kbd>cmd-alt-c</kbd>. Koden farves efter sproget. Når markøren står i en kodeblok, vises en sprogknap i hjørnet. Linjenumre kan slås til i [Indstillinger](/docs/settings/#typing).

For at forlade en kodeblok skal du trykke på <kbd>enter</kbd> på dens tomme sidste linje eller på pil ned i slutningen af en note.

## Matematik {#math}

Formler bruger LaTeX-syntaks og tegnes med KaTeX:

```markdown
I teksten: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> indsætter en formelblok. Kemi virker med `\ce{…}`, for eksempel `$\ce{H2O}$`.

## Diagrammer {#diagrams}

Mermaid-kodeblokke tegnes som diagrammer:

````markdown
```mermaid
graph LR
  Idé --> Udkast --> Færdig
```
````

Rutediagrammer, sekvensdiagrammer, Gantt-diagrammer, cirkeldiagrammer og de andre Mermaid-typer virker.

## Links {#links}

- Markér tekst, og tryk på <kbd>cmd-k</kbd> for at tilføje et link. Når markøren står i et link, viser et lille panel adressen; <kbd>cmd-k</kbd> åbner det til redigering.
- <kbd>cmd|ctrl</kbd>-klik på et link, eller sæt markøren i det og tryk på <kbd>cmd-enter</kbd>, for at følge det.
- Links til andre noter er relative til noten: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` åbner noten ved den overskrift. `[Ideas](ideas)` finder `ideas.md`.
- `[Up](#top)` hopper til en overskrift i samme note.
- Links til andre filer åbner dem i deres egne apps.

### Wikilinks {#wiki-links}

Skriv en notes navn i dobbelte kantede parenteser for at linke til den hvor som helst i mappen:

```markdown
Se [[Plan]], [[Plan#Trin 2]] eller [[Plan|planen]].
```

Når du skriver `[[`, vises noterne i mappen. Hvis ingen note har det navn, oprettes den, når du følger linket. Ved eksport bliver wikilinks til almindelige links.

## Billeder {#pictures}

```markdown
![En kat på tastaturet](assets/cat.jpg)
```

- Slip et billede på en note: det kopieres til en `assets`-mappe ved siden af noten, og der indsættes et link.
- Eller vælg Format → Billede… for at vælge et: det indsættes ved markøren og kopieres til `assets` på samme måde.
- Klik på et billede for at vælge størrelsen (Original eller 25 til 100 % af spalten) og beskrivelsen.
- Et billede fra nettet kan gemmes i `assets` med **Gem i assets**, så noten virker offline.

## Fodnoter og indholdsfortegnelse {#footnotes-and-contents}

```markdown
Washi gemmer almindelige filer.[^1]

[^1]: Markdown, for at være præcis.
```

En linje med `[TOC]` viser en indholdsfortegnelse bygget ud fra overskrifterne.

## HTML {#html}

Den HTML, som README-filer bruger, vises som på GitHub: `<p align="center">`, `<img width="200">`, `<details>` og `<summary>`, `<kbd>`, `<b>`, `<br>`, links og tabeller. `<video>`, `<audio>` og `<iframe>` vises som kort, der åbnes ved klik. Klik på en HTML-blok for at redigere kildeteksten.

## Hjælp til at skrive {#typing-help}

Hver af disse kan slås fra i [Indstillinger](/docs/settings/#typing).

| Funktion | Eksempel |
|---|---|
| Luk parenteser og anførselstegn | `(` tilføjer `)`; `"` tilføjer det afsluttende anførselstegn |
| Smart tegnsætning | `--` bliver til —, `...` bliver til …, `"text"` bliver til „text“ |
| Emoji-koder | `:smile:` bliver til 😄; når du skriver `:sm`, vises en liste |
| Stavning | ord med stavefejl får røde prikker; højreklik for forslag |

Smart tegnsætning ændrer aldrig tekst i kode.

## Højreklikmenu {#right-click-menu}

Højreklik et vilkårligt sted på siden for at få de kommandoer, du har brug for, mens du skriver:

- på et ord med stavefejl først staveforslag, derefter **Lær stavning** og **Ignorer stavning**;
- Klip, Kopier, Indsæt og Indsæt som almindelig tekst;
- **Format**: fed, kursiv, gennemstreget, fremhævning, kode i tekst og link;
- **Afsnitsformat**: normal tekst, overskrifter 1 til 6, citat og lister;
- **Indsæt**: tabel, billede, kodeblok, formelblok og vandret linje;
- **Tabel**, inde i en tabel: tilføj rækker og kolonner, eller slet den række eller kolonne, markøren står i.

Et højreklik flytter ikke markøren: kommandoen virker på markeringen eller indsætter ved markøren.

## Indsætning {#pasting}

- Tekst kopieret fra Word, Google Docs, Pages eller en webside indsættes som ren Markdown.
- <kbd>cmd-shift-v</kbd> indsætter som almindelig tekst uden formatering.
- Når du kopierer fra Washi, får andre apps formateret tekst.
