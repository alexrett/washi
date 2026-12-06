---
title: Washi-Einstellungen: jede Option mit Beispielen erklärt
description: Jede Einstellung in Washi, ihr Standard und ihre Wirkung: Design, Schriften, Schriftgröße, Spaltenbreite, Eingabehilfen, Folien, Assistent und Dateien.
nav: Einstellungen
h1: Einstellungen
lead: Jede Option in den Einstellungen von Washi, ihr Wert zu Beginn und was sie ändert.
---

Öffne die Einstellungen mit <kbd>cmd-,</kbd>, über das Washi-Menü auf dem Mac oder über das ☰-Menü unter Windows und Linux. Änderungen gelten sofort; es gibt keine Schaltfläche zum Sichern. Die Einstellungen haben zwei Seiten: **Allgemein**, hier beschrieben, und **Kurzbefehle**, beschrieben unter [Kurzbefehle](/docs/shortcuts/#change-a-shortcut).

## Erscheinungsbild {#appearance}

| Einstellung | Standard | Was sie bewirkt |
|---|---|---|
| Design | System | **System** folgt dem hellen oder dunklen Modus deines Computers. **Hell** und **Dunkel** legen eines fest. Eigene Designs aus dem Ordner „themes“ erscheinen hier ebenfalls. |
| Sprache | System | Die Sprache von Menüs und Meldungen. Washi spricht 34 Sprachen. |

<kbd>cmd-shift-l</kbd> wechselt jederzeit zwischen hell und dunkel. Wie du ein eigenes Design erstellst, steht unter [Eigene Designs](/docs/views/#custom-themes).

## Text {#text}

| Einstellung | Standard | Was sie bewirkt |
|---|---|---|
| Textschrift | System | Die Schrift für den Text der Notiz. Jede auf dem Computer installierte Schrift. |
| Codeschrift | System (feste Breite) | Die Schrift für Codeblöcke, Inline-Code und den Quelltextmodus. |
| Schriftgröße | 16 | Die Textgröße in Punkt bei 100 % Zoom, von 10 bis 32. |
| Spaltenbreite | 48 | Die Breite der Textspalte in em, von 30 bis 120. Ein em fasst etwa zwei Zeichen, also passen bei 48 etwa 96 Zeichen in eine Zeile. |

Beispiel: Mit Schriftgröße 18 und Spaltenbreite 40 ist der Text größer und die Zeilen sind kürzer, was sich auf einem großen Bildschirm leichter liest. Der Zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) ändert die Größe der Notiz vorübergehend, ohne diese Einstellungen zu ändern.

## Eingabe {#typing}

| Einstellung | Standard | Was sie bewirkt | Beispiel |
|---|---|---|---|
| Zeilennummern in Codeblöcken | Aus | Nummeriert die Zeilen jedes Codeblocks. | |
| Hochgestellt ^x^ | An | Text zwischen Zirkumflexen wird hochgestellt dargestellt. Exporte schreiben ihn als `<sup>`. | `x^2^` → x² |
| Tiefgestellt ~x~ | Aus | Text zwischen einzelnen Tilden wird tiefgestellt dargestellt. Anfangs aus, weil GitHub ein einzelnes `~` als Durchstreichung liest. | `H~2~O` → H₂O |
| Klammern und Anführungszeichen schließen | An | Tippst du eine öffnende Klammer oder ein Anführungszeichen, wird das schließende ergänzt. Ist Text ausgewählt, wird er umschlossen, und `*`, `` ` `` und `~` formatieren ihn. | `(` → `()` |
| Intelligente Interpunktion | An | Macht aus Schreibmaschinenzeichen typografische Zeichen. Nie in Code. | `--` → —, `...` → …, `it's` → it’s |
| Anführungszeichen | Nach Sprache | Die Anführungszeichen, die die intelligente Interpunktion setzt. | siehe unten |
| Emoji-Kurzcodes | An | Macht aus einem Code zwischen Doppelpunkten ein Emoji und zeigt beim Tippen eine Liste. | `:tada:` → 🎉 |
| Rechtschreibung prüfen | An | Unterstreicht falsch geschriebene Wörter mit roten Punkten. Ein Rechtsklick zeigt Vorschläge, **Schreibweise lernen** und **Schreibweise ignorieren**. | |

### Anführungszeichen {#quotes}

| Auswahl | Aus `"quote"` wird |
|---|---|
| Nach Sprache | die Zeichen der Sprache von Washi, nach der Liste unten |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Gerade | "quote", unverändert |

**Nach Sprache** richtet sich nach der Sprache der Menüs von Washi (Einstellungen → Sprache), nicht nach der Sprache der Notiz. Russisch, Ukrainisch, Französisch, Spanisch, Italienisch, Portugiesisch, Katalanisch, Griechisch, Norwegisch, Arabisch, Persisch und Vietnamesisch erhalten « ». Deutsch, Tschechisch, Slowakisch, Polnisch, Rumänisch, Kroatisch, Ungarisch, Dänisch, Bulgarisch und Litauisch erhalten „ “. Alle anderen Sprachen erhalten “ ”.

### Wörterbücher für die Rechtschreibung {#spelling-dictionaries}

- **macOS** nutzt die Wörterbücher des Mac. Gelernte Wörter teilt Washi mit anderen Mac-Apps.
- **Windows** nutzt die Rechtschreibprüfung von Windows für die Sprachen, die in den Windows-Einstellungen hinzugefügt sind.
- **Linux** nutzt Hunspell-Wörterbücher aus `/usr/share/hunspell` und ähnlichen Ordnern. Installiere die für deine Sprachen, zum Beispiel mit `sudo apt install hunspell-de-de` oder `sudo dnf install hunspell-de`.

Jede Schrift wird in ihrer eigenen Sprache geprüft, also werden Russisch und Englisch in einer Notiz beide geprüft.

## Folien {#slides}

Standards für jede Präsentation. Eigene Einstellungen einer Präsentation im Front Matter haben Vorrang. Siehe [Folien](/docs/slides/).

| Einstellung | Standard | Was sie bewirkt |
|---|---|---|
| Design | Klassisch | **Klassisch**, **Warm (Gaia)** oder **Zentriert (Uncover)**: die drei Designs von Marp. |
| Dunkle Folien | Aus | Heller Text auf dunklen Folien. Eine Folie mit der Klasse `invert` ist dann hell. |
| Format | 16:9 | 16:9 oder 4:3. |
| Folienschrift | Wie der Text | Eine Schrift nur für Folien. |
| Foliennummern | An | Nummern in der Ecke jeder Folie. |
| Kopfzeile | leer | Text oben auf jeder Folie. `{title}` wird durch den Namen der Notiz ersetzt. |
| Fußzeile | leer | Text unten auf jeder Folie, mit `{title}` wie in der Kopfzeile. |

Beispiel: Die Fußzeile `{title} · ACME` in einer Notiz namens `Q4 review.md` zeigt „Q4 review · ACME“ auf jeder Folie.

## Assistent {#assistant}

| Einstellung | Standard | Was sie bewirkt |
|---|---|---|
| Assistent | Automatisch | Welches KI-Tool verwendet wird: Claude Code, Codex, Gemini CLI oder Ollama. **Automatisch** nimmt das erste, das auf dem Computer gefunden wird. |
| Modell für … | leer | Ein Modellname für dieses Tool. Leer verwendet den Standard des Tools. |

Dein Text geht nur an das Tool, das du auswählst. Siehe [Assistent](/docs/assistant/).

## Dateien {#files}

| Einstellung | Was sie bewirkt |
|---|---|
| Markdown-Dateien | Zeigt, ob Washi `.md`-Dateien per Doppelklick öffnet, mit einer Schaltfläche, um es zur Standard-App zu machen. Erscheint auf Systemen, auf denen Washi das prüfen kann. |
| Pandoc | Zeigt, ob Pandoc installiert ist, mit einer Schaltfläche zum Herunterladen. Pandoc ist nur für den Export als EPUB, LaTeX, OpenDocument und RTF nötig. |

## Datenordner {#data-folder}

Einstellungen, Kurzbefehle, eigene Designs und ungesicherte Tabs liegen in einem Ordner:

| System | Ordner |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Darin:

- `settings.json`: die Einstellungen auf dieser Seite.
- `keymap.json`: deine eigenen Kurzbefehle. Siehe [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: eigene Designs.

Um mit den Standardeinstellungen neu zu beginnen, beende Washi und lösche `settings.json`. Lässt sich die Datei nicht lesen, startet Washi mit den Standards und behält die defekte Datei als `settings.json.bad`.

### settings.json {#settingsjson}

Die Datei lässt sich von Hand bearbeiten, solange Washi geschlossen ist. Jeder Schlüssel ist optional:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` oder der Name eines eigenen Designs.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` oder `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` bedeutet die Wahl des Systems bzw. Automatisch.
- `offer_default_app`: `false` blendet die Leiste aus, die anbietet, Markdown-Dateien mit Washi zu öffnen.

### Separate Einstellungen zum Testen {#separate-settings-for-testing}

Setze die Umgebungsvariable `WASHI_SESSION_DIR` auf einen anderen Ordner, um Washi mit eigenen Einstellungen und ungesicherten Tabs zu starten, etwa um einen neuen Build auszuprobieren, ohne deine eigenen anzutasten:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
