---
title: Lag lysbilder fra Markdown i Washi
description: Vis et hvilket som helst notat i Washi som lysbilder: lysbildeskift, oppsett, temaer, bilder, kolonner og foredragsnotater i Marp-syntaks, og eksport til PDF.
nav: Lysbilder
h1: Lysbilder
lead: Alle notater kan vises som en lysbildefremvisning. Skriv i Markdown, trykk på en tast og presenter.
---

## Vis et notat som lysbilder {#play-a-note-as-slides}

Vis → Spill av lysbildefremvisning (<kbd>cmd-alt-p</kbd>). Under fremvisningen:

| Taster | Handling |
|---|---|
| <kbd>right</kbd> eller <kbd>space</kbd> | Neste lysbilde |
| <kbd>left</kbd> | Forrige lysbilde |
| <kbd>n</kbd> | Vis eller skjul foredragsnotater |
| <kbd>escape</kbd> | Avslutt fremvisningen |

Arkiv → Eksporter → Lysbilder (PDF) lagrer presentasjonen som en PDF, ett lysbilde per side.

## Hvor lysbildene begynner {#where-slides-start}

- `---` på en egen linje begynner et nytt lysbilde.
- Et notat uten `---` får ett lysbilde per `#`- og `##`-overskrift, så et vanlig notat kan vises som lysbilder slik det er.
- Tekst som ikke får plass på et lysbilde, skaleres ned.

```markdown
# Gjennomgang av Q4

Salg og planer

---

## Hva som gikk bra

- To nye markeder
- Frafallet ned til 2 %
```

## Start fra en mal {#start-from-a-template}

- Arkiv → **Ny presentasjon** åpner en presentasjon som viser alle oppsettene. Endre teksten og behold det du trenger.
- Format → **Lysbilde** setter inn ett oppsett ved markøren: Tittellysbilde, Punktliste, To kolonner, Bilde til venstre, Bilde til høyre, Del eller Foredragsnotat.
- Handlingen **Til lysbilder** i [assistenten](/docs/assistant/) gjør et notat eller en markering om til en presentasjon.

## Direktiver {#directives}

Lysbildene bruker syntaksen til [Marp](https://marp.app). Innstillinger for hele presentasjonen står i front matter øverst i notatet:

```markdown
---
theme: gaia
paginate: true
footer: Gjennomgang av Q4
---
```

| Direktiv | Verdier | Hva det gjør |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Utseendet på presentasjonen |
| `paginate` | `true`, `false` | Lysbildenumre |
| `size` | `16:9`, `4:3` | Formen på lysbildene |
| `header`, `footer` | hvilken som helst tekst | Tekst på hvert lysbilde |
| `headingDivider` | `1` til `6` | Begynn et lysbilde ved hver overskrift på dette nivået eller høyere |
| `backgroundColor`, `color` | en CSS-farge | Fargene på lysbildene og teksten |
| `class` | `lead`, `invert`, `columns` | Et oppsett for lysbildene |

## Oppsett {#layouts}

En klasse endrer oppsettet på ett lysbilde. Sett den i en HTML-kommentar på lysbildet:

```markdown
<!-- _class: lead -->
# Takk!
```

- `lead` midtstiller lysbildet: fint for titler og nye deler.
- `invert` bytter om lyst og mørkt.
- `columns` setter hver underoverskrift eller blokk i sin egen kolonne.

`<!-- _class: … -->` med understrek gjelder bare dette lysbildet. `<!-- class: … -->` uten understrek gjelder dette lysbildet og alle lysbildene etter det.

## Bilder {#pictures}

| Du skriver | Du får |
|---|---|
| `![bg](photo.jpg)` | Bildet fyller lysbildet bak teksten |
| `![bg contain](photo.jpg)` | Hele bildet får plass på lysbildet |
| `![bg left:40%](photo.jpg)` | Bildet fyller de venstre 40 %, teksten står til høyre |
| `![bg right](photo.jpg)` | Bildet på høyre halvdel |
| `![bg vertical](a.jpg)` | Flere bakgrunner stablet ovenfra og ned i stedet for side om side |
| `![w:300](chart.png)` | Bildet 300 piksler bredt |

## Foredragsnotater {#speaker-notes}

Alle andre HTML-kommentarer er foredragsnotater. De vises ikke på lysbildet; trykk på <kbd>n</kbd> under fremvisningen for å lese dem.

```markdown
## Pris

- Gratis på alle plattformer

<!-- Minn dem på at det er åpen kildekode. -->
```

## Standardverdier for alle presentasjoner {#defaults-for-every-deck}

Innstillinger → Lysbilder angir tema, mørke lysbilder, format, skrift, lysbildenumre, topptekst og bunntekst for presentasjoner som ikke angir sine egne. `{title}` i toppteksten eller bunnteksten erstattes med navnet på notatet. Se [Innstillinger](/docs/settings/#slides).
