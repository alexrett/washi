---
title: Folien aus Markdown erstellen in Washi
description: Jede Washi-Notiz als Präsentation: Folienumbrüche, Layouts, Designs, Bilder, Spalten und Sprechernotizen in Marp-Syntax, dazu Export der Folien als PDF.
nav: Folien
h1: Folien
lead: Jede Notiz lässt sich als Präsentation abspielen. Schreib sie in Markdown, drück eine Taste und präsentiere.
---

## Eine Notiz als Folien abspielen {#play-a-note-as-slides}

Darstellung → Präsentation starten (<kbd>cmd-alt-p</kbd>). Während der Präsentation:

| Tasten | Aktion |
|---|---|
| <kbd>right</kbd> oder <kbd>space</kbd> | Nächste Folie |
| <kbd>left</kbd> | Vorherige Folie |
| <kbd>n</kbd> | Sprechernotizen ein- oder ausblenden |
| <kbd>escape</kbd> | Präsentation beenden |

Ablage → Exportieren → Folien (PDF) sichert die Präsentation als PDF, eine Folie pro Seite.

## Wo Folien beginnen {#where-slides-start}

- `---` in einer eigenen Zeile beginnt eine neue Folie.
- Eine Notiz ganz ohne `---` erhält eine Folie pro Überschrift mit `#` und `##`. So lässt sich eine normale Notiz unverändert als Folien abspielen.
- Text, der nicht auf eine Folie passt, wird verkleinert.

```markdown
# Q4-Rückblick

Umsatz und Pläne

---

## Was gut lief

- Zwei neue Märkte
- Abwanderung auf 2 % gesenkt
```

## Mit einer Vorlage beginnen {#start-from-a-template}

- Ablage → **Neue Präsentation** öffnet eine Präsentation, die jedes Layout zeigt. Ändere den Text und behalte, was du brauchst.
- Format → **Folie** fügt am Cursor ein Layout ein: Titelfolie, Aufzählung, Zwei Spalten, Bild links, Bild rechts, Abschnitt oder Sprechernotiz.
- Die Aktion **In Folien** des [Assistenten](/docs/assistant/) macht aus einer Notiz oder einer Auswahl eine Präsentation.

## Direktiven {#directives}

Folien nutzen die Syntax von [Marp](https://marp.app). Einstellungen für die ganze Präsentation stehen im Front Matter oben in der Notiz:

```markdown
---
theme: gaia
paginate: true
footer: Q4-Rückblick
---
```

| Direktive | Werte | Was sie bewirkt |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Das Aussehen der Präsentation |
| `paginate` | `true`, `false` | Foliennummern |
| `size` | `16:9`, `4:3` | Das Format der Folien |
| `header`, `footer` | beliebiger Text | Text auf jeder Folie |
| `headingDivider` | `1` bis `6` | Neue Folie bei jeder Überschrift dieser oder einer höheren Ebene |
| `backgroundColor`, `color` | eine CSS-Farbe | Farben der Folien und des Texts |
| `class` | `lead`, `invert`, `columns` | Ein Layout für die Folien |

## Layouts {#layouts}

Eine Klasse ändert das Layout einer Folie. Schreib sie in einen HTML-Kommentar auf der Folie:

```markdown
<!-- _class: lead -->
# Danke!
```

- `lead` zentriert die Folie: gut für Titel und Abschnittswechsel.
- `invert` tauscht hell und dunkel.
- `columns` setzt jede Zwischenüberschrift oder jeden Block in eine eigene Spalte.

`<!-- _class: … -->` mit Unterstrich gilt nur für diese Folie. `<!-- class: … -->` ohne Unterstrich gilt für diese Folie und alle folgenden.

## Bilder {#pictures}

| Du schreibst | Du bekommst |
|---|---|
| `![bg](photo.jpg)` | Das Bild füllt die Folie hinter dem Text |
| `![bg contain](photo.jpg)` | Das ganze Bild passt auf die Folie |
| `![bg left:40%](photo.jpg)` | Das Bild füllt die linken 40 %, der Text steht rechts |
| `![bg right](photo.jpg)` | Das Bild in der rechten Hälfte |
| `![bg vertical](a.jpg)` | Mehrere Hintergründe übereinander statt nebeneinander |
| `![w:300](chart.png)` | Das Bild 300 Pixel breit |

## Sprechernotizen {#speaker-notes}

Jeder andere HTML-Kommentar ist eine Sprechernotiz. Sie erscheint nicht auf der Folie; drücke während der Präsentation <kbd>n</kbd>, um sie zu lesen.

```markdown
## Preise

- Kostenlos auf jeder Plattform

<!-- Daran erinnern, dass es Open Source ist. -->
```

## Standards für jede Präsentation {#defaults-for-every-deck}

Einstellungen → Folien legt Design, dunkle Folien, Format, Schrift, Foliennummern, Kopf- und Fußzeile für Präsentationen fest, die keine eigenen festlegen. `{title}` in Kopf- oder Fußzeile wird durch den Namen der Notiz ersetzt. Siehe [Einstellungen](/docs/settings/#slides).
