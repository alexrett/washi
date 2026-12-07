---
title: Weergaven in Washi: bron-, focus- en typemachinemodus
description: Zo werken de bronmodus, focusmodus, typemachinemodus, de navigatiekolom, zoomen en de statusbalk in Washi, en zo maak je een eigen kleurenthema.
nav: Weergaven en thema’s
h1: Weergaven en thema’s
lead: Manieren om naar een notitie te kijken: opgemaakt of ruw, met alles eromheen of met niets, licht of donker.
---

## Het venster {#the-window}

- **Tabbladen** bovenaan: één per geopende notitie.
- **De navigatiekolom** links, met drie tabbladen: **Bestanden** (<kbd>cmd-shift-1</kbd>), **Overzicht** (<kbd>cmd-shift-2</kbd>) en **Zoek** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> toont of verbergt hem. Sleep de rand om de breedte te veranderen.
- **De notitie** in het midden, in een kolom zo breed als de instelling [Kolombreedte](/docs/settings/#text).
- **De statusbalk** onderaan: of de notitie bewaard is, het aantal woorden, tekens en zinnen en de leestijd, en knoppen voor de bronmodus, de typemachinemodus, het thema en de assistent.
- **De assistent** rechts, als die open is (<kbd>cmd-shift-a</kbd>).

## Bronmodus {#source-mode}

<kbd>cmd-/</kbd> toont de notitie als ruwe Markdown, met elke `#`, `*` en `|` zichtbaar. Druk er nog eens op om terug te gaan naar de opgemaakte weergave. Zolang de bronmodus aanstaat, toont de statusbalk **bron**.

De bronmodus geldt per tabblad: andere notities blijven opgemaakt. Sneltoetsen voor opmaak en het menu Opmaak werken alleen in de opgemaakte weergave.

Bestanden die geen Markdown zijn, zoals HTML, JSON of broncode, openen altijd in de bronmodus. Washi herschrijft ze nooit als Markdown.

## Typemachinemodus {#typewriter-mode}

<kbd>f9</kbd> zet de typemachinemodus aan en uit. Je vindt hem ook in Weergave → Typemachinemodus, en als knop in de statusbalk.

In de typemachinemodus:

- blijft de regel waarop je typt in het midden van het venster, zoals op een typemachine;
- zijn de tabbladen, de navigatiekolom, de statusbalk en de assistent verborgen, zodat alleen de tekst overblijft.

> **Druk op Esc om alles terug te krijgen** (of nog eens op F9). Je kunt ook op de onopvallende knop rechtsboven in het venster klikken, of met de rechtermuisknop op de pagina klikken en **Stop typemachinemodus** kiezen.

## Focusmodus {#focus-mode}

<kbd>f8</kbd> dimt elke alinea behalve die waarin je schrijft. Druk er nog eens op om de rest terug te halen. Je vindt hem ook in Weergave → Focusmodus.

Focusmodus en typemachinemodus werken samen: zet ze allebei aan voor een pagina met één heldere alinea in het midden en verder niets.

## Zoomen {#zoom}

| Actie | Sneltoets |
|---|---|
| Zoom in | <kbd>cmd-=</kbd> |
| Zoom uit | <kbd>cmd--</kbd> |
| Ware grootte | <kbd>cmd-0</kbd> |

Zoomen verandert alleen de notitie: de tabbladen en de navigatiekolom houden hun grootte. Voor een blijvende verandering stel je de [Tekstgrootte](/docs/settings/#text) in.

## Licht en donker {#light-and-dark}

<kbd>cmd-shift-l</kbd>, of de knop met de zon en de maan in de statusbalk, wisselt tussen het lichte en het donkere thema. Om het systeem te volgen of altijd één thema te gebruiken, kies je in Instellingen → Thema.

## Eigen thema’s {#custom-themes}

Een thema is een JSON-bestand in de map `themes` van de [gegevensmap](/docs/settings/#data-folder). Washi leest de map terwijl het draait: bewaar er een bestand in en de thema’s ervan verschijnen in Instellingen → Thema.

Begin met het voorbeeld in de broncode, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Een bestand bevat een reeks thema’s:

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

- `mode` is `light` of `dark`.
- `colors` neemt hexadecimale kleuren; een kleur van acht cijfers zoals `#C2410C33` is gedeeltelijk doorzichtig.
- Kleuren die je weglaat, krijgen de standaardkleuren van de modus.
- Het voorbeeldbestand noemt elke kleurnaam, van `title_bar.background` tot `primary.background`.

## Spelling {#spelling}

Verkeerd gespelde woorden krijgen rode puntjes. Klik met de rechtermuisknop op een woord voor suggesties, **Leer spelling** of **Negeer spelling**. Om dit uit te zetten, gebruik je Instellingen → [Controleer spelling](/docs/settings/#typing).
