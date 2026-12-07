---
title: Frågor och svar om Washi: snabba lösningar och tips
description: Snabba svar om Washi: lämna skrivmaskins- eller fokusläget, få tillbaka sidofältet, se rå Markdown, ångra formatering, hitta filer, synka, exportera med mera.
nav: Frågor och svar
h1: Frågor och svar
lead: Korta svar på det som folk frågar mest. Kortkommandona visas för ditt system.
faq: true
---

## Något har försvunnit {#something-disappeared}

### Flikarna, sidofältet och statusfältet är borta. Hur får jag tillbaka dem? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Du är i skrivmaskinsläget. Tryck på <kbd>escape</kbd> eller <kbd>f9</kbd> för att lämna det, eller klicka på den svagt synliga knappen uppe till höger i fönstret. Se [Skrivmaskinsläge](/docs/views/#typewriter-mode).

### Allt utom ett stycke är blekt. Hur ändrar jag tillbaka? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Det är fokusläget. Tryck på <kbd>f8</kbd> eller välj Innehåll → Fokusläge.

### Sidofältet är borta. Hur visar jag det igen? {#the-sidebar-is-gone-how-do-i-show-it-again}

Tryck på <kbd>cmd-\</kbd> eller välj Innehåll → Visa eller göm sidofält. Om flikarna också är borta trycker du först på <kbd>escape</kbd>.

### Jag ser `#`, `**` och `|` i stället för formatering. Hur går jag tillbaka? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Anteckningen är i källkodsläget. Tryck på <kbd>cmd-/</kbd> för att se den formaterad igen. Filer som inte är Markdown, till exempel `.txt`, `.json` eller `.html`, öppnas alltid som källkod.

### Texten blev plötsligt väldigt stor eller väldigt liten. {#the-text-suddenly-got-very-big-or-very-small}

Tryck på <kbd>cmd-0</kbd> för att gå tillbaka till verklig storlek. Om du vill ändra storleken permanent använder du Inställningar → Textstorlek.

### Assistentpanelen är i vägen. {#the-assistant-panel-is-in-the-way}

Tryck på <kbd>cmd-shift-a</kbd> för att dölja den.

## Skriva {#writing}

### Jag skrev `**` eller `#` och vill behålla det som text, inte formatering. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Tryck på <kbd>cmd-z</kbd> direkt efter att det har blivit formatering: en ångring ger tillbaka exakt det du skrev.

### Hur kommer jag ut ur ett kodblock? {#how-do-i-get-out-of-a-code-block}

Tryck på <kbd>enter</kbd> på blockets tomma sista rad, eller på nedåtpilen i slutet av anteckningen.

### Hur kommer jag ut ur en tabell? {#how-do-i-get-out-of-a-table}

Tryck på <kbd>cmd-enter</kbd>. Markören flyttas till raden efter tabellen.

### Hur avslutar jag en lista? {#how-do-i-end-a-list}

Tryck på <kbd>enter</kbd> på en tom punkt.

### Hur gör jag en radbrytning utan att börja ett nytt stycke? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Tryck på <kbd>shift-enter</kbd>.

### Hur gör jag om en rubrik till vanlig text? {#how-do-i-turn-a-heading-back-into-normal-text}

Tryck på <kbd>cmd-alt-0</kbd> eller välj Format → Stycke.

### Tankstreck och citattecken ändras medan jag skriver. Hur stänger jag av det? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Stäng av Inställningar → **Smart interpunktion**. Om du vill behålla funktionen men byta citattecken använder du Inställningar → **Citattecken**. Direkt efter en ändring ångrar <kbd>cmd-z</kbd> den på just det stället.

### När jag skriver en parentes läggs en till. Hur stänger jag av det? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Stäng av Inställningar → **Stäng parenteser och citattecken**.

### `H~2~O` visas som genomstruken eller som vanlig text. Hur får jag nedsänkt text? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Slå på Inställningar → **Nedsänkt ~x~**. Den är av från början eftersom GitHub läser ett enskilt `~` som genomstrykning.

### Hur klistrar jag in utan formatering? {#how-do-i-paste-without-formatting}

Tryck på <kbd>cmd-shift-v</kbd>.

### Ord är understrukna med rött. Hur stänger jag av stavningskontrollen? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Stäng av Inställningar → **Kontrollera stavning**. Om du vill godkänna ett enskilt ord högerklickar du på det och väljer **Lär in stavning**.

### Stavningskontrollen fungerar inte på Linux. {#spell-checking-doesnt-work-on-linux}

Washi använder systemets Hunspell-ordlistor. Installera dem för dina språk, till exempel `sudo apt install hunspell-en-us hunspell-ru`, och starta om Washi.

## Filer {#files}

### Var sparas mina anteckningar? {#where-are-my-notes-saved}

Där du sparar dem: Washi arbetar med vanliga `.md`-filer i dina egna mappar. En ny anteckning frågar efter en plats första gången du trycker på <kbd>cmd-s</kbd>. Anteckningar sparas aldrig i en dold databas.

### Jag avslutade utan att spara. Är texten förlorad? {#i-quit-without-saving-is-my-text-lost}

Nej. Osparade flikar sparas och kommer tillbaka nästa gång Washi startar, även efter en krasch.

### En anteckning ändrades på disken medan jag hade den öppen. Vad nu? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Om du inte har några osparade ändringar läser Washi in den nya versionen av sig självt. Om du har det ber ett fält dig välja: **Läs in från disk** tar filen på disken, **Behåll min version** behåller dina ändringar.

### Hur får jag Washi att öppna Markdown-filer vid dubbelklick? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klicka på **Gör till standard** i fältet som erbjuder det, eller gå till Inställningar → Filer → Markdown-filer.

### Var hamnar bilder som jag släpper i en anteckning? {#where-do-pictures-go-when-i-drop-them-into-a-note}

I en `assets`-mapp bredvid anteckningen, med en länk i anteckningen. Anteckningen och dess bilder håller ihop.

### Hur hittar jag en anteckning när jag inte minns var den ligger? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Öppna dess mapp i sidofältet och tryck sedan på <kbd>cmd-p</kbd> för att hitta den via namnet, eller <kbd>cmd-shift-f</kbd> för att söka i texten i alla anteckningar.

### Var sparas inställningar och kortkommandon? {#where-are-the-settings-and-shortcuts-stored}

I datamappen: `~/Library/Application Support/dev.malikov.washi` på Mac, `%APPDATA%\dev.malikov.washi` på Windows och `~/.local/share/dev.malikov.washi` på Linux. Se [Datamapp](/docs/settings/#data-folder).

### Hur återställer jag alla inställningar? {#how-do-i-reset-all-settings}

Avsluta Washi, radera `settings.json` i datamappen och starta Washi igen. Om du bara vill återställa kortkommandona använder du **Återställ alla** på sidan Kortkommandon i Inställningar.

## Kortkommandon {#shortcuts}

### Hur ändrar jag ett kortkommando? {#how-do-i-change-a-shortcut}

Inställningar → Kortkommandon, leta upp kommandot, klicka på **Ändra** och tryck på de nya tangenterna. Se [Ändra ett kortkommando](/docs/shortcuts/#change-a-shortcut).

### Ett kortkommando fungerar inte. {#a-shortcut-doesnt-work}

En annan app kan ta det först, eller så använder ett kommando i Washi samma tangenter: Inställningar → Kortkommandon visar ”Används även av” för sådana tangenter. Kortkommandon för formatering fungerar inte i källkodsläget; tryck på <kbd>cmd-/</kbd> för att lämna det.

### F8 och F9 fungerar inte på mitt tangentbord. {#f8-and-f9-dont-work-on-my-keyboard}

På många bärbara datorer styr F-tangenterna ljusstyrka och volym. Håll ned Fn medan du trycker på dem, eller ge kommandona andra tangenter i Inställningar → Kortkommandon: Skrivmaskinsläge och Fokusläge. Du kan också lämna skrivmaskinsläget med <kbd>escape</kbd>.

## Synk och Git {#sync-and-git}

### Hur använder jag samma anteckningar på datorn och telefonen? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Förvara dem i ett Git-arkiv och använd [Git-synk](/docs/git/), eller, mellan Apple-enheter, i iCloud Drive.

### ”Git är inte installerat”. Vad gör jag? {#git-isnt-installed-what-do-i-do}

Installera Git: på Mac kör du `xcode-select --install` i Terminal, på Windows installerar du Git for Windows och på Linux installerar du paketet `git`.

### ”Git kunde inte logga in på fjärrförrådet”. Vad gör jag? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git på den här datorn har ännu ingen åtkomst till arkivet. Logga in en gång i en terminal, till exempel med `gh auth login` och `gh auth setup-git`, eller ställ in en SSH-nyckel. Se [Logga in](/docs/git/#signing-in).

### Pull stoppades av konflikter. {#pull-stopped-with-conflicts}

Öppna anteckningarna som är markerade med `!`, behåll texten du vill ha mellan raderna `<<<<<<<` och `>>>>>>>`, radera markeringsraderna, spara och tryck på **Fortsätt**. **Avbryt** avbryter Pull.

### Min telefon skapade en fil som heter ”(conflict …)”. {#my-phone-made-a-file-called-conflict}

Anteckningen ändrades på två enheter innan de synkades. Din version stannade kvar och den andra sparades bredvid. Jämför dem, behåll det du vill ha och radera kopian.

## Export och bildspel {#export-and-slides}

### Export till EPUB vill hämta något. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument och RTF kräver Pandoc, ett gratis konverteringsprogram på cirka 40 MB. Washi hämtar det en gång och sparar det. PDF, Word och HTML behöver det inte.

### Hur skriver jag ut? {#how-do-i-print}

Arkiv → Skriv ut. På Windows och Linux öppnas anteckningen som PDF i systemets visare, och du skriver ut därifrån.

### Hur gör jag ett bildspel av en anteckning? {#how-do-i-turn-a-note-into-slides}

Innehåll → Spela upp bildspel (<kbd>cmd-alt-p</kbd>). Rader med `---` delar upp bilderna; utan dem börjar varje rubrik med `#` och `##` en ny bild. Se [Bildspel](/docs/slides/).

### Hur ser jag mina talaranteckningar under ett bildspel? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Tryck på <kbd>n</kbd>. Talaranteckningar är HTML-kommentarer på en bild: `<!-- like this -->`.

## Assistent {#assistant}

### Assistenten säger att ingen assistent hittades. {#the-assistant-says-no-assistant-was-found}

Installera och logga in i något av Claude Code, Codex, Gemini CLI eller Ollama, och öppna sedan Washi igen. Se [Assistent](/docs/assistant/).

### Skickar Washi mina anteckningar någonstans? {#does-washi-send-my-notes-anywhere}

Bara om du använder assistenten, och då bara till AI-verktyget du har valt, under ditt eget konto. Med Ollama lämnar inget datorn. Washi har själv inga servrar, inga konton och ingen spårning.

### Assistentens Ersätt-knapp fungerar inte. {#the-assistants-replace-button-doesnt-work}

Texten ändrades medan assistenten arbetade, eller så är anteckningen i källkodsläget. Tryck på <kbd>cmd-/</kbd> för att lämna källkodsläget, eller kopiera svaret och klistra in det själv.
