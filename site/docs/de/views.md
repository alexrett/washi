---
title: Washi-Ansichten: Quelltext, Fokus, Schreibmaschine, Designs
description: So funktionieren Quelltextmodus, Fokusmodus, Schreibmaschinenmodus, Seitenleiste, Zoom und Statusleiste in Washi, und so erstellst du ein eigenes Farbdesign.
nav: Ansichten und Designs
h1: Ansichten und Designs
lead: Wie du eine Notiz ansehen kannst: formatiert oder roh, mit allem drumherum oder ganz ohne, hell oder dunkel.
---

## Das Fenster {#the-window}

- **Tabs** oben: einer pro geöffneter Notiz.
- **Die Seitenleiste** links mit drei Tabs: **Dateien** (<kbd>cmd-shift-1</kbd>), **Gliederung** (<kbd>cmd-shift-2</kbd>) und **Suchen** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> blendet sie ein oder aus. Zieh an ihrem Rand, um die Breite zu ändern.
- **Die Notiz** in der Mitte, in einer Spalte so breit wie die Einstellung [Spaltenbreite](/docs/settings/#text).
- **Die Statusleiste** unten: ob die Notiz gesichert ist, ihre Wörter, Zeichen, Sätze und Lesezeit sowie Schaltflächen für Quelltextmodus, Schreibmaschinenmodus, Design und Assistent.
- **Der Assistent** rechts, wenn er geöffnet ist (<kbd>cmd-shift-a</kbd>).

## Quelltextmodus {#source-mode}

<kbd>cmd-/</kbd> zeigt die Notiz als rohes Markdown, mit jedem `#`, `*` und `|` sichtbar. Drück noch einmal, um zur formatierten Ansicht zurückzukehren. Solange der Modus an ist, zeigt die Statusleiste **Quelltext**.

Der Quelltextmodus gilt pro Tab: Andere Notizen bleiben formatiert. Formatierungs-Kurzbefehle und das Menü „Format“ funktionieren nur in der formatierten Ansicht.

Dateien, die kein Markdown sind, etwa HTML, JSON oder Quellcode, öffnen sich immer im Quelltextmodus. Washi schreibt sie nie als Markdown um.

## Schreibmaschinenmodus {#typewriter-mode}

<kbd>f9</kbd> schaltet den Schreibmaschinenmodus ein und aus. Du findest ihn auch unter Darstellung → Schreibmaschinenmodus und als Schaltfläche in der Statusleiste.

Im Schreibmaschinenmodus:

- bleibt die Zeile, in der du tippst, in der Mitte des Fensters, wie bei einer Schreibmaschine;
- sind Tabs, Seitenleiste, Statusleiste und Assistent ausgeblendet, sodass nur der Text bleibt.

> **Um alles zurückzuholen, drücke erneut F9.** Auf dem Mac funktioniert auch Darstellung → Schreibmaschinenmodus in der Menüleiste. Unter Windows und Linux ist das Menü zusammen mit den Tabs ausgeblendet, daher ist F9 der Weg zurück.

## Fokusmodus {#focus-mode}

<kbd>f8</kbd> blendet alle Absätze außer dem, an dem du schreibst, ab. Drück noch einmal, um den Rest zurückzuholen. Du findest ihn auch unter Darstellung → Fokusmodus.

Fokusmodus und Schreibmaschinenmodus lassen sich kombinieren: Schalte beide ein, und du hast eine Seite mit einem hellen Absatz in der Mitte und sonst nichts.

## Zoom {#zoom}

| Aktion | Kurzbefehl |
|---|---|
| Vergrößern | <kbd>cmd-=</kbd> |
| Verkleinern | <kbd>cmd--</kbd> |
| Originalgröße | <kbd>cmd-0</kbd> |

Der Zoom ändert nur die Notiz: Tabs und Seitenleiste behalten ihre Größe. Für eine dauerhafte Änderung stelle die [Schriftgröße](/docs/settings/#text) ein.

## Hell und dunkel {#light-and-dark}

<kbd>cmd-shift-l</kbd> oder die Sonne-und-Mond-Schaltfläche in der Statusleiste wechselt zwischen hellem und dunklem Design. Ob Washi dem System folgt oder immer eines verwendet, wählst du unter Einstellungen → Design.

## Eigene Designs {#custom-themes}

Ein Design ist eine JSON-Datei im Ordner `themes` des [Datenordners](/docs/settings/#data-folder). Washi liest den Ordner, während es läuft: Sichere dort eine Datei, und ihre Designs erscheinen unter Einstellungen → Design.

Starte mit dem Beispiel aus dem Quellcode, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Eine Datei enthält eine Reihe von Designs:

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

- `mode` ist `light` oder `dark`.
- `colors` nimmt Hex-Farben; eine achtstellige Farbe wie `#C2410C33` ist teilweise transparent.
- Farben, die du weglässt, erhalten die Standardfarben des Modus.
- Die Beispieldatei listet jeden Farbnamen auf, von `title_bar.background` bis `primary.background`.

## Rechtschreibung {#spelling}

Falsch geschriebene Wörter erhalten rote Punkte. Ein Rechtsklick darauf zeigt Vorschläge, **Schreibweise lernen** und **Schreibweise ignorieren**. Ausschalten kannst du die Prüfung unter Einstellungen → [Rechtschreibung prüfen](/docs/settings/#typing).
