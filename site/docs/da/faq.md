---
title: Spørgsmål og svar om Washi: hurtige løsninger og vejledning
description: Hurtige svar om Washi: forlad skrivemaskine- eller fokustilstand, få sidepanelet tilbage, se rå Markdown, fortryd formatering, find filer, eksportér m.m.
nav: Spørgsmål og svar
h1: Spørgsmål og svar
lead: Korte svar på det, folk oftest spørger om. Genvejene vises for dit system.
faq: true
---

## Noget er forsvundet {#something-disappeared}

### Fanerne, sidepanelet og statuslinjen er væk. Hvordan får jeg dem tilbage? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Du er i skrivemaskinetilstand. Tryk på <kbd>escape</kbd> eller <kbd>f9</kbd> for at forlade den, eller klik på den svagt synlige knap øverst til højre i vinduet. Se [Skrivemaskinetilstand](/docs/views/#typewriter-mode).

### Alt undtagen ét afsnit er nedtonet. Hvordan slår jeg det fra? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Det er fokustilstand. Tryk på <kbd>f8</kbd>, eller vælg Oversigt → Fokustilstand.

### Sidepanelet er væk. Hvordan viser jeg det igen? {#the-sidebar-is-gone-how-do-i-show-it-again}

Tryk på <kbd>cmd-\</kbd>, eller vælg Oversigt → Vis eller skjul indholdsoversigt. Hvis fanerne også er væk, så tryk først på <kbd>escape</kbd>.

### Jeg ser `#`, `**` og `|` i stedet for formatering. Hvordan kommer jeg tilbage? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Noten vises som kildetekst. Tryk på <kbd>cmd-/</kbd> for at se den formateret igen. Filer, der ikke er Markdown, fx `.txt`, `.json` eller `.html`, åbnes altid som kildetekst.

### Teksten blev pludselig meget stor eller meget lille. {#the-text-suddenly-got-very-big-or-very-small}

Tryk på <kbd>cmd-0</kbd> for at vende tilbage til den faktiske størrelse. Brug Indstillinger → Tekststørrelse for at ændre størrelsen varigt.

### Assistentpanelet er i vejen. {#the-assistant-panel-is-in-the-way}

Tryk på <kbd>cmd-shift-a</kbd> for at skjule det.

## Skrivning {#writing}

### Jeg skrev `**` eller `#` og vil beholde det som tekst, ikke formatering. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Tryk på <kbd>cmd-z</kbd>, lige efter det er blevet til formatering: én fortrydelse henter præcis det tilbage, du skrev.

### Hvordan kommer jeg ud af en kodeblok? {#how-do-i-get-out-of-a-code-block}

Tryk på <kbd>enter</kbd> på blokkens tomme sidste linje eller på pil ned i slutningen af noten.

### Hvordan kommer jeg ud af en tabel? {#how-do-i-get-out-of-a-table}

Tryk på <kbd>cmd-enter</kbd>. Markøren flytter til linjen efter tabellen.

### Hvordan afslutter jeg en liste? {#how-do-i-end-a-list}

Tryk på <kbd>enter</kbd> på et tomt punkt.

### Hvordan laver jeg et linjeskift uden et nyt afsnit? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Tryk på <kbd>shift-enter</kbd>.

### Hvordan gør jeg en overskrift til almindelig tekst igen? {#how-do-i-turn-a-heading-back-into-normal-text}

Tryk på <kbd>cmd-alt-0</kbd>, eller vælg Format → Afsnit.

### Tankestreger og anførselstegn ændres, mens jeg skriver. Hvordan stopper jeg det? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Slå Indstillinger → **Smart tegnsætning** fra. Vil du beholde den, men ændre anførselstegnene, så brug Indstillinger → **Anførselstegn**. Lige efter en ændring fortryder <kbd>cmd-z</kbd> den på det ene sted.

### Når jeg skriver en parentes, kommer der en ekstra. Hvordan stopper jeg det? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Slå Indstillinger → **Luk parenteser og anførselstegn** fra.

### `H~2~O` vises som gennemstreget eller som almindelig tekst. Hvordan får jeg sænket skrift? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Slå Indstillinger → **Sænket skrift ~x~** til. Den er slået fra fra start, fordi GitHub læser en enkelt `~` som gennemstregning.

### Hvordan indsætter jeg uden formatering? {#how-do-i-paste-without-formatting}

Tryk på <kbd>cmd-shift-v</kbd>.

### Ord er understreget med rødt. Hvordan slår jeg stavekontrol fra? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Slå Indstillinger → **Kontroller stavning** fra. Vil du godkende et enkelt ord, så højreklik på det og vælg **Lær stavning**.

### Stavekontrol virker ikke på Linux. {#spell-checking-doesnt-work-on-linux}

Washi bruger systemets Hunspell-ordbøger. Installer dem til dine sprog, for eksempel `sudo apt install hunspell-en-us hunspell-ru`, og genstart Washi.

## Filer {#files}

### Hvor gemmes mine noter? {#where-are-my-notes-saved}

Hvor du gemmer dem: Washi arbejder med almindelige `.md`-filer i dine egne mapper. En ny note spørger om en placering, første gang du trykker på <kbd>cmd-s</kbd>. Noter gemmes aldrig i en skjult database.

### Jeg afsluttede uden at gemme. Er min tekst tabt? {#i-quit-without-saving-is-my-text-lost}

Nej. Ikke-gemte faner bevares og kommer tilbage, næste gang Washi starter, også efter et nedbrud.

### En note blev ændret på disken, mens jeg havde den åben. Hvad nu? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Hvis du ikke har ikke-gemte ændringer, indlæser Washi selv den nye version. Hvis du har, beder en bjælke dig vælge: **Indlæs fra disk** tager filen på disken, **Behold min version** beholder dine ændringer.

### Hvordan får jeg Washi til at åbne Markdown-filer ved dobbeltklik? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klik på **Gør til standard** i bjælken, der tilbyder det, eller gå til Indstillinger → Filer → Markdown-filer.

### Hvor havner billeder, når jeg slipper dem i en note? {#where-do-pictures-go-when-i-drop-them-into-a-note}

I en `assets`-mappe ved siden af noten, med et link i noten. Din note og dens billeder holdes samlet.

### Hvordan finder jeg en note, når jeg ikke kan huske, hvor den er? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Åbn dens mappe i sidepanelet, og tryk derefter på <kbd>cmd-p</kbd> for at finde den efter navn eller <kbd>cmd-shift-f</kbd> for at søge i teksten i alle noter.

### Hvor gemmes indstillinger og genveje? {#where-are-the-settings-and-shortcuts-stored}

I datamappen: `~/Library/Application Support/dev.malikov.washi` på Mac, `%APPDATA%\dev.malikov.washi` på Windows og `~/.local/share/dev.malikov.washi` på Linux. Se [Datamappe](/docs/settings/#data-folder).

### Hvordan nulstiller jeg alle indstillinger? {#how-do-i-reset-all-settings}

Afslut Washi, slet `settings.json` i datamappen, og start Washi igen. Hvis du kun vil nulstille genveje, så brug **Nulstil alle** på siden Genveje i Indstillinger.

## Genveje {#shortcuts}

### Hvordan ændrer jeg en genvej? {#how-do-i-change-a-shortcut}

Indstillinger → Genveje: find kommandoen, klik på **Skift**, og tryk på de nye taster. Se [Skift en genvej](/docs/shortcuts/#change-a-shortcut).

### En genvej virker ikke. {#a-shortcut-doesnt-work}

En anden app tager den måske først, eller en kommando i Washi bruger de samme taster: Indstillinger → Genveje viser »Bruges også af« ved sådanne taster. Formateringsgenveje virker ikke i kildetekst; tryk på <kbd>cmd-/</kbd> for at forlade den.

### F8 og F9 virker ikke på mit tastatur. {#f8-and-f9-dont-work-on-my-keyboard}

På mange bærbare styrer F-tasterne lysstyrke og lydstyrke. Hold Fn nede, mens du trykker på dem, eller giv kommandoerne andre taster under Indstillinger → Genveje: Skrivemaskinetilstand og Fokustilstand. Du kan også forlade skrivemaskinetilstand med <kbd>escape</kbd>.

## Synkronisering og Git {#sync-and-git}

### Hvordan bruger jeg de samme noter på min computer og min telefon? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Gem dem i et Git-repository, og brug [Git-synkronisering](/docs/git/), eller gem dem i iCloud Drive mellem Apple-enheder.

### »Git er ikke installeret«. Hvad gør jeg? {#git-isnt-installed-what-do-i-do}

Installer Git: på Mac kører du `xcode-select --install` i Terminal, på Windows installerer du Git for Windows, og på Linux installerer du pakken `git`.

### »Git kunne ikke logge ind på fjernlageret«. Hvad gør jeg? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git på denne computer har endnu ikke adgang til repositoryet. Log ind én gang i en terminal, for eksempel med `gh auth login` og `gh auth setup-git`, eller opsæt en SSH-nøgle. Se [Log ind](/docs/git/#signing-in).

### Pull stoppede med konflikter. {#pull-stopped-with-conflicts}

Åbn noterne markeret med `!`, behold den tekst, du vil have, mellem linjerne `<<<<<<<` og `>>>>>>>`, slet markeringslinjerne, gem, og tryk på **Fortsæt**. **Afbryd** annullerer Pull.

### Min telefon har lavet en fil, der hedder »(conflict …)«. {#my-phone-made-a-file-called-conflict}

Noten blev ændret på to enheder, før de blev synkroniseret. Din version blev, hvor den var, og den anden blev gemt ved siden af. Sammenlign dem, behold det, du vil have, og slet kopien.

## Eksport og dias {#export-and-slides}

### Eksport til EPUB vil hente noget. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument og RTF kræver Pandoc, et gratis konverteringsprogram på ca. 40 MB. Washi henter det én gang og gemmer det. PDF, Word og HTML kræver det ikke.

### Hvordan udskriver jeg? {#how-do-i-print}

Arkiv → Udskriv. På Windows og Linux åbnes noten som PDF i systemets fremviser, og du udskriver derfra.

### Hvordan gør jeg en note til dias? {#how-do-i-turn-a-note-into-slides}

Oversigt → Afspil præsentation (<kbd>cmd-alt-p</kbd>). Linjer med `---` deler diasene; uden dem starter hver overskrift med `#` og `##` et nyt. Se [Dias](/docs/slides/).

### Hvordan ser jeg mine talernoter under en præsentation? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Tryk på <kbd>n</kbd>. Talernoter er HTML-kommentarer på et dias: `<!-- like this -->`.

## Assistent {#assistant}

### Assistenten siger, at der ikke blev fundet nogen assistent. {#the-assistant-says-no-assistant-was-found}

Installer og log ind på et af Claude Code, Codex, Gemini CLI eller Ollama, og åbn derefter Washi igen. Se [Assistent](/docs/assistant/).

### Sender Washi mine noter nogen steder hen? {#does-washi-send-my-notes-anywhere}

Kun hvis du bruger assistenten, og så kun til det AI-værktøj, du har valgt, under din egen konto. Med Ollama forlader intet computeren. Washi selv har ingen servere, konti eller sporing.

### Assistentens knap Erstat virker ikke. {#the-assistants-replace-button-doesnt-work}

Teksten blev ændret, mens assistenten arbejdede, eller noten vises som kildetekst. Tryk på <kbd>cmd-/</kbd> for at forlade kildetekst, eller kopier svaret og indsæt det selv.
