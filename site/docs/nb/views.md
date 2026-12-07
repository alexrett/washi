---
title: Visninger i Washi: kilde-, fokus- og skrivemaskinmodus
description: Slik virker kildemodus, fokusmodus, skrivemaskinmodus, sidepanelet, zoom og statuslinjen i Washi, og slik lager du et eget fargetema.
nav: Visninger og temaer
h1: Visninger og temaer
lead: Måter å se et notat på: formatert eller rått, med alt rundt det eller ingenting, lyst eller mørkt.
---

## Vinduet {#the-window}

- **Fanene** øverst: én for hvert åpent notat.
- **Sidepanelet** til venstre, med tre faner: **Filer** (<kbd>cmd-shift-1</kbd>), **Disposisjon** (<kbd>cmd-shift-2</kbd>) og **Søk** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> viser eller skjuler det. Dra i kanten for å endre bredden.
- **Notatet** i midten, i en spalte så bred som innstillingen [Spaltebredde](/docs/settings/#text).
- **Statuslinjen** nederst: om notatet er lagret, antall ord, tegn og setninger, lesetid, og knapper for kildemodus, skrivemaskinmodus, tema og assistenten.
- **Assistenten** til høyre, når den er åpen (<kbd>cmd-shift-a</kbd>).

## Kildemodus {#source-mode}

<kbd>cmd-/</kbd> viser notatet som rå Markdown, med alle `#`, `*` og `|` synlige. Trykk igjen for å gå tilbake til den formaterte visningen. Statuslinjen viser **kilde** så lenge modusen er på.

Kildemodus gjelder per fane: andre notater forblir formatert. Hurtigtaster for formatering og Format-menyen virker bare i den formaterte visningen.

Filer som ikke er Markdown, for eksempel HTML, JSON eller kildekode, åpnes alltid i kildemodus. Washi skriver dem aldri om til Markdown.

## Skrivemaskinmodus {#typewriter-mode}

<kbd>f9</kbd> slår skrivemaskinmodus av og på. Den finnes også under Vis → Skrivemaskinmodus og som en knapp i statuslinjen.

I skrivemaskinmodus:

- holder linjen du skriver på seg midt i vinduet, som på en skrivemaskin;
- skjules fanene, sidepanelet, statuslinjen og assistenten, så bare teksten er igjen.

> **Trykk på Esc for å få alt tilbake** (eller på F9 igjen). Du kan også klikke på den svakt synlige knappen øverst til høyre i vinduet, eller høyreklikke på siden og velge **Avslutt skrivemaskinmodus**.

## Fokusmodus {#focus-mode}

<kbd>f8</kbd> demper alle avsnitt unntatt det du skriver i. Trykk igjen for å få resten tilbake. Den finnes også under Vis → Fokusmodus.

Fokusmodus og skrivemaskinmodus virker sammen: slå på begge for en side med ett klart avsnitt i midten og ingenting annet.

## Zoom {#zoom}

| Handling | Hurtigtast |
|---|---|
| Zoom inn | <kbd>cmd-=</kbd> |
| Zoom ut | <kbd>cmd--</kbd> |
| Faktisk størrelse | <kbd>cmd-0</kbd> |

Zoom endrer bare notatet: fanene og sidepanelet beholder størrelsen. For en varig endring angir du [Tekststørrelse](/docs/settings/#text).

## Lyst og mørkt {#light-and-dark}

<kbd>cmd-shift-l</kbd>, eller sol- og måneknappen i statuslinjen, bytter mellom lyst og mørkt tema. Vil du følge systemet eller alltid bruke det ene, velger du i Innstillinger → Tema.

## Egne temaer {#custom-themes}

Et tema er en JSON-fil i mappen `themes` i [datamappen](/docs/settings/#data-folder). Washi leser mappen mens appen kjører: lagre en fil der, så vises temaene i den under Innstillinger → Tema.

Start med eksempelet i kildekoden, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). En fil inneholder et sett med temaer:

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
- `colors` tar heksadesimale farger; en åttesifret farge som `#C2410C33` er delvis gjennomsiktig.
- Farger du utelater, får standardverdiene for modusen.
- Eksempelfilen viser alle fargenavnene, fra `title_bar.background` til `primary.background`.

## Stavekontroll {#spelling}

Feilstavede ord får røde prikker. Høyreklikk på et ord for forslag, **Lær stavemåte** eller **Ignorer stavemåte**. Du slår funksjonen av under Innstillinger → [Kontroller stavemåte](/docs/settings/#typing).
