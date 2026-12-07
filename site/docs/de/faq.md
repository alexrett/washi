---
title: Washi: Fragen und Antworten, schnelle Lösungen
description: Schnelle Antworten zu Washi: Schreibmaschinen- oder Fokusmodus verlassen, Seitenleiste zurückholen, rohes Markdown sehen, Dateien finden, Sync, Export.
nav: Fragen und Antworten
h1: Fragen und Antworten
lead: Kurze Antworten auf die häufigsten Fragen. Kurzbefehle werden für dein System angezeigt.
faq: true
---

## Etwas ist verschwunden {#something-disappeared}

### Tabs, Seitenleiste und Statusleiste sind weg. Wie bekomme ich sie zurück? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Du bist im Schreibmaschinenmodus. Drücke <kbd>escape</kbd> oder <kbd>f9</kbd>, um ihn zu verlassen, oder klicke auf die dezente Schaltfläche oben rechts im Fenster. Siehe [Schreibmaschinenmodus](/docs/views/#typewriter-mode).

### Alles außer einem Absatz ist blass. Wie mache ich das rückgängig? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Das ist der Fokusmodus. Drücke <kbd>f8</kbd> oder wähle Darstellung → Fokusmodus.

### Die Seitenleiste ist weg. Wie blende ich sie wieder ein? {#the-sidebar-is-gone-how-do-i-show-it-again}

Drücke <kbd>cmd-\</kbd> oder wähle Darstellung → Seitenleiste ein-/ausblenden. Sind auch die Tabs weg, drücke zuerst <kbd>escape</kbd>.

### Ich sehe `#`, `**` und `|` statt Formatierung. Wie komme ich zurück? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Die Notiz ist im Quelltextmodus. Drücke <kbd>cmd-/</kbd>, um sie wieder formatiert zu sehen. Dateien, die kein Markdown sind, etwa `.txt`, `.json` oder `.html`, öffnen sich immer als Quelltext.

### Der Text ist plötzlich sehr groß oder sehr klein. {#the-text-suddenly-got-very-big-or-very-small}

Drücke <kbd>cmd-0</kbd> für die Originalgröße. Um die Größe dauerhaft zu ändern, nutze Einstellungen → Schriftgröße.

### Der Assistent ist im Weg. {#the-assistant-panel-is-in-the-way}

Drücke <kbd>cmd-shift-a</kbd>, um ihn auszublenden.

## Schreiben {#writing}

### Ich habe `**` oder `#` getippt und will es als Text behalten, nicht als Formatierung. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Drücke <kbd>cmd-z</kbd> direkt nachdem es zu Formatierung geworden ist: Ein Widerrufen holt genau das zurück, was du getippt hast.

### Wie komme ich aus einem Codeblock heraus? {#how-do-i-get-out-of-a-code-block}

Drücke <kbd>enter</kbd> in der leeren letzten Zeile des Blocks oder am Ende der Notiz den Pfeil nach unten.

### Wie komme ich aus einer Tabelle heraus? {#how-do-i-get-out-of-a-table}

Drücke <kbd>cmd-enter</kbd>. Der Cursor springt in die Zeile nach der Tabelle.

### Wie beende ich eine Liste? {#how-do-i-end-a-list}

Drücke <kbd>enter</kbd> in einem leeren Eintrag.

### Wie mache ich einen Zeilenumbruch ohne neuen Absatz? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Drücke <kbd>shift-enter</kbd>.

### Wie mache ich aus einer Überschrift wieder normalen Text? {#how-do-i-turn-a-heading-back-into-normal-text}

Drücke <kbd>cmd-alt-0</kbd> oder wähle Format → Absatz.

### Striche und Anführungszeichen ändern sich beim Tippen. Wie stelle ich das ab? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Schalte Einstellungen → **Intelligente Interpunktion** aus. Willst du sie behalten, aber andere Anführungszeichen, nutze Einstellungen → **Anführungszeichen**. Direkt nach einer Änderung widerruft <kbd>cmd-z</kbd> sie an dieser einen Stelle.

### Tippe ich eine Klammer, kommt eine zweite dazu. Wie stelle ich das ab? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Schalte Einstellungen → **Klammern und Anführungszeichen schließen** aus.

### `H~2~O` erscheint durchgestrichen oder als einfacher Text. Wie bekomme ich Tiefstellung? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Schalte Einstellungen → **Tiefgestellt ~x~** ein. Anfangs ist es aus, weil GitHub ein einzelnes `~` als Durchstreichung liest.

### Wie setze ich ohne Formatierung ein? {#how-do-i-paste-without-formatting}

Drücke <kbd>cmd-shift-v</kbd>.

### Wörter sind rot unterstrichen. Wie schalte ich die Rechtschreibprüfung aus? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Schalte Einstellungen → **Rechtschreibung prüfen** aus. Um ein einzelnes Wort zu akzeptieren, klicke mit der rechten Maustaste darauf und wähle **Schreibweise lernen**.

### Die Rechtschreibprüfung funktioniert unter Linux nicht. {#spell-checking-doesnt-work-on-linux}

Washi nutzt die Hunspell-Wörterbücher des Systems. Installiere die für deine Sprachen, zum Beispiel mit `sudo apt install hunspell-en-us hunspell-ru`, und starte Washi neu.

## Dateien {#files}

### Wo werden meine Notizen gespeichert? {#where-are-my-notes-saved}

Dort, wo du sie sicherst: Washi arbeitet mit normalen `.md`-Dateien in deinen eigenen Ordnern. Eine neue Notiz fragt nach einem Ort, wenn du zum ersten Mal <kbd>cmd-s</kbd> drückst. Notizen liegen nie in einer versteckten Datenbank.

### Ich habe ohne Sichern beendet. Ist mein Text verloren? {#i-quit-without-saving-is-my-text-lost}

Nein. Ungesicherte Tabs bleiben erhalten und sind beim nächsten Start von Washi wieder da, auch nach einem Absturz.

### Eine Notiz hat sich auf dem Datenträger geändert, während sie offen war. Was nun? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Hast du keine ungesicherten Änderungen, lädt Washi die neue Version selbst. Hast du welche, lässt dich eine Leiste wählen: **Vom Datenträger laden** übernimmt die Datei vom Datenträger, **Meine Version behalten** behält deine Änderungen.

### Wie öffnet Washi Markdown-Dateien per Doppelklick? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klicke auf **Als Standard festlegen** in der Leiste, die das anbietet, oder geh zu Einstellungen → Dateien → Markdown-Dateien.

### Wohin kommen Bilder, die ich in eine Notiz ziehe? {#where-do-pictures-go-when-i-drop-them-into-a-note}

In einen Ordner `assets` neben der Notiz, mit einem Link in der Notiz. So bleiben deine Notiz und ihre Bilder zusammen.

### Wie finde ich eine Notiz, wenn ich nicht mehr weiß, wo sie liegt? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Öffne ihren Ordner in der Seitenleiste und drücke dann <kbd>cmd-p</kbd>, um sie per Name zu finden, oder <kbd>cmd-shift-f</kbd>, um den Text aller Notizen zu durchsuchen.

### Wo werden Einstellungen und Kurzbefehle gespeichert? {#where-are-the-settings-and-shortcuts-stored}

Im Datenordner: `~/Library/Application Support/dev.malikov.washi` auf dem Mac, `%APPDATA%\dev.malikov.washi` unter Windows und `~/.local/share/dev.malikov.washi` unter Linux. Siehe [Datenordner](/docs/settings/#data-folder).

### Wie setze ich alle Einstellungen zurück? {#how-do-i-reset-all-settings}

Beende Washi, lösche `settings.json` aus dem Datenordner und starte Washi neu. Um nur die Kurzbefehle zurückzusetzen, nutze **Alle zurücksetzen** auf der Seite „Kurzbefehle“ der Einstellungen.

## Kurzbefehle {#shortcuts}

### Wie ändere ich einen Kurzbefehl? {#how-do-i-change-a-shortcut}

Einstellungen → Kurzbefehle: Such den Befehl, klicke auf **Ändern** und drücke die neuen Tasten. Siehe [Einen Kurzbefehl ändern](/docs/shortcuts/#change-a-shortcut).

### Ein Kurzbefehl funktioniert nicht. {#a-shortcut-doesnt-work}

Vielleicht fängt eine andere App ihn ab, oder ein Befehl von Washi nutzt dieselben Tasten: Einstellungen → Kurzbefehle zeigt bei solchen Tasten „Auch belegt durch“. Formatierungs-Kurzbefehle funktionieren nicht im Quelltextmodus; drücke <kbd>cmd-/</kbd>, um ihn zu verlassen.

### F8 und F9 funktionieren auf meiner Tastatur nicht. {#f8-and-f9-dont-work-on-my-keyboard}

Auf vielen Laptops steuern die F-Tasten Helligkeit und Lautstärke. Halte beim Drücken Fn gedrückt oder weise den Befehlen unter Einstellungen → Kurzbefehle andere Tasten zu: Schreibmaschinenmodus und Fokusmodus. Den Schreibmaschinenmodus verlässt du auch mit <kbd>escape</kbd>.

## Sync und Git {#sync-and-git}

### Wie nutze ich dieselben Notizen auf Computer und Telefon? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Leg sie in einem Git-Repository ab und nutze die [Git-Synchronisierung](/docs/git/) oder, zwischen Apple-Geräten, iCloud Drive.

### „Git ist nicht installiert“. Was tun? {#git-isnt-installed-what-do-i-do}

Installiere Git: auf dem Mac mit `xcode-select --install` im Terminal, unter Windows mit Git for Windows, unter Linux mit dem Paket `git`.

### „Git konnte sich nicht beim Remote anmelden“. Was tun? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git auf diesem Computer hat noch keinen Zugriff auf das Repository. Melde dich einmal im Terminal an, zum Beispiel mit `gh auth login` und `gh auth setup-git`, oder richte einen SSH-Schlüssel ein. Siehe [Anmelden](/docs/git/#signing-in).

### Pull hat wegen Konflikten angehalten. {#pull-stopped-with-conflicts}

Öffne die mit `!` markierten Notizen, behalte den gewünschten Text zwischen den Zeilen `<<<<<<<` und `>>>>>>>`, lösche die Markierungszeilen, sichere und drücke **Fortsetzen**. **Abbrechen** bricht den Pull ab.

### Mein Telefon hat eine Datei namens „(conflict …)“ angelegt. {#my-phone-made-a-file-called-conflict}

Die Notiz wurde auf zwei Geräten geändert, bevor sie synchronisiert wurden. Deine Version blieb an ihrem Platz, die andere wurde daneben gesichert. Vergleiche beide, behalte, was du willst, und lösche die Kopie.

## Export und Folien {#export-and-slides}

### Der Export als EPUB will etwas herunterladen. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument und RTF brauchen Pandoc, einen kostenlosen Konverter mit etwa 40 MB. Washi lädt ihn einmal herunter und behält ihn. PDF, Word und HTML brauchen ihn nicht.

### Wie drucke ich? {#how-do-i-print}

Ablage → Drucken. Unter Windows und Linux öffnet sich die Notiz als PDF im Viewer des Systems, und du druckst von dort.

### Wie mache ich aus einer Notiz Folien? {#how-do-i-turn-a-note-into-slides}

Darstellung → Präsentation starten (<kbd>cmd-alt-p</kbd>). Zeilen mit `---` trennen die Folien; ohne sie beginnt jede Überschrift mit `#` und `##` eine Folie. Siehe [Folien](/docs/slides/).

### Wie sehe ich meine Sprechernotizen während der Präsentation? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Drücke <kbd>n</kbd>. Sprechernotizen sind HTML-Kommentare auf einer Folie: `<!-- like this -->`.

## Assistent {#assistant}

### Der Assistent meldet, dass kein Assistent gefunden wurde. {#the-assistant-says-no-assistant-was-found}

Installiere Claude Code, Codex, Gemini CLI oder Ollama, melde dich an und öffne Washi erneut. Siehe [Assistent](/docs/assistant/).

### Sendet Washi meine Notizen irgendwohin? {#does-washi-send-my-notes-anywhere}

Nur wenn du den Assistenten nutzt, und dann nur an das KI-Tool, das du ausgewählt hast, unter deinem eigenen Konto. Mit Ollama verlässt nichts den Computer. Washi selbst hat keine Server, keine Konten und kein Tracking.

### Die Schaltfläche „Ersetzen“ des Assistenten funktioniert nicht. {#the-assistants-replace-button-doesnt-work}

Der Text hat sich geändert, während der Assistent arbeitete, oder die Notiz ist im Quelltextmodus. Drücke <kbd>cmd-/</kbd>, um den Quelltextmodus zu verlassen, oder kopiere die Antwort und setze sie selbst ein.
