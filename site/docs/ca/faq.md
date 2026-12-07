---
title: Preguntes i respostes del Washi: solucions ràpides i guies
description: Respostes ràpides: sortir dels modes màquina d'escriure o concentració, recuperar la barra lateral, veure el Markdown, desfer format, fitxers, Git i més.
nav: Preguntes i respostes
h1: Preguntes i respostes
lead: Respostes breus al que més es pregunta. Les dreceres es mostren per al teu sistema.
faq: true
---

## Alguna cosa ha desaparegut {#something-disappeared}

### Han desaparegut les pestanyes, la barra lateral i la barra d'estat. Com les recupero? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Ets en mode màquina d'escriure. Prem <kbd>escape</kbd> o <kbd>f9</kbd> per sortir-ne, o fes clic al botó discret de la part superior dreta de la finestra. Consulta [Mode màquina d'escriure](/docs/views/#typewriter-mode).

### Tot el text menys un paràgraf es veu esvaït. Com ho desfaig? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

És el mode de concentració. Prem <kbd>f8</kbd> o tria Visualització → Mode de concentració.

### Ha desaparegut la barra lateral. Com la torno a mostrar? {#the-sidebar-is-gone-how-do-i-show-it-again}

Prem <kbd>cmd-\</kbd> o tria Visualització → Mostra o oculta la barra lateral. Si també han desaparegut les pestanyes, prem primer <kbd>escape</kbd>.

### Veig `#`, `**` i `|` en lloc del format. Com hi torno? {#i-see-and-instead-of-formatting-how-do-i-go-back}

La nota és en mode de codi font. Prem <kbd>cmd-/</kbd> per tornar-la a veure amb format. Els fitxers que no són Markdown, com ara `.txt`, `.json` o `.html`, sempre s'obren com a codi font.

### De sobte el text s'ha fet molt gran o molt petit. {#the-text-suddenly-got-very-big-or-very-small}

Prem <kbd>cmd-0</kbd> per tornar a la mida real. Per canviar la mida de manera permanent, ves a Configuració → Mida del text.

### El tauler de l'assistent fa nosa. {#the-assistant-panel-is-in-the-way}

Prem <kbd>cmd-shift-a</kbd> per amagar-lo.

## Escriptura {#writing}

### He escrit `**` o `#` i ho vull conservar com a text, no com a format. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Prem <kbd>cmd-z</kbd> just després que es converteixi en format: un sol desfer recupera exactament el que has escrit.

### Com surto d'un bloc de codi? {#how-do-i-get-out-of-a-code-block}

Prem <kbd>enter</kbd> a l'última línia buida del bloc, o la fletxa avall al final de la nota.

### Com surto d'una taula? {#how-do-i-get-out-of-a-table}

Prem <kbd>cmd-enter</kbd>. El cursor passa a la línia de després de la taula.

### Com acabo una llista? {#how-do-i-end-a-list}

Prem <kbd>enter</kbd> en un element buit.

### Com faig un salt de línia sense començar un paràgraf nou? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Prem <kbd>shift-enter</kbd>.

### Com torno a convertir un títol en text normal? {#how-do-i-turn-a-heading-back-into-normal-text}

Prem <kbd>cmd-alt-0</kbd> o tria Format → Paràgraf.

### Els guions i les cometes canvien mentre escric. Com ho evito? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Desactiva Configuració → **Puntuació intel·ligent**. Per mantenir-la però canviar les cometes, ves a Configuració → **Cometes**. Just després d'un canvi, <kbd>cmd-z</kbd> el desfà en aquell lloc.

### Quan escric un parèntesi se n'hi afegeix un altre. Com ho evito? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Desactiva Configuració → **Tancar parèntesis i cometes**.

### `H~2~O` es mostra ratllat o com a text normal. Com obtinc el subíndex? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Activa Configuració → **Subíndex ~x~**. D'entrada està desactivat perquè GitHub interpreta una sola `~` com a ratllat.

### Com enganxo sense format? {#how-do-i-paste-without-formatting}

Prem <kbd>cmd-shift-v</kbd>.

### Hi ha paraules subratllades en vermell. Com desactivo la correcció ortogràfica? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Desactiva Configuració → **Comprova l’ortografia**. Per acceptar una paraula, fes-hi clic amb el botó dret i tria **Aprèn l’ortografia**.

### La correcció ortogràfica no funciona a Linux. {#spell-checking-doesnt-work-on-linux}

El Washi fa servir els diccionaris Hunspell del sistema. Instal·la els dels teus idiomes, per exemple `sudo apt install hunspell-en-us hunspell-ru`, i reinicia el Washi.

## Fitxers {#files}

### On es desen les meves notes? {#where-are-my-notes-saved}

On tu les desis: el Washi treballa amb fitxers `.md` normals a les teves pròpies carpetes. Una nota nova et demana on desar-la la primera vegada que prems <kbd>cmd-s</kbd>. Les notes mai no es guarden en una base de dades oculta.

### He sortit sense desar. He perdut el text? {#i-quit-without-saving-is-my-text-lost}

No. Les pestanyes sense desar es conserven i tornen a aparèixer la propera vegada que s'inicia el Washi, fins i tot després d'una fallada.

### Una nota ha canviat al disc mentre la tenia oberta. I ara què? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Si no tens canvis sense desar, el Washi carrega la versió nova tot sol. Si en tens, una barra et demana que triïs: **Carrega des del disc** agafa el fitxer del disc, **Conserva la meva versió** conserva els teus canvis.

### Com faig que el Washi obri els fitxers Markdown amb un doble clic? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Fes clic a **Fes-la per defecte** a la barra que t'ho ofereix, o ves a Configuració → Arxius → Fitxers Markdown.

### On van les imatges que deixo anar en una nota? {#where-do-pictures-go-when-i-drop-them-into-a-note}

A una carpeta `assets` al costat de la nota, amb un enllaç a la nota. La nota i les seves imatges es mantenen juntes.

### Com trobo una nota si no recordo on és? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Obre la seva carpeta a la barra lateral i prem <kbd>cmd-p</kbd> per trobar-la pel nom, o <kbd>cmd-shift-f</kbd> per cercar al text de totes les notes.

### On es guarden la configuració i les dreceres? {#where-are-the-settings-and-shortcuts-stored}

A la carpeta de dades: `~/Library/Application Support/dev.malikov.washi` al Mac, `%APPDATA%\dev.malikov.washi` a Windows i `~/.local/share/dev.malikov.washi` a Linux. Consulta [Carpeta de dades](/docs/settings/#data-folder).

### Com restableixo tota la configuració? {#how-do-i-reset-all-settings}

Surt del Washi, elimina `settings.json` de la carpeta de dades i torna a iniciar el Washi. Per restablir només les dreceres, fes servir **Restableix-ho tot** a la pàgina Dreceres de la configuració.

## Dreceres {#shortcuts}

### Com canvio una drecera? {#how-do-i-change-a-shortcut}

Configuració → Dreceres, busca l'ordre, fes clic a **Canvia** i prem les tecles noves. Consulta [Canviar una drecera](/docs/shortcuts/#change-a-shortcut).

### Una drecera no funciona. {#a-shortcut-doesnt-work}

Potser una altra app la intercepta abans, o una ordre del Washi fa servir les mateixes tecles: Configuració → Dreceres mostra «També la fa servir» per a aquestes tecles. Les dreceres de format no funcionen en mode de codi font; prem <kbd>cmd-/</kbd> per sortir-ne.

### F8 i F9 no funcionen al meu teclat. {#f8-and-f9-dont-work-on-my-keyboard}

En molts portàtils, les tecles F controlen la brillantor i el volum. Mantén premuda la tecla Fn mentre les prems, o assigna altres tecles a les ordres a Configuració → Dreceres: Mode màquina d’escriure i Mode de concentració. Per sortir del mode màquina d'escriure, també funciona <kbd>escape</kbd>.

## Sincronització i Git {#sync-and-git}

### Com faig servir les mateixes notes a l'ordinador i al telèfon? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Desa-les en un repositori Git i fes servir la [sincronització amb Git](/docs/git/) o, entre dispositius d'Apple, a l'iCloud Drive.

### «El Git no està instal·lat». Què he de fer? {#git-isnt-installed-what-do-i-do}

Instal·la el Git: al Mac, executa `xcode-select --install` al Terminal; a Windows, instal·la Git for Windows; a Linux, instal·la el paquet `git`.

### «El Git no ha pogut iniciar la sessió al remot». Què he de fer? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

El Git d'aquest ordinador encara no té accés al repositori. Inicia la sessió una vegada en un terminal, per exemple amb `gh auth login` i `gh auth setup-git`, o configura una clau SSH. Consulta [Inici de sessió](/docs/git/#signing-in).

### El pull s'ha aturat amb conflictes. {#pull-stopped-with-conflicts}

Obre les notes marcades amb `!`, conserva el text que vulguis entre les línies `<<<<<<<` i `>>>>>>>`, elimina les línies de marca, desa i prem **Continua**. **Avorta** cancel·la el pull.

### El meu telèfon ha creat un fitxer anomenat «(conflict …)». {#my-phone-made-a-file-called-conflict}

La nota ha canviat en dos dispositius abans que se sincronitzessin. La teva versió s'ha quedat al seu lloc i l'altra s'ha desat al costat. Compara-les, queda't amb el que vulguis i elimina la còpia.

## Exportació i diapositives {#export-and-slides}

### En exportar a EPUB, em demana que baixi alguna cosa. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument i RTF necessiten Pandoc, un convertidor gratuït d'uns 40 MB. El Washi el baixa una vegada i el conserva. PDF, Word i HTML no el necessiten.

### Com imprimeixo? {#how-do-i-print}

Arxiu → Imprimeix…. A Windows i Linux, la nota s'obre com a PDF al visualitzador del sistema i s'imprimeix des d'allà.

### Com converteixo una nota en diapositives? {#how-do-i-turn-a-note-into-slides}

Visualització → Reprodueix la presentació (<kbd>cmd-alt-p</kbd>). Les línies amb `---` separen les diapositives; si no n'hi ha, cada títol `#` i `##` en comença una. Consulta [Diapositives](/docs/slides/).

### Com veig les notes de l'orador durant una presentació? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Prem <kbd>n</kbd>. Les notes de l'orador són comentaris HTML en una diapositiva: `<!-- like this -->`.

## Assistent {#assistant}

### L'assistent diu que no s'ha trobat cap assistent. {#the-assistant-says-no-assistant-was-found}

Instal·la Claude Code, Codex, Gemini CLI o Ollama i inicia-hi la sessió, i després torna a obrir el Washi. Consulta [Assistent](/docs/assistant/).

### El Washi envia les meves notes a algun lloc? {#does-washi-send-my-notes-anywhere}

Només si fas servir l'assistent, i aleshores només a l'eina d'IA que has triat, amb el teu propi compte. Amb Ollama, res no surt de l'ordinador. El Washi mateix no té servidors, ni comptes, ni rastreig.

### El botó Substitueix de l'assistent no funciona. {#the-assistants-replace-button-doesnt-work}

El text ha canviat mentre l'assistent treballava, o la nota és en mode de codi font. Prem <kbd>cmd-/</kbd> per sortir del mode de codi font, o copia la resposta i enganxa-la tu mateix.
