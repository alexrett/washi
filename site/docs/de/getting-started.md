---
title: Erste Schritte mit Washi: installieren, öffnen, schreiben
description: Installiere Washi auf Mac, Windows oder Linux, öffne einen Ordner mit Markdown-Notizen, schreibe deine erste Notiz und lerne Sichern, Tabs und Schnell öffnen.
nav: Erste Schritte
h1: Erste Schritte
lead: Installiere Washi, öffne einen Ordner mit Notizen und schreibe in wenigen Minuten deine erste.
---

## Installieren {#install}

| System | So geht’s |
|---|---|
| macOS 13 oder neuer | Lade das DMG herunter oder führe `brew install --cask alexrett/tap/washi` aus. Siehe [Washi für Mac](/mac/). |
| Windows 10 oder neuer, 64 Bit | Installiere es aus dem [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), starte das Installationsprogramm oder die portable `washi.exe`. Siehe [Washi für Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 oder neuer) | Installiere das `.deb`- oder `.rpm`-Paket oder entpacke das Archiv. Siehe [Washi für Linux](/linux/). |
| iPhone und iPad, iOS 17 oder neuer | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 oder neuer | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi ist auf jeder Plattform kostenlos. Es gibt kein Konto, keine Werbung und kein Tracking.

## Notizen öffnen {#open-your-notes}

Washi arbeitet mit Dateien, die schon auf deinem Datenträger liegen. Es gibt keine Bibliothek, in die du etwas importieren musst.

- **Ein Ordner.** Ablage → Ordner öffnen (<kbd>cmd-shift-o</kbd>) zeigt den Ordner in der Seitenleiste. Klicke auf eine Notiz, um sie zu öffnen.
- **Eine einzelne Datei.** Ablage → Öffnen (<kbd>cmd-o</kbd>), oder zieh eine Datei ins Fenster.
- **Eine zuletzt benutzte Datei oder ein Ordner.** Ablage → Benutzte Dokumente öffnen.
- **Aus dem Terminal auf dem Mac.** `open -a Washi notes.md folder/` öffnet die Dateien als Tabs und den Ordner in der Seitenleiste.

Damit Washi `.md`-Dateien per Doppelklick öffnet, klicke auf **Als Standard festlegen** in der Leiste mit der Frage „Markdown-Dateien standardmäßig mit Washi öffnen?“ oder nutze Einstellungen → Dateien → Markdown-Dateien. **Nicht jetzt** blendet die Leiste dauerhaft aus; die Schaltfläche in den Einstellungen bleibt.

## Schreiben {#write}

Drücke <kbd>cmd-n</kbd> für einen neuen Tab und fang an zu tippen. Markdown wird beim Tippen zu Formatierung:

```markdown
# Einkaufsliste

- [ ] Brot
- [x] **Frische** Milch
```

Hier wird `# ` zur Überschrift, `- [ ] ` zum Kontrollkästchen und `**Frische**` zu fettem Text. Die Datei behält das Markdown, also kann jeder andere Editor sie lesen. Unter [Markdown schreiben](/docs/writing/) steht alles, was du tippen kannst.

## Sichern {#save}

- <kbd>cmd-s</kbd> sichert. Beim ersten Mal fragt Washi nach Name und Ordner.
- <kbd>cmd-shift-s</kbd> sichert eine Kopie unter einem anderen Namen.
- Die Statusleiste zeigt **bearbeitet**, solange eine Notiz ungesicherte Änderungen hat, und **gesichert**, sobald sie auf dem Datenträger liegt.

Durch Beenden verlierst du keinen ungesicherten Text. Ungesicherte Tabs bleiben erhalten und sind beim nächsten Start wieder da, auch nach einem Absturz.

Beim Sichern schreibt Washi nur die Teile zurück, die du geändert hast. Blöcke, die du nicht bearbeitet hast, bleiben Byte für Byte, wie sie waren. So behält eine Datei aus einem anderen Editor ihren Stil.

Ändert sich eine Notiz auf dem Datenträger, während sie in Washi ungesicherte Änderungen hat, fragt eine Leiste, welche Version du behalten willst: **Vom Datenträger laden** oder **Meine Version behalten**.

## Eine Notiz finden {#find-a-note}

- **Schnell öffnen** (<kbd>cmd-p</kbd>): Tippe einen Teil des Namens einer Notiz und drücke <kbd>enter</kbd>.
- **Im Ordner suchen** (<kbd>cmd-shift-f</kbd>): findet Text in allen Notizen des Ordners in der Seitenleiste.
- **In der Notiz suchen** (<kbd>cmd-f</kbd>): hebt schon beim Tippen jeden Treffer hervor.

## Tabs {#tabs}

- Jede Notiz öffnet sich in einem eigenen Tab. <kbd>cmd-w</kbd> schließt ihn.
- Mit <kbd>ctrl-tab</kbd> und <kbd>ctrl-shift-tab</kbd> oder <kbd>cmd-shift-]</kbd> und <kbd>cmd-shift-[</kbd> wechselst du zwischen Tabs.
- Über einen Rechtsklick auf einen Tab oder das Menü „Fenster“ schließt du andere Tabs, Tabs rechts oder links oder alle Tabs.

## Weiter {#next}

- [Kurzbefehle](/docs/shortcuts/)
- [Einstellungen](/docs/settings/)
- [Fragen und Antworten](/docs/faq/)
