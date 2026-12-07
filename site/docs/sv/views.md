---
title: Vyer i Washi: källkods-, fokus- och skrivmaskinsläge, teman
description: Så fungerar källkodsläge, fokusläge, skrivmaskinsläge, sidofältet, zoom och statusfältet i Washi, och så gör du ett eget färgtema.
nav: Vyer och teman
h1: Vyer och teman
lead: Olika sätt att se en anteckning: formaterad eller rå, med allt runt omkring eller inget alls, ljus eller mörk.
---

## Fönstret {#the-window}

- **Flikar** längst upp: en för varje öppen anteckning.
- **Sidofältet** till vänster, med tre flikar: **Filer** (<kbd>cmd-shift-1</kbd>), **Disposition** (<kbd>cmd-shift-2</kbd>) och **Sök** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> visar eller döljer det. Dra i kanten för att ändra bredden.
- **Anteckningen** i mitten, i en spalt som är lika bred som inställningen [Spaltbredd](/docs/settings/#text).
- **Statusfältet** längst ned: om anteckningen är sparad, antal ord, tecken och meningar, lästid, och knappar för källkodsläge, skrivmaskinsläge, tema och assistenten.
- **Assistenten** till höger, när den är öppen (<kbd>cmd-shift-a</kbd>).

## Källkodsläge {#source-mode}

<kbd>cmd-/</kbd> visar anteckningen som rå Markdown, där varje `#`, `*` och `|` syns. Tryck igen för att gå tillbaka till den formaterade vyn. Statusfältet visar **källkod** medan läget är på.

Källkodsläget gäller per flik: andra anteckningar förblir formaterade. Kortkommandon för formatering och menyn Format fungerar bara i den formaterade vyn.

Filer som inte är Markdown, till exempel HTML, JSON eller källkod, öppnas alltid i källkodsläge. Washi skriver aldrig om dem som Markdown.

## Skrivmaskinsläge {#typewriter-mode}

<kbd>f9</kbd> slår på och av skrivmaskinsläget. Det finns också under Innehåll → Skrivmaskinsläge och som en knapp i statusfältet.

I skrivmaskinsläget:

- stannar raden du skriver på mitt i fönstret, som på en skrivmaskin;
- döljs flikarna, sidofältet, statusfältet och assistenten, så att bara texten är kvar.

> **Tryck på Esc för att få tillbaka allt** (eller på F9 igen). Du kan också klicka på den svagt synliga knappen uppe till höger i fönstret, eller högerklicka på sidan och välja **Avsluta skrivmaskinsläge**.

## Fokusläge {#focus-mode}

<kbd>f8</kbd> tonar ned alla stycken utom det du skriver i. Tryck igen för att få tillbaka resten. Det finns också under Innehåll → Fokusläge.

Fokusläge och skrivmaskinsläge fungerar tillsammans: slå på båda för en sida med ett enda ljust stycke i mitten och inget annat.

## Zoom {#zoom}

| Åtgärd | Kortkommando |
|---|---|
| Zooma in | <kbd>cmd-=</kbd> |
| Zooma ut | <kbd>cmd--</kbd> |
| Verklig storlek | <kbd>cmd-0</kbd> |

Zoomen ändrar bara anteckningen: flikarna och sidofältet behåller sin storlek. För en bestående ändring ställer du in [Textstorlek](/docs/settings/#text).

## Ljust och mörkt {#light-and-dark}

<kbd>cmd-shift-l</kbd>, eller knappen med sol och måne i statusfältet, växlar mellan ljust och mörkt tema. Om du vill följa systemet, eller alltid använda ett av dem, väljer du i Inställningar → Tema.

## Egna teman {#custom-themes}

Ett tema är en JSON-fil i mappen `themes` i [datamappen](/docs/settings/#data-folder). Washi läser mappen medan appen körs: spara en fil där så visas dess teman i Inställningar → Tema.

Utgå från exemplet i källkoden, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). En fil innehåller en uppsättning teman:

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

- `mode` är `light` eller `dark`.
- `colors` tar hexadecimala färger; en åttasiffrig färg som `#C2410C33` är delvis genomskinlig.
- Färger som du utelämnar får standardfärgerna för läget.
- Exempelfilen listar alla färgnamn, från `title_bar.background` till `primary.background`.

## Stavning {#spelling}

Felstavade ord får röda prickar. Högerklicka på ett ord för förslag, **Lär in stavning** eller **Ignorera stavning**. Du stänger av funktionen under Inställningar → [Kontrollera stavning](/docs/settings/#typing).
