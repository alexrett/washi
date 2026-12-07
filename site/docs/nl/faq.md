---
title: Vragen en antwoorden over Washi: snelle oplossingen
description: Snelle antwoorden voor Washi: typemachine- of focusmodus verlaten, navigatiekolom terughalen, ruwe Markdown zien, opmaak ongedaan maken, synchroniseren en meer.
nav: Vragen en antwoorden
h1: Vragen en antwoorden
lead: Korte antwoorden op wat mensen het vaakst vragen. Sneltoetsen worden getoond voor jouw systeem.
faq: true
---

## Er is iets verdwenen {#something-disappeared}

### De tabbladen, navigatiekolom en statusbalk zijn weg. Hoe krijg ik ze terug? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Je zit in de typemachinemodus. Druk op <kbd>escape</kbd> of <kbd>f9</kbd> om die te verlaten, of klik op de onopvallende knop rechtsboven in het venster. Zie [Typemachinemodus](/docs/views/#typewriter-mode).

### Alles behalve één alinea is vervaagd. Hoe maak ik dat ongedaan? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Dat is de focusmodus. Druk op <kbd>f8</kbd>, of kies Weergave → Focusmodus.

### De navigatiekolom is weg. Hoe toon ik hem weer? {#the-sidebar-is-gone-how-do-i-show-it-again}

Druk op <kbd>cmd-\</kbd>, of kies Weergave → Toon of verberg navigatiekolom. Zijn de tabbladen ook weg, druk dan eerst op <kbd>escape</kbd>.

### Ik zie `#`, `**` en `|` in plaats van opmaak. Hoe ga ik terug? {#i-see-and-instead-of-formatting-how-do-i-go-back}

De notitie staat in de bronmodus. Druk op <kbd>cmd-/</kbd> om haar weer opgemaakt te zien. Bestanden die geen Markdown zijn, zoals `.txt`, `.json` of `.html`, openen altijd als bron.

### De tekst is ineens heel groot of heel klein. {#the-text-suddenly-got-very-big-or-very-small}

Druk op <kbd>cmd-0</kbd> om terug te gaan naar de ware grootte. Om de grootte blijvend te veranderen, gebruik je Instellingen → Tekstgrootte.

### Het paneel van de assistent zit in de weg. {#the-assistant-panel-is-in-the-way}

Druk op <kbd>cmd-shift-a</kbd> om het te verbergen.

## Schrijven {#writing}

### Ik typte `**` of `#` en wil het als tekst houden, niet als opmaak. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Druk op <kbd>cmd-z</kbd> direct nadat het opmaak is geworden: één keer herstellen brengt precies terug wat je typte.

### Hoe kom ik uit een codeblok? {#how-do-i-get-out-of-a-code-block}

Druk op <kbd>enter</kbd> op de lege laatste regel van het blok, of op de pijl omlaag aan het eind van de notitie.

### Hoe kom ik uit een tabel? {#how-do-i-get-out-of-a-table}

Druk op <kbd>cmd-enter</kbd>. De cursor gaat naar de regel na de tabel.

### Hoe beëindig ik een lijst? {#how-do-i-end-a-list}

Druk op <kbd>enter</kbd> op een leeg item.

### Hoe maak ik een regeleinde zonder nieuwe alinea? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Druk op <kbd>shift-enter</kbd>.

### Hoe maak ik van een kop weer gewone tekst? {#how-do-i-turn-a-heading-back-into-normal-text}

Druk op <kbd>cmd-alt-0</kbd>, of kies Opmaak → Alinea.

### Streepjes en aanhalingstekens veranderen terwijl ik typ. Hoe zet ik dat uit? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Zet Instellingen → **Slimme interpunctie** uit. Wil je het houden maar andere aanhalingstekens, gebruik dan Instellingen → **Aanhalingstekens**. Direct na een wijziging maakt <kbd>cmd-z</kbd> die op die ene plek ongedaan.

### Een haakje dat ik typ, krijgt er een tweede bij. Hoe zet ik dat uit? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Zet Instellingen → **Haakjes en aanhalingstekens sluiten** uit.

### `H~2~O` verschijnt doorgehaald of als gewone tekst. Hoe krijg ik subscript? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Zet Instellingen → **Subscript ~x~** aan. Het staat eerst uit omdat GitHub een enkele `~` als doorhaling leest.

### Hoe plak ik zonder opmaak? {#how-do-i-paste-without-formatting}

Druk op <kbd>cmd-shift-v</kbd>.

### Woorden zijn rood onderstreept. Hoe zet ik de spellingcontrole uit? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Zet Instellingen → **Controleer spelling** uit. Om één woord te accepteren, klik je er met de rechtermuisknop op en kies je **Leer spelling**.

### De spellingcontrole werkt niet op Linux. {#spell-checking-doesnt-work-on-linux}

Washi gebruikt de Hunspell-woordenboeken van het systeem. Installeer die voor je talen, bijvoorbeeld `sudo apt install hunspell-en-us hunspell-ru`, en start Washi opnieuw.

## Bestanden {#files}

### Waar worden mijn notities bewaard? {#where-are-my-notes-saved}

Waar je ze bewaart: Washi werkt met gewone `.md`-bestanden in je eigen mappen. Een nieuwe notitie vraagt om een plek als je voor het eerst op <kbd>cmd-s</kbd> drukt. Notities worden nooit in een verborgen database bewaard.

### Ik ben gestopt zonder te bewaren. Is mijn tekst weg? {#i-quit-without-saving-is-my-text-lost}

Nee. Niet-bewaarde tabbladen worden bewaard en komen terug als Washi de volgende keer start, zelfs na een crash.

### Een notitie veranderde op schijf terwijl ik haar open had. Wat nu? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Heb je geen niet-bewaarde wijzigingen, dan laadt Washi de nieuwe versie vanzelf. Heb je die wel, dan vraagt een balk je te kiezen: **Laad van schijf** neemt het bestand op schijf, **Behoud mijn versie** houdt je wijzigingen.

### Hoe laat ik Washi Markdown-bestanden openen met een dubbelklik? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klik op **Maak standaard** in de balk die dat aanbiedt, of ga naar Instellingen → Bestanden → Markdown-bestanden.

### Waar komen afbeeldingen terecht als ik ze in een notitie sleep? {#where-do-pictures-go-when-i-drop-them-into-a-note}

In een map `assets` naast de notitie, met een link in de notitie. Je notitie en haar afbeeldingen blijven bij elkaar.

### Hoe vind ik een notitie als ik niet meer weet waar ze staat? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Open haar map in de navigatiekolom en druk op <kbd>cmd-p</kbd> om haar op naam te vinden, of op <kbd>cmd-shift-f</kbd> om in de tekst van elke notitie te zoeken.

### Waar worden de instellingen en sneltoetsen bewaard? {#where-are-the-settings-and-shortcuts-stored}

In de gegevensmap: `~/Library/Application Support/dev.malikov.washi` op de Mac, `%APPDATA%\dev.malikov.washi` op Windows en `~/.local/share/dev.malikov.washi` op Linux. Zie [Gegevensmap](/docs/settings/#data-folder).

### Hoe zet ik alle instellingen terug? {#how-do-i-reset-all-settings}

Stop Washi, verwijder `settings.json` uit de gegevensmap en start Washi opnieuw. Om alleen de sneltoetsen terug te zetten, gebruik je **Zet alles terug** op de pagina Toetscombinaties van Instellingen.

## Sneltoetsen {#shortcuts}

### Hoe wijzig ik een sneltoets? {#how-do-i-change-a-shortcut}

Ga naar Instellingen → Toetscombinaties, zoek de opdracht, klik op **Wijzig** en druk op de nieuwe toetsen. Zie [Een sneltoets wijzigen](/docs/shortcuts/#change-a-shortcut).

### Een sneltoets werkt niet. {#a-shortcut-doesnt-work}

Misschien pakt een andere app hem eerst, of gebruikt een opdracht van Washi dezelfde toetsen: Instellingen → Toetscombinaties toont ‘Ook gebruikt door’ bij zulke toetsen. Sneltoetsen voor opmaak werken niet in de bronmodus; druk op <kbd>cmd-/</kbd> om die te verlaten.

### F8 en F9 werken niet op mijn toetsenbord. {#f8-and-f9-dont-work-on-my-keyboard}

Op veel laptops regelen de F-toetsen helderheid en volume. Houd Fn ingedrukt terwijl je erop drukt, of geef de opdrachten andere toetsen in Instellingen → Toetscombinaties: Typemachinemodus en Focusmodus. De typemachinemodus verlaat je ook met <kbd>escape</kbd>.

## Synchronisatie en Git {#sync-and-git}

### Hoe gebruik ik dezelfde notities op mijn computer en mijn telefoon? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Bewaar ze in een Git-repository en gebruik [synchronisatie met Git](/docs/git/), of, tussen Apple-apparaten, iCloud Drive.

### ‘Git is niet geïnstalleerd’. Wat moet ik doen? {#git-isnt-installed-what-do-i-do}

Installeer Git: voer op de Mac `xcode-select --install` uit in Terminal, installeer op Windows Git for Windows, installeer op Linux het pakket `git`.

### ‘Git kon niet inloggen bij de remote’. Wat moet ik doen? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git op deze computer heeft nog geen toegang tot de repository. Log één keer in via een terminal, bijvoorbeeld met `gh auth login` en `gh auth setup-git`, of stel een SSH-sleutel in. Zie [Inloggen](/docs/git/#signing-in).

### Pull is gestopt met conflicten. {#pull-stopped-with-conflicts}

Open de notities die met `!` zijn gemarkeerd, houd de tekst die je wilt tussen de regels `<<<<<<<` en `>>>>>>>`, verwijder de markeringsregels, bewaar en druk op **Ga door**. **Breek af** annuleert de pull.

### Mijn telefoon heeft een bestand ‘(conflict …)’ gemaakt. {#my-phone-made-a-file-called-conflict}

De notitie is op twee apparaten gewijzigd voordat ze synchroniseerden. Jouw versie bleef staan en de andere werd ernaast bewaard. Vergelijk ze, houd wat je wilt en verwijder de kopie.

## Exporteren en dia’s {#export-and-slides}

### Exporteren naar EPUB vraagt om iets te downloaden. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument en RTF hebben Pandoc nodig, een gratis conversieprogramma van ongeveer 40 MB. Washi downloadt het één keer en bewaart het. PDF, Word en HTML hebben het niet nodig.

### Hoe druk ik af? {#how-do-i-print}

Archief → Druk af. Op Windows en Linux opent de notitie als PDF in de viewer van het systeem, en druk je vanaf daar af.

### Hoe maak ik van een notitie dia’s? {#how-do-i-turn-a-note-into-slides}

Weergave → Presentatie afspelen (<kbd>cmd-alt-p</kbd>). Regels met `---` scheiden de dia’s; zonder die regels begint elke kop `#` en `##` een dia. Zie [Dia’s](/docs/slides/).

### Hoe zie ik mijn sprekersnotities tijdens een presentatie? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Druk op <kbd>n</kbd>. Sprekersnotities zijn HTML-commentaren op een dia: `<!-- like this -->`.

## Assistent {#assistant}

### De assistent meldt dat er geen assistent is gevonden. {#the-assistant-says-no-assistant-was-found}

Installeer Claude Code, Codex, Gemini CLI of Ollama en log erbij in, en open Washi daarna opnieuw. Zie [Assistent](/docs/assistant/).

### Stuurt Washi mijn notities ergens naartoe? {#does-washi-send-my-notes-anywhere}

Alleen als je de assistent gebruikt, en dan alleen naar de AI-tool die je hebt gekozen, onder je eigen account. Met Ollama verlaat niets de computer. Washi zelf heeft geen servers, accounts of tracking.

### De knop Vervang van de assistent werkt niet. {#the-assistants-replace-button-doesnt-work}

De tekst is gewijzigd terwijl de assistent bezig was, of de notitie staat in de bronmodus. Druk op <kbd>cmd-/</kbd> om de bronmodus te verlaten, of kopieer het antwoord en plak het zelf.
