---
title: Visninger i Washi: kildetekst, fokus, skrivemaskine, temaer
description: Sådan virker kildetekst, fokustilstand, skrivemaskinetilstand, sidepanelet, zoom og statuslinjen i Washi, og sådan laver du et eget farvetema.
nav: Visninger og temaer
h1: Visninger og temaer
lead: Måder at se en note på: formateret eller rå, med alt omkring den eller slet intet, lys eller mørk.
---

## Vinduet {#the-window}

- **Faner** øverst: én for hver åben note.
- **Sidepanelet** til venstre med tre faner: **Filer** (<kbd>cmd-shift-1</kbd>), **Disposition** (<kbd>cmd-shift-2</kbd>) og **Søg** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> viser eller skjuler det. Træk i kanten for at ændre bredden.
- **Noten** i midten, i en spalte så bred som indstillingen [Spaltebredde](/docs/settings/#text).
- **Statuslinjen** nederst: om noten er gemt, antal ord, tegn og sætninger, læsetid og knapper til kildetekst, skrivemaskinetilstand, temaet og assistenten.
- **Assistenten** til højre, når den er åben (<kbd>cmd-shift-a</kbd>).

## Kildetekst {#source-mode}

<kbd>cmd-/</kbd> viser noten som rå Markdown, hvor alle `#`, `*` og `|` er synlige. Tryk igen for at vende tilbage til den formaterede visning. Statuslinjen viser **kildetekst**, mens den er slået til.

Kildetekst gælder for hver fane for sig: andre noter forbliver formaterede. Formateringsgenveje og menuen Format virker kun i den formaterede visning.

Filer, der ikke er Markdown, fx HTML, JSON eller kildekode, åbnes altid som kildetekst. Washi omskriver dem aldrig til Markdown.

## Skrivemaskinetilstand {#typewriter-mode}

<kbd>f9</kbd> slår skrivemaskinetilstand til og fra. Den findes også under Oversigt → Skrivemaskinetilstand og som en knap i statuslinjen.

I skrivemaskinetilstand:

- bliver linjen, du skriver på, i midten af vinduet som på en skrivemaskine;
- skjules fanerne, sidepanelet, statuslinjen og assistenten, så kun teksten er tilbage.

> **Tryk på Esc for at få det hele tilbage** (eller på F9 igen). Du kan også klikke på den svagt synlige knap øverst til højre i vinduet eller højreklikke på siden og vælge **Afslut skrivemaskinetilstand**.

## Fokustilstand {#focus-mode}

<kbd>f8</kbd> nedtoner alle afsnit undtagen det, du skriver i. Tryk igen for at få resten tilbage. Den findes også under Oversigt → Fokustilstand.

Fokustilstand og skrivemaskinetilstand virker sammen: slå begge til for en side med ét lyst afsnit i midten og intet andet.

## Zoom {#zoom}

| Handling | Genvej |
|---|---|
| Zoom ind | <kbd>cmd-=</kbd> |
| Zoom ud | <kbd>cmd--</kbd> |
| Faktisk størrelse | <kbd>cmd-0</kbd> |

Zoom ændrer kun noten: fanerne og sidepanelet beholder deres størrelse. Indstil [Tekststørrelse](/docs/settings/#text) for en varig ændring.

## Lyst og mørkt {#light-and-dark}

<kbd>cmd-shift-l</kbd> eller knappen med sol og måne i statuslinjen skifter mellem lyst og mørkt tema. Vælg i Indstillinger → Tema, om temaet skal følge systemet eller altid være det samme.

## Egne temaer {#custom-themes}

Et tema er en JSON-fil i mappen `themes` i [datamappen](/docs/settings/#data-folder). Washi læser mappen, mens appen kører: gem en fil der, og dens temaer vises i Indstillinger → Tema.

Tag udgangspunkt i eksemplet i kildekoden, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). En fil indeholder et sæt temaer:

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

- `mode` er `light` eller `dark`.
- `colors` tager hex-farver; en ottecifret farve som `#C2410C33` er delvist gennemsigtig.
- Farver, du udelader, får standardfarverne for tilstanden.
- Eksempelfilen viser alle farvenavne, fra `title_bar.background` til `primary.background`.

## Stavning {#spelling}

Ord med stavefejl får røde prikker. Højreklik på et for forslag, **Lær stavning** eller **Ignorer stavning**. Slå det fra under Indstillinger → [Kontroller stavning](/docs/settings/#typing).
