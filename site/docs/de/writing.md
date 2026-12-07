---
title: Markdown schreiben in Washi: Syntax mit Beispielen
description: Was du in Washi für Überschriften, Listen, Aufgaben, Tabellen, Code, Formeln, Diagramme, Links, Wiki-Links, Bilder, Fußnoten und Hinweise tippst.
nav: Markdown schreiben
h1: Markdown schreiben
lead: Tippe Markdown, und Washi formatiert es sofort. Die Datei behält das Markdown, also kann jede andere App sie lesen.
---

## So funktioniert es {#how-it-works}

Washi hat keine separate Vorschau. Tippst du `## ` am Anfang einer Zeile, wird die Zeile sofort zur Überschrift. Schließt du `**bold**`, verschwinden die Sternchen und das Wort wird fett. Ein <kbd>cmd-z</kbd> holt den wörtlichen Text zurück, falls du die Sternchen wolltest.

Du kannst auch mit Kurzbefehlen und dem Menü „Format“ formatieren, ganz ohne Markdown zu tippen. Um das rohe Markdown zu sehen und zu bearbeiten, drücke <kbd>cmd-/</kbd> für den [Quelltextmodus](/docs/views/#source-mode).

## Text {#text}

| Du tippst | Du bekommst | Oder drückst |
|---|---|---|
| `**bold**` | **fett** | <kbd>cmd-b</kbd> |
| `*italic*` | *kursiv* | <kbd>cmd-i</kbd> |
| `~~struck~~` | durchgestrichen | <kbd>cmd-shift-x</kbd> |
| einen Backtick auf jeder Seite | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | hervorgehoben | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (hochgestellt) | |
| `H~2~O` | H₂O (tiefgestellt, wenn in den Einstellungen aktiviert) | |
| `[Washi](https://washi.malikov.tech)` | einen Link | <kbd>cmd-k</kbd> |

Ist Text ausgewählt, umschließt `*`, `` ` `` oder `~` die Auswahl mit diesem Zeichen. Klammern und Anführungszeichen umschließen eine Auswahl ebenfalls.

<kbd>shift-enter</kbd> beginnt eine neue Zeile im selben Absatz.

## Überschriften {#headings}

Tippe ein bis sechs `#` und ein Leerzeichen am Anfang einer Zeile:

```markdown
# Überschrift 1
## Überschrift 2
### Überschrift 3
```

Oder drücke <kbd>cmd-1</kbd> bis <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> macht aus einer Überschrift wieder normalen Text. Überschriften erscheinen in der Gliederung der Seitenleiste (<kbd>cmd-shift-2</kbd>); ein Klick springt dorthin.

## Listen und Aufgaben {#lists-and-tasks}

| Du tippst am Zeilenanfang | Du bekommst |
|---|---|
| `- ` oder `* ` oder `+ ` | eine Aufzählung |
| `1. ` | eine nummerierte Liste |
| `[ ] ` oder `- [ ] ` | eine offene Aufgabe |
| `[x] ` | eine erledigte Aufgabe |
| `> ` | ein Zitat |
| `---` und <kbd>enter</kbd> | eine Trennlinie |

- <kbd>tab</kbd> rückt einen Listeneintrag ein, <kbd>shift-tab</kbd> rückt ihn wieder aus.
- <kbd>enter</kbd> in einem leeren Eintrag beendet die Liste.
- Klicke auf ein Kontrollkästchen, um es abzuhaken.
- Kurzbefehle im Menü „Format“: Aufzählung <kbd>cmd-alt-u</kbd>, nummerierte Liste <kbd>cmd-alt-o</kbd>, Aufgabenliste <kbd>cmd-alt-x</kbd>, Zitat <kbd>cmd-alt-q</kbd>.

## Hinweise {#alerts}

Hinweise im GitHub-Stil sind Zitate mit einer Kennung in der ersten Zeile:

```markdown
> [!TIP]
> Drücke Esc, um den Schreibmaschinenmodus zu verlassen.
```

Die Kennungen sind `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` und `[!CAUTION]`. Jede hat ihre eigene Farbe.

## Tabellen {#tables}

Tippe eine Kopfzeile und drücke <kbd>enter</kbd>:

```markdown
| Name | Preis |
```

Washi macht daraus eine Tabelle mit dieser Kopfzeile und einer leeren Zeile. Oder füge eine mit <kbd>cmd-alt-t</kbd> ein. Dann gilt:

- <kbd>tab</kbd> und <kbd>shift-tab</kbd> wechseln zwischen Zellen. <kbd>tab</kbd> in der letzten Zelle fügt eine Zeile hinzu.
- <kbd>cmd-alt-up</kbd> und <kbd>cmd-alt-down</kbd> fügen eine Zeile oberhalb oder unterhalb ein.
- <kbd>cmd-alt-left</kbd> und <kbd>cmd-alt-right</kbd> fügen eine Spalte links oder rechts ein.
- <kbd>cmd-alt-backspace</kbd> löscht die Zeile oder Spalte.
- Der Griff neben einer Zeile oder über einer Spalte öffnet ein Menü: Einfügen, Löschen und Ausrichtung der Spalte.
- <kbd>cmd-enter</kbd> verlässt die Tabelle und springt in die Zeile danach.

Zellen, die du aus Excel, Numbers oder Google Sheets kopierst, werden als Tabelle eingesetzt.

## Code {#code}

Tippe drei Backticks und die Sprache, dann <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Oder drücke <kbd>cmd-alt-c</kbd>. Der Code wird passend zu seiner Sprache eingefärbt. Steht der Cursor in einem Codeblock, erscheint in seiner Ecke eine Schaltfläche für die Sprache. Zeilennummern lassen sich in den [Einstellungen](/docs/settings/#typing) einschalten.

Um einen Codeblock zu verlassen, drücke <kbd>enter</kbd> in seiner leeren letzten Zeile oder am Ende einer Notiz den Pfeil nach unten.

## Formeln {#math}

Formeln nutzen LaTeX-Syntax und werden mit KaTeX dargestellt:

```markdown
Im Text: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> fügt einen Formelblock ein. Chemie funktioniert mit `\ce{…}`, zum Beispiel `$\ce{H2O}$`.

## Diagramme {#diagrams}

Mermaid-Codeblöcke werden als Diagramme dargestellt:

````markdown
```mermaid
graph LR
  Idee --> Entwurf --> Fertig
```
````

Flussdiagramme, Sequenzdiagramme, Gantt-Diagramme, Kreisdiagramme und die anderen Mermaid-Typen funktionieren.

## Links {#links}

- Markiere Text und drücke <kbd>cmd-k</kbd>, um einen Link hinzuzufügen. Steht der Cursor in einem Link, zeigt ein kleines Feld seine Adresse; <kbd>cmd-k</kbd> öffnet es zum Bearbeiten.
- <kbd>cmd|ctrl</kbd>-Klick auf einen Link oder <kbd>cmd-enter</kbd> mit dem Cursor im Link öffnet ihn.
- Links zu anderen Notizen sind relativ zur Notiz: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` öffnet die Notiz an dieser Überschrift. `[Ideas](ideas)` findet `ideas.md`.
- `[Up](#top)` springt zu einer Überschrift in derselben Notiz.
- Links zu anderen Dateien öffnen sie in ihren eigenen Apps.

### Wiki-Links {#wiki-links}

Schreib den Namen einer Notiz in doppelte eckige Klammern, um irgendwo im Ordner auf sie zu verlinken:

```markdown
Siehe [[Plan]], [[Plan#Schritt 2]] oder [[Plan|den Plan]].
```

Tippst du `[[`, erscheint eine Liste der Notizen im Ordner. Gibt es keine Notiz mit diesem Namen, wird sie beim Öffnen des Links erstellt. Beim Export werden Wiki-Links zu normalen Links.

## Bilder {#pictures}

```markdown
![Eine Katze auf der Tastatur](assets/cat.jpg)
```

- Zieh ein Bild auf eine Notiz: Es wird in einen Ordner `assets` neben der Notiz kopiert und verlinkt.
- Oder wähle Format → Bild…, um eines auszuwählen: Es wird an der Cursorposition eingefügt und genauso in `assets` kopiert.
- Klicke auf ein Bild, um seine Größe (Original oder 25 bis 100 % der Spalte) und seine Beschreibung festzulegen.
- Ein Bild aus dem Web kannst du mit **In assets sichern** im Ordner `assets` ablegen, damit die Notiz auch offline funktioniert.

## Fußnoten und Inhaltsverzeichnis {#footnotes-and-contents}

```markdown
Washi sichert einfache Dateien.[^1]

[^1]: Genauer gesagt: Markdown.
```

Eine Zeile mit `[TOC]` zeigt ein Inhaltsverzeichnis aus den Überschriften.

## HTML {#html}

Das HTML, das README-Dateien verwenden, wird wie auf GitHub dargestellt: `<p align="center">`, `<img width="200">`, `<details>` und `<summary>`, `<kbd>`, `<b>`, `<br>`, Links und Tabellen. `<video>`, `<audio>` und `<iframe>` erscheinen als Karten, die sich per Klick öffnen. Klicke auf einen HTML-Block, um seinen Quelltext zu bearbeiten.

## Eingabehilfen {#typing-help}

Jede davon lässt sich in den [Einstellungen](/docs/settings/#typing) ausschalten.

| Funktion | Beispiel |
|---|---|
| Klammern und Anführungszeichen schließen | `(` ergänzt `)`; `"` ergänzt das schließende Anführungszeichen |
| Intelligente Interpunktion | `--` wird zu —, `...` wird zu …, `"text"` wird zu „text“ |
| Emoji-Kurzcodes | `:smile:` wird zu 😄; beim Tippen von `:sm` erscheint eine Liste |
| Rechtschreibung | falsch geschriebene Wörter erhalten rote Punkte; Rechtsklick zeigt Vorschläge |

Intelligente Interpunktion ändert nie Text in Code.

## Kontextmenü {#right-click-menu}

Ein Rechtsklick irgendwo auf der Seite zeigt die Befehle, die du beim Schreiben brauchst:

- auf einem falsch geschriebenen Wort zuerst Rechtschreibvorschläge, dann **Schreibweise lernen** und **Schreibweise ignorieren**;
- Ausschneiden, Kopieren, Einsetzen und Als reinen Text einsetzen;
- **Format**: fett, kursiv, durchgestrichen, hervorgehoben, Inline-Code und Link;
- **Absatzformat**: normaler Text, Überschriften 1 bis 6, Zitat und Listen;
- **Einfügen**: Tabelle, Bild, Codeblock, Formelblock und Trennlinie;
- **Tabelle**, innerhalb einer Tabelle: Zeilen und Spalten hinzufügen oder die Zeile oder Spalte am Cursor löschen.

Ein Rechtsklick bewegt den Cursor nicht: Der Befehl wirkt auf die Auswahl oder fügt an der Cursorposition ein.

## Einsetzen {#pasting}

- Text aus Word, Google Docs, Pages oder einer Webseite wird als sauberes Markdown eingesetzt.
- <kbd>cmd-shift-v</kbd> setzt reinen Text ohne Formatierung ein.
- Kopierst du aus Washi, erhalten andere Apps formatierten Text.
