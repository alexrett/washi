---
title: Der Washi-Assistent: Notizen mit deinem eigenen KI-Tool
description: Claude Code, Codex, Gemini CLI oder Ollama in Washi: Notizen verbessern, kürzen, übersetzen, zusammenfassen oder zu Folien machen. Ohne eigenen KI-Dienst.
nav: Assistent
h1: Assistent
lead: Stell Fragen zu einer Notiz oder lass ein KI-Tool sie verbessern, kürzen oder übersetzen. Washi nutzt ein Tool, das du schon hast; einen eigenen KI-Dienst hat es nicht.
---

Der Assistent ist Teil der Desktop-App auf Mac, Windows und Linux.

## Was du brauchst {#what-you-need}

Eines dieser Kommandozeilen-Tools, installiert und angemeldet auf dem Computer:

| Tool | Wo du es bekommst |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com); führt Modelle auf deinem eigenen Computer aus, offline |

Washi findet das Tool selbst. Findet es keines, sagt der Assistent das; installiere eines und öffne Washi erneut. Hast du mehrere, wähle unter Einstellungen → Assistent oder mit **Assistent wählen …** im Menü des Assistenten.

Dein Text geht nur an das Tool, das du ausgewählt hast, unter deinem eigenen Konto. Mit Ollama verlässt er den Computer nicht.

## Öffnen {#open-it}

<kbd>cmd-shift-a</kbd>, Darstellung → Assistent oder die Funkeln-Schaltfläche in der Statusleiste. Er öffnet sich neben der Notiz.

## Fragen {#ask}

Tippe eine Frage zur Notiz und drücke <kbd>enter</kbd>, zum Beispiel:

- „Welche Fragen sind in diesem Plan noch offen?“
- „Schreib drei Titel für diesen Beitrag.“
- „Ist der Ton im zweiten Absatz zu scharf?“

**Stoppen** beendet eine Antwort vorzeitig. **Unterhaltung löschen** fängt von vorn an.

## Aktionen {#actions}

Markiere Text, um nur an diesem Teil zu arbeiten; ist nichts markiert, wirkt eine Aktion auf die ganze Notiz.

| Aktion | Was sie macht |
|---|---|
| Verbessern | Klarere, flüssigere Formulierung mit gleicher Bedeutung |
| Grammatik korrigieren | Nur Rechtschreibung, Grammatik und Zeichensetzung |
| Vereinfachen | Kürzere Wörter und Sätze |
| Kürzer | Dieselben Punkte in weniger Worten |
| Länger | Mehr Details und Beispiele |
| Förmlicher | Ein geschäftlicher Ton |
| Freundlicher | Ein wärmerer, lockererer Ton |
| Formatierung aufräumen | Einheitliche Überschriften, Listen und Abstände im Markdown |
| Zusammenfassen | Eine kurze Zusammenfassung |
| Weiterschreiben | Schreibt dort weiter, wo der Text endet |
| Übersetzen … | In die Sprache, die du wählst |
| In Folien | Macht aus dem Text eine [Präsentation](/docs/slides/) |

## Die Antwort verwenden {#use-the-answer}

Unter jeder Antwort stehen die passenden Schaltflächen:

- **Ersetzen** setzt das Ergebnis einer Aktion an die Stelle der Auswahl oder der Notiz.
- **Danach einfügen** fügt es hinter dem Text ein, für **Weiterschreiben**.
- **In neuem Tab öffnen** legt es in eine neue Notiz, wie **In Folien** es mit der Präsentation tut.
- **Einfügen** setzt die Antwort auf eine Frage am Cursor ein oder an die Stelle der Auswahl.
- **Kopieren** kopiert sie.

Ein <kbd>cmd-z</kbd> widerruft, was der Assistent geändert hat. Änderungen funktionieren in der formatierten Ansicht, nicht im Quelltextmodus.

Hast du den Text geändert, während der Assistent arbeitete, ersetzt Washi ihn nicht; kopiere stattdessen die Antwort.

## Ein Modell wählen {#choose-a-model}

Einstellungen → Assistent → **Modell für …** nimmt für jedes Tool einen Modellnamen auf, zum Beispiel `sonnet` für Claude Code oder `llama3.2` für Ollama. Leer lassen für den Standard des Tools.
