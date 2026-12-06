---
title: Über Washi – kostenloser Markdown-Editor für alle Geräte
description: Warum es Washi gibt, was es verspricht, wie es in Rust mit GPUI gebaut ist und was noch kommt. Kostenlos auf fünf Plattformen, Open Source, ohne Tracking.
nav: Über Washi
h1: Über Washi
lead: Ein Markdown-Editor, den ich mir selbst gewünscht habe: auf all meinen Geräten, kostenlos und ohne Anmeldung.
---

## Warum ich ihn gemacht habe {#why}

Ich habe jahrelang Typora benutzt und war im Großen und Ganzen zufrieden. Dann habe ich mich gefragt, ob es mir alles gibt, was ich brauche, und die Antwort war zweimal Nein.

- Ich wollte denselben Editor auf dem Handy, und Typora hat keine mobile App.
- Eine Lizenz gilt für drei Geräte. Wer ein neues hinzufügen will, muss eines davon aufgeben. Und warum sollte ein Texteditor überhaupt Geld kosten?

Natürlich gibt es andere Editoren. Obsidian ist ein guter, aber Synchronisierung und Veröffentlichen sind dort [kostenpflichtige Dienste](/obsidian-alternative/). Inzwischen scheint jeder seinen eigenen Editor geschrieben zu haben, aber die, die ich ausprobiert habe, waren entweder kostenpflichtig oder ihnen fehlte etwas, das ich jeden Tag brauche.

Also habe ich Washi geschrieben. Heute schreibe ich jeden Tag darin.

## Was Washi verspricht {#promises}

- **Kostenlos, auf jeder Plattform.** Mac, Windows, Linux, iPhone und iPad sowie Android. Keine Testphase, keine Bezahlstufe, keine Lizenzschlüssel. Daraus wird kein kommerzielles Produkt.
- **Deine Notizen sind einfache Dateien.** Jede Notiz ist eine `.md`-Datei in einem Ordner, den du selbst wählst. Jeder andere Editor öffnet sie, heute und in zwanzig Jahren.
- **Kein Konto, kein Tracking.** Keine Telemetrie, keine Analyse, keine Werbung. Die App geht nur ins Netz, wenn du sie darum bittest: um mit Git zu synchronisieren, ein Bild aus dem Web anzuzeigen, auf das eine Notiz verweist, oder Pandoc herunterzuladen.
- **Keine automatischen Updates.** Neue Versionen kommen aus dem Store, über Homebrew oder von GitHub, wenn du sie installieren willst.
- **Open Source.** Der Code liegt auf [GitHub](https://github.com/alexrett/washi). Wenn du einem Build nicht traust, bau die App selbst.

## Was es kann {#features}

- Markdown, das schon beim Tippen wie der fertige Text aussieht: Tabellen, Aufgabenlisten, Code mit Hervorhebung, Fußnoten, Links zwischen Notizen. Eine Taste wechselt in den Quelltextmodus.
- Formeln in LaTeX und Mermaid-Diagramme, direkt in der Notiz gezeichnet.
- Export nach PDF, Word, HTML, EPUB und LaTeX.
- Die Rechtschreibprüfung deines eigenen Systems, in deinen eigenen Sprachen.
- Einfache Folien in Markdown, im Stil von [Marp](https://marp.app/).
- Ein Assistent, der das KI-Werkzeug nutzt, das du schon hast, etwa Claude Code, Codex, Gemini CLI oder Ollama, direkt in der Desktop-App. Washi hat keinen eigenen KI-Dienst.
- Wenig Ablenkung: Fast alles hat einen Kurzbefehl, es gibt einen Fokusmodus und einen Schreibmaschinenmodus, und die Schriftgröße änderst du mit einem Tastendruck.
- Helles und dunkles Design und eigene Designs.
- Nichts muss von Hand gespeichert werden. Fang an zu tippen, und die Notiz ist schon in der App aufgehoben, bis du ihr einen Platz auf der Festplatte gibst, so wie in Sublime Text.
- Drei Wege, deine Notizen auf mehreren Geräten zu haben:
  - eine Notiz über eine beliebige App auf deinem Gerät teilen;
  - den Ordner in iCloud Drive, Dropbox, OneDrive oder einer anderen Ordnersynchronisierung ablegen;
  - mit Git synchronisieren. In den Apps für Handy und Tablet ist Git eingebaut. Auf dem Computer nutzt Washi das Git, das du schon hast, mit einem Helfer in der App.
- In Arbeit: ein Layout für das faltbare iPhone Duo.

Alles ist Schritt für Schritt in der [Dokumentation](/docs/) beschrieben.

## Wie es gebaut ist {#how}

Washi ist in Rust geschrieben und zeichnet seine Oberfläche selbst mit [GPUI](https://www.gpui.rs/), dem Framework hinter dem Editor [Zed](https://zed.dev/). Es steckt keine Webseite darin: Es startet schnell und bleibt leicht.

Eine Codebasis bedient alle fünf Plattformen. GPUI läuft auf Mac, Windows und Linux; für iPhone, iPad und Android bringt Washi eigene Portierungen mit. Die Oberfläche ist in 34 Sprachen übersetzt, und diese Website auch.

Die erste Zeile entstand am 29. November 2026, und Version 1.0 erschien am selben Tag. In der ersten Woche gab es 14 Releases von Washi. Der meiste Code ist zusammen mit einem KI-Programmierassistenten entstanden: Jeder Entwickler, der etwas auf sich hält, muss irgendwann einen Texteditor schreiben, und das ist meiner.

Jedes Release wird für alle fünf Plattformen auf den kostenlosen Build-Maschinen von GitHub gebaut. Das dauert, deshalb erscheinen neue Versionen alle zwei bis vier Wochen.

## Was als Nächstes kommt {#next}

- Kleinere Apps: Die Builds enthalten noch viele Debug-Informationen.
- Große Dateien schneller öffnen.
- Feinschliff auf allen Plattformen. Ich teste vor allem auf dem Mac und dem iPhone; Windows, Linux und Android funktionieren, brauchen aber mehr Aufmerksamkeit.
- Insgesamt ein besseres Gefühl, in kleinen Details.
- Mehr automatische Tests auf allen Plattformen.

## Danke {#thanks}

Ohne das Team und die Community von Zed und ihr GPUI gäbe es Washi nicht. Außerdem baut es auf [Typst](https://typst.app/) für PDF und Folien, RaTeX für Formeln, merman für Mermaid, cosmic-text für Text, syntect und tree-sitter für die Code-Hervorhebung, libgit2 für Git auf dem Handy, [Pandoc](https://pandoc.org/) für EPUB und LaTeX und viele weitere Open-Source-Projekte.

## Mach mit {#join}

Wenn dir diese Art, Dinge zu machen, gefällt: willkommen. Nutze Washi, [melde Probleme und Ideen](https://github.com/alexrett/washi/issues) und schick Änderungen auf [GitHub](https://github.com/alexrett/washi). Texte schreiben sollte angenehm sein, auf jedem Gerät, und kostenlos.
