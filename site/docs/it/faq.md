---
title: Washi, domande e risposte: soluzioni rapide e guide
description: Risposte rapide su Washi: uscire dalle modalità, ritrovare la barra laterale, vedere il Markdown, annullare la formattazione, trovare file, sincronizzare.
nav: Domande e risposte
h1: Domande e risposte
lead: Risposte brevi alle domande più frequenti. Le abbreviazioni sono mostrate per il tuo sistema.
faq: true
---

## Qualcosa è sparito {#something-disappeared}

### Le schede, la barra laterale e la barra di stato sono sparite. Come le faccio ricomparire? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Sei in modalità macchina da scrivere. Premi <kbd>escape</kbd> o <kbd>f9</kbd> per uscirne, oppure fai clic sul pulsante discreto in alto a destra nella finestra. Vedi [Modalità macchina da scrivere](/docs/views/#typewriter-mode).

### Tutto è sbiadito tranne un paragrafo. Come torno indietro? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

È la modalità concentrazione. Premi <kbd>f8</kbd>, oppure scegli Vista → Modalità concentrazione.

### La barra laterale è sparita. Come la mostro di nuovo? {#the-sidebar-is-gone-how-do-i-show-it-again}

Premi <kbd>cmd-\</kbd>, oppure scegli Vista → Mostra o nascondi barra laterale. Se sono sparite anche le schede, premi prima <kbd>escape</kbd>.

### Vedo `#`, `**` e `|` invece della formattazione. Come torno indietro? {#i-see-and-instead-of-formatting-how-do-i-go-back}

La nota è in modalità sorgente. Premi <kbd>cmd-/</kbd> per vederla di nuovo formattata. I file che non sono Markdown, come `.txt`, `.json` o `.html`, si aprono sempre come sorgente.

### Il testo è diventato all'improvviso molto grande o molto piccolo. {#the-text-suddenly-got-very-big-or-very-small}

Premi <kbd>cmd-0</kbd> per tornare alle dimensioni reali. Per cambiare la dimensione in modo permanente, usa Impostazioni → Dimensione testo.

### Il pannello dell'assistente è d'intralcio. {#the-assistant-panel-is-in-the-way}

Premi <kbd>cmd-shift-a</kbd> per nasconderlo.

## Scrittura {#writing}

### Ho digitato `**` o `#` e voglio tenerlo come testo, non come formattazione. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Premi <kbd>cmd-z</kbd> subito dopo che è diventato formattazione: un solo annullamento riporta esattamente ciò che hai digitato.

### Come esco da un blocco di codice? {#how-do-i-get-out-of-a-code-block}

Premi <kbd>enter</kbd> sull'ultima riga vuota del blocco, oppure la freccia giù alla fine della nota.

### Come esco da una tabella? {#how-do-i-get-out-of-a-table}

Premi <kbd>cmd-enter</kbd>. Il cursore passa alla riga dopo la tabella.

### Come termino un elenco? {#how-do-i-end-a-list}

Premi <kbd>enter</kbd> su una voce vuota.

### Come vado a capo senza iniziare un nuovo paragrafo? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Premi <kbd>shift-enter</kbd>.

### Come riporto un titolo a testo normale? {#how-do-i-turn-a-heading-back-into-normal-text}

Premi <kbd>cmd-alt-0</kbd>, oppure scegli Formato → Paragrafo.

### Trattini e virgolette cambiano mentre scrivo. Come lo evito? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Disattiva Impostazioni → **Punteggiatura intelligente**. Per tenerla ma cambiare le virgolette, usa Impostazioni → **Virgolette**. Subito dopo una sostituzione, <kbd>cmd-z</kbd> la annulla in quel punto.

### Quando digito una parentesi se ne aggiunge una seconda. Come lo evito? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Disattiva Impostazioni → **Chiudi parentesi e virgolette**.

### `H~2~O` appare barrato o come testo semplice. Come ottengo il pedice? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Attiva Impostazioni → **Pedice ~x~**. All'inizio è disattivato perché GitHub legge una singola `~` come barrato.

### Come incollo senza formattazione? {#how-do-i-paste-without-formatting}

Premi <kbd>cmd-shift-v</kbd>.

### Alcune parole sono sottolineate in rosso. Come disattivo il controllo ortografico? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Disattiva Impostazioni → **Controlla ortografia**. Per accettare una parola, fai clic destro su di essa e scegli **Impara ortografia**.

### Il controllo ortografico non funziona su Linux. {#spell-checking-doesnt-work-on-linux}

Washi usa i dizionari Hunspell del sistema. Installa quelli per le tue lingue, ad esempio `sudo apt install hunspell-en-us hunspell-ru`, e riavvia Washi.

## File {#files}

### Dove vengono salvate le mie note? {#where-are-my-notes-saved}

Dove le salvi tu: Washi lavora con normali file `.md` nelle tue cartelle. Una nuova nota chiede dove salvarla la prima volta che premi <kbd>cmd-s</kbd>. Le note non vengono mai conservate in un database nascosto.

### Sono uscito senza salvare. Ho perso il testo? {#i-quit-without-saving-is-my-text-lost}

No. Le schede non salvate vengono conservate e ricompaiono al successivo avvio di Washi, anche dopo un crash.

### Una nota è cambiata sul disco mentre era aperta. Che succede? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Se non hai modifiche non salvate, Washi carica da solo la nuova versione. Se ne hai, una barra ti chiede di scegliere: **Carica dal disco** prende il file sul disco, **Mantieni la mia versione** tiene le tue modifiche.

### Come faccio ad aprire i file Markdown in Washi con un doppio clic? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Fai clic su **Imposta come predefinita** nella barra che lo propone, oppure vai in Impostazioni → File → File Markdown.

### Dove finiscono le immagini che trascino in una nota? {#where-do-pictures-go-when-i-drop-them-into-a-note}

In una cartella `assets` accanto alla nota, con un link nella nota. La nota e le sue immagini restano insieme.

### Come trovo una nota quando non ricordo dov'è? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Apri la sua cartella nella barra laterale, poi premi <kbd>cmd-p</kbd> per trovarla per nome, oppure <kbd>cmd-shift-f</kbd> per cercare nel testo di tutte le note.

### Dove sono salvate le impostazioni e le abbreviazioni? {#where-are-the-settings-and-shortcuts-stored}

Nella cartella dei dati: `~/Library/Application Support/dev.malikov.washi` su Mac, `%APPDATA%\dev.malikov.washi` su Windows e `~/.local/share/dev.malikov.washi` su Linux. Vedi [Cartella dei dati](/docs/settings/#data-folder).

### Come ripristino tutte le impostazioni? {#how-do-i-reset-all-settings}

Esci da Washi, elimina `settings.json` dalla cartella dei dati e riavvia Washi. Per ripristinare solo le abbreviazioni, usa **Ripristina tutto** nella pagina Abbreviazioni delle Impostazioni.

## Abbreviazioni {#shortcuts}

### Come modifico un'abbreviazione? {#how-do-i-change-a-shortcut}

Impostazioni → Abbreviazioni, trova il comando, fai clic su **Modifica** e premi i nuovi tasti. Vedi [Modificare un'abbreviazione](/docs/shortcuts/#change-a-shortcut).

### Un'abbreviazione non funziona. {#a-shortcut-doesnt-work}

Potrebbe intercettarla prima un'altra app, oppure un comando di Washi potrebbe usare gli stessi tasti: Impostazioni → Abbreviazioni mostra “Usata anche da” per questi tasti. Le abbreviazioni di formattazione non funzionano in modalità sorgente; premi <kbd>cmd-/</kbd> per uscirne.

### F8 e F9 non funzionano sulla mia tastiera. {#f8-and-f9-dont-work-on-my-keyboard}

Su molti portatili i tasti F controllano luminosità e volume. Tieni premuto Fn mentre li premi, oppure assegna altri tasti ai comandi in Impostazioni → Abbreviazioni: Modalità macchina da scrivere e Modalità concentrazione. Per uscire dalla modalità macchina da scrivere funziona anche <kbd>escape</kbd>.

## Sincronizzazione e Git {#sync-and-git}

### Come uso le stesse note sul computer e sul telefono? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Tienile in un repository Git e usa la [sincronizzazione Git](/docs/git/), oppure, tra dispositivi Apple, in iCloud Drive.

### “Git non è installato”. Cosa devo fare? {#git-isnt-installed-what-do-i-do}

Installa Git: su Mac esegui `xcode-select --install` nel Terminale, su Windows installa Git for Windows, su Linux installa il pacchetto `git`.

### “Git non è riuscito ad accedere al remoto”. Cosa devo fare? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git su questo computer non ha ancora accesso al repository. Accedi una volta da un terminale, ad esempio con `gh auth login` e `gh auth setup-git`, oppure configura una chiave SSH. Vedi [Accesso](/docs/git/#signing-in).

### Il Pull si è fermato per dei conflitti. {#pull-stopped-with-conflicts}

Apri le note contrassegnate con `!`, tieni il testo che vuoi tra le righe `<<<<<<<` e `>>>>>>>`, elimina le righe di marcatura, salva e premi **Continua**. **Interrompi** annulla il pull.

### Il mio telefono ha creato un file chiamato “(conflict …)”. {#my-phone-made-a-file-called-conflict}

La nota è cambiata su due dispositivi prima che si sincronizzassero. La tua versione è rimasta al suo posto e l'altra è stata salvata accanto. Confrontale, tieni ciò che vuoi ed elimina la copia.

## Esportazione e diapositive {#export-and-slides}

### L'esportazione in EPUB chiede di scaricare qualcosa. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument e RTF richiedono Pandoc, un convertitore gratuito di circa 40 MB. Washi lo scarica una volta e lo conserva. PDF, Word e HTML non ne hanno bisogno.

### Come stampo? {#how-do-i-print}

Archivio → Stampa. Su Windows e Linux la nota si apre come PDF nel visualizzatore del sistema e stampi da lì.

### Come trasformo una nota in diapositive? {#how-do-i-turn-a-note-into-slides}

Vista → Avvia presentazione (<kbd>cmd-alt-p</kbd>). Le righe con `---` separano le diapositive; se mancano, ogni titolo `#` e `##` ne inizia una. Vedi [Diapositive](/docs/slides/).

### Come vedo le note del relatore durante una presentazione? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Premi <kbd>n</kbd>. Le note del relatore sono commenti HTML su una diapositiva: `<!-- like this -->`.

## Assistente {#assistant}

### L'assistente dice che non è stato trovato nessun assistente. {#the-assistant-says-no-assistant-was-found}

Installa uno tra Claude Code, Codex, Gemini CLI o Ollama ed effettua l'accesso, poi riapri Washi. Vedi [Assistente](/docs/assistant/).

### Washi invia le mie note da qualche parte? {#does-washi-send-my-notes-anywhere}

Solo se usi l'assistente, e in quel caso solo allo strumento di IA che hai scelto, con il tuo account. Con Ollama, niente lascia il computer. Washi non ha server, account né tracciamento.

### Il pulsante Sostituisci dell'assistente non funziona. {#the-assistants-replace-button-doesnt-work}

Il testo è cambiato mentre l'assistente lavorava, oppure la nota è in modalità sorgente. Premi <kbd>cmd-/</kbd> per uscire dalla modalità sorgente, oppure copia la risposta e incollala tu.
