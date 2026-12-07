---
title: Spørsmål og svar om Washi: raske løsninger og veiledning
description: Raske svar om Washi: gå ut av skrivemaskin- eller fokusmodus, få tilbake sidepanelet, se rå Markdown, angre formatering, finn filer, synk, eksport og mer.
nav: Spørsmål og svar
h1: Spørsmål og svar
lead: Korte svar på det folk spør mest om. Hurtigtastene vises for systemet ditt.
faq: true
---

## Noe har forsvunnet {#something-disappeared}

### Fanene, sidepanelet og statuslinjen er borte. Hvordan får jeg dem tilbake? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Du er i skrivemaskinmodus. Trykk på <kbd>escape</kbd> eller <kbd>f9</kbd> for å gå ut av den, eller klikk på den svakt synlige knappen øverst til høyre i vinduet. Se [Skrivemaskinmodus](/docs/views/#typewriter-mode).

### Alt unntatt ett avsnitt er bleknet. Hvordan angrer jeg det? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Det er fokusmodus. Trykk på <kbd>f8</kbd>, eller velg Vis → Fokusmodus.

### Sidepanelet er borte. Hvordan viser jeg det igjen? {#the-sidebar-is-gone-how-do-i-show-it-again}

Trykk på <kbd>cmd-\</kbd>, eller velg Vis → Vis eller skjul sidepanel. Er fanene også borte, trykker du først på <kbd>escape</kbd>.

### Jeg ser `#`, `**` og `|` i stedet for formatering. Hvordan går jeg tilbake? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Notatet er i kildemodus. Trykk på <kbd>cmd-/</kbd> for å se det formatert igjen. Filer som ikke er Markdown, for eksempel `.txt`, `.json` eller `.html`, åpnes alltid som kilde.

### Teksten ble plutselig veldig stor eller veldig liten. {#the-text-suddenly-got-very-big-or-very-small}

Trykk på <kbd>cmd-0</kbd> for å gå tilbake til faktisk størrelse. Vil du endre størrelsen for godt, bruker du Innstillinger → Tekststørrelse.

### Assistentpanelet er i veien. {#the-assistant-panel-is-in-the-way}

Trykk på <kbd>cmd-shift-a</kbd> for å skjule det.

## Skriving {#writing}

### Jeg skrev `**` eller `#` og vil beholde det som tekst, ikke formatering. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Trykk på <kbd>cmd-z</kbd> rett etter at det blir til formatering: én angring henter tilbake nøyaktig det du skrev.

### Hvordan kommer jeg ut av en kodeblokk? {#how-do-i-get-out-of-a-code-block}

Trykk på <kbd>enter</kbd> på den tomme siste linjen i blokken, eller på pil ned på slutten av notatet.

### Hvordan kommer jeg ut av en tabell? {#how-do-i-get-out-of-a-table}

Trykk på <kbd>cmd-enter</kbd>. Markøren flyttes til linjen etter tabellen.

### Hvordan avslutter jeg en liste? {#how-do-i-end-a-list}

Trykk på <kbd>enter</kbd> på et tomt punkt.

### Hvordan lager jeg et linjeskift uten nytt avsnitt? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Trykk på <kbd>shift-enter</kbd>.

### Hvordan gjør jeg en overskrift om til vanlig tekst igjen? {#how-do-i-turn-a-heading-back-into-normal-text}

Trykk på <kbd>cmd-alt-0</kbd>, eller velg Format → Avsnitt.

### Tankestreker og anførselstegn endres mens jeg skriver. Hvordan stopper jeg det? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Slå av Innstillinger → **Smart tegnsetting**. Vil du beholde funksjonen, men bytte anførselstegn, bruker du Innstillinger → **Anførselstegn**. Rett etter en endring angrer <kbd>cmd-z</kbd> den på akkurat det stedet.

### En parentes jeg skriver, legger til en til. Hvordan stopper jeg det? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Slå av Innstillinger → **Lukk parenteser og anførselstegn**.

### `H~2~O` vises som gjennomstreket eller som ren tekst. Hvordan får jeg senket skrift? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Slå på Innstillinger → **Senket skrift ~x~**. Den er av fra start fordi GitHub leser én enkelt `~` som gjennomstreking.

### Hvordan limer jeg inn uten formatering? {#how-do-i-paste-without-formatting}

Trykk på <kbd>cmd-shift-v</kbd>.

### Ord er understreket med rødt. Hvordan slår jeg av stavekontrollen? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Slå av Innstillinger → **Kontroller stavemåte**. For å godta ett ord høyreklikker du på det og velger **Lær stavemåte**.

### Stavekontrollen virker ikke på Linux. {#spell-checking-doesnt-work-on-linux}

Washi bruker systemets Hunspell-ordbøker. Installer dem for språkene dine, for eksempel `sudo apt install hunspell-en-us hunspell-ru`, og start Washi på nytt.

## Filer {#files}

### Hvor lagres notatene mine? {#where-are-my-notes-saved}

Der du lagrer dem: Washi jobber med vanlige `.md`-filer i dine egne mapper. Et nytt notat spør etter et sted første gang du trykker på <kbd>cmd-s</kbd>. Notater lagres aldri i en skjult database.

### Jeg avsluttet uten å lagre. Er teksten min borte? {#i-quit-without-saving-is-my-text-lost}

Nei. Ulagrede faner tas vare på og kommer tilbake neste gang Washi starter, også etter et krasj.

### Et notat ble endret på disken mens jeg hadde det åpent. Hva nå? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Har du ingen ulagrede endringer, laster Washi inn den nye versjonen selv. Har du det, ber en linje deg velge: **Last inn fra disk** tar filen på disken, **Behold min versjon** beholder endringene dine.

### Hvordan får jeg Washi til å åpne Markdown-filer når jeg dobbeltklikker? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klikk på **Gjør til standard** i linjen som tilbyr det, eller gå til Innstillinger → Filer → Markdown-filer.

### Hvor havner bilder når jeg slipper dem i et notat? {#where-do-pictures-go-when-i-drop-them-into-a-note}

I en `assets`-mappe ved siden av notatet, med en lenke i notatet. Notatet og bildene holder seg sammen.

### Hvordan finner jeg et notat når jeg ikke husker hvor det er? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Åpne mappen i sidepanelet, og trykk deretter på <kbd>cmd-p</kbd> for å finne notatet etter navn, eller <kbd>cmd-shift-f</kbd> for å søke i teksten i alle notatene.

### Hvor lagres innstillingene og hurtigtastene? {#where-are-the-settings-and-shortcuts-stored}

I datamappen: `~/Library/Application Support/dev.malikov.washi` på Mac, `%APPDATA%\dev.malikov.washi` på Windows og `~/.local/share/dev.malikov.washi` på Linux. Se [Datamappe](/docs/settings/#data-folder).

### Hvordan tilbakestiller jeg alle innstillinger? {#how-do-i-reset-all-settings}

Avslutt Washi, slett `settings.json` fra datamappen og start Washi igjen. Vil du bare tilbakestille hurtigtastene, bruker du **Tilbakestill alle** på Snarveier-siden i Innstillinger.

## Hurtigtaster {#shortcuts}

### Hvordan endrer jeg en hurtigtast? {#how-do-i-change-a-shortcut}

Innstillinger → Snarveier: finn kommandoen, klikk på **Endre** og trykk på de nye tastene. Se [Endre en hurtigtast](/docs/shortcuts/#change-a-shortcut).

### En hurtigtast virker ikke. {#a-shortcut-doesnt-work}

En annen app kan ta den først, eller en kommando i Washi kan bruke de samme tastene: Innstillinger → Snarveier viser «Brukes også av» for slike taster. Hurtigtaster for formatering virker ikke i kildemodus; trykk på <kbd>cmd-/</kbd> for å gå ut av den.

### F8 og F9 virker ikke på tastaturet mitt. {#f8-and-f9-dont-work-on-my-keyboard}

På mange bærbare styrer F-tastene lysstyrke og volum. Hold inne Fn mens du trykker på dem, eller gi kommandoene andre taster i Innstillinger → Snarveier: Skrivemaskinmodus og Fokusmodus. Du kan også gå ut av skrivemaskinmodus med <kbd>escape</kbd>.

## Synkronisering og Git {#sync-and-git}

### Hvordan bruker jeg de samme notatene på datamaskinen og telefonen? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Ha dem i et Git-repo og bruk [Git-synkronisering](/docs/git/), eller, mellom Apple-enheter, i iCloud Drive.

### «Git er ikke installert». Hva gjør jeg? {#git-isnt-installed-what-do-i-do}

Installer Git: på Mac kjører du `xcode-select --install` i Terminal, på Windows installerer du Git for Windows, og på Linux installerer du pakken `git`.

### «Git kunne ikke logge på fjernlageret». Hva gjør jeg? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git på denne datamaskinen har ikke tilgang til repoet ennå. Logg på én gang i en terminal, for eksempel med `gh auth login` og `gh auth setup-git`, eller sett opp en SSH-nøkkel. Se [Pålogging](/docs/git/#signing-in).

### Pull stoppet med konflikter. {#pull-stopped-with-conflicts}

Åpne notatene som er merket med `!`, behold teksten du vil ha mellom linjene `<<<<<<<` og `>>>>>>>`, slett markeringslinjene, lagre og trykk på **Fortsett**. **Avbryt** avbryter pull.

### Telefonen min laget en fil som heter «(conflict …)». {#my-phone-made-a-file-called-conflict}

Notatet ble endret på to enheter før de synkroniserte. Din versjon ble værende, og den andre ble lagret ved siden av. Sammenlign dem, behold det du vil, og slett kopien.

## Eksport og lysbilder {#export-and-slides}

### Eksport til EPUB vil laste ned noe. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument og RTF krever Pandoc, et gratis konverteringsprogram på omtrent 40 MB. Washi laster det ned én gang og beholder det. PDF, Word og HTML trenger det ikke.

### Hvordan skriver jeg ut? {#how-do-i-print}

Arkiv → Skriv ut. På Windows og Linux åpnes notatet som en PDF i systemets PDF-viser, og du skriver ut derfra.

### Hvordan gjør jeg et notat om til lysbilder? {#how-do-i-turn-a-note-into-slides}

Vis → Spill av lysbildefremvisning (<kbd>cmd-alt-p</kbd>). Linjer med `---` deler lysbildene; uten dem begynner hver `#`- og `##`-overskrift et nytt. Se [Lysbilder](/docs/slides/).

### Hvordan ser jeg foredragsnotatene under en lysbildefremvisning? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Trykk på <kbd>n</kbd>. Foredragsnotater er HTML-kommentarer på et lysbilde: `<!-- slik -->`.

## Assistent {#assistant}

### Assistenten sier at den ikke fant noen assistent. {#the-assistant-says-no-assistant-was-found}

Installer og logg på et av verktøyene Claude Code, Codex, Gemini CLI eller Ollama, og åpne Washi på nytt. Se [Assistent](/docs/assistant/).

### Sender Washi notatene mine noe sted? {#does-washi-send-my-notes-anywhere}

Bare hvis du bruker assistenten, og da bare til KI-verktøyet du har valgt, under din egen konto. Med Ollama forlater ingenting datamaskinen. Washi selv har ingen tjenere, kontoer eller sporing.

### Knappen Erstatt i assistenten virker ikke. {#the-assistants-replace-button-doesnt-work}

Teksten ble endret mens assistenten jobbet, eller notatet er i kildemodus. Trykk på <kbd>cmd-/</kbd> for å gå ut av kildemodus, eller kopier svaret og lim det inn selv.
