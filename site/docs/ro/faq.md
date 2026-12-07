---
title: Întrebări și răspunsuri despre Washi: rezolvări rapide
description: Răspunsuri rapide despre Washi: ieși din modul mașină de scris sau concentrare, readu bara laterală, vezi Markdown brut, caută fișiere, sincronizează, exportă.
nav: Întrebări și răspunsuri
h1: Întrebări și răspunsuri
lead: Răspunsuri scurte la ce se întreabă cel mai des. Scurtăturile sunt afișate pentru sistemul tău.
faq: true
---

## A dispărut ceva {#something-disappeared}

### Filele, bara laterală și bara de stare au dispărut. Cum le readuc? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Ești în modul mașină de scris. Apasă <kbd>escape</kbd> sau <kbd>f9</kbd> ca să ieși din el ori dă clic pe butonul discret din colțul din dreapta sus al ferestrei. Vezi [Modul mașină de scris](/docs/views/#typewriter-mode).

### Totul în afară de un paragraf este estompat. Cum anulez asta? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Acesta este modul concentrare. Apasă <kbd>f8</kbd> sau alege Vizualizare → Mod concentrare.

### Bara laterală a dispărut. Cum o afișez din nou? {#the-sidebar-is-gone-how-do-i-show-it-again}

Apasă <kbd>cmd-\</kbd> sau alege Vizualizare → Afișează sau ascunde bara laterală. Dacă au dispărut și filele, apasă întâi <kbd>escape</kbd>.

### Văd `#`, `**` și `|` în loc de formatare. Cum revin? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Notița este în modul sursă. Apasă <kbd>cmd-/</kbd> ca s-o vezi din nou formatată. Fișierele care nu sunt Markdown, cum ar fi `.txt`, `.json` sau `.html`, se deschid întotdeauna ca sursă.

### Textul a devenit brusc foarte mare sau foarte mic. {#the-text-suddenly-got-very-big-or-very-small}

Apasă <kbd>cmd-0</kbd> ca să revii la dimensiunea reală. Ca să schimbi dimensiunea definitiv, folosește Configurări → Dimensiune text.

### Panoul asistentului mă încurcă. {#the-assistant-panel-is-in-the-way}

Apasă <kbd>cmd-shift-a</kbd> ca să-l ascunzi.

## Scrisul {#writing}

### Am tastat `**` sau `#` și vreau să rămână text, nu formatare. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Apasă <kbd>cmd-z</kbd> imediat după ce devine formatare: o singură anulare readuce exact ce ai tastat.

### Cum ies dintr-un bloc de cod? {#how-do-i-get-out-of-a-code-block}

Apasă <kbd>enter</kbd> pe ultimul rând gol al blocului sau săgeata în jos la sfârșitul notiței.

### Cum ies dintr-un tabel? {#how-do-i-get-out-of-a-table}

Apasă <kbd>cmd-enter</kbd>. Cursorul trece pe rândul de după tabel.

### Cum închei o listă? {#how-do-i-end-a-list}

Apasă <kbd>enter</kbd> pe un element gol.

### Cum fac un rând nou fără un paragraf nou? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Apasă <kbd>shift-enter</kbd>.

### Cum transform un titlu înapoi în text normal? {#how-do-i-turn-a-heading-back-into-normal-text}

Apasă <kbd>cmd-alt-0</kbd> sau alege Format → Paragraf.

### Liniuțele și ghilimelele se schimbă când tastez. Cum opresc asta? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Dezactivează Configurări → **Punctuație inteligentă**. Ca s-o păstrezi, dar cu alte ghilimele, folosește Configurări → **Ghilimele**. Imediat după o schimbare, <kbd>cmd-z</kbd> o anulează doar în acel loc.

### O paranteză tastată adaugă încă una. Cum opresc asta? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Dezactivează Configurări → **Închide parantezele și ghilimelele**.

### `H~2~O` apare tăiat sau ca text simplu. Cum obțin indicele? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Activează Configurări → **Indice ~x~**. Inițial este dezactivat, pentru că GitHub citește un singur `~` ca tăiat.

### Cum lipesc fără formatare? {#how-do-i-paste-without-formatting}

Apasă <kbd>cmd-shift-v</kbd>.

### Cuvintele sunt subliniate cu roșu. Cum dezactivez verificarea ortografiei? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Dezactivează Configurări → **Verifică ortografia**. Ca să accepți un singur cuvânt, dă clic dreapta pe el și alege **Învață ortografia**.

### Verificarea ortografiei nu funcționează pe Linux. {#spell-checking-doesnt-work-on-linux}

Washi folosește dicționarele Hunspell ale sistemului. Instalează-le pe cele pentru limbile tale, de exemplu `sudo apt install hunspell-en-us hunspell-ru`, și repornește Washi.

## Fișiere {#files}

### Unde sunt salvate notițele mele? {#where-are-my-notes-saved}

Acolo unde le salvezi: Washi lucrează cu fișiere `.md` obișnuite, în propriile tale dosare. O notiță nouă îți cere un loc prima dată când apeși <kbd>cmd-s</kbd>. Notițele nu sunt păstrate niciodată într-o bază de date ascunsă.

### Am închis fără să salvez. Mi s-a pierdut textul? {#i-quit-without-saving-is-my-text-lost}

Nu. Filele nesalvate sunt păstrate și revin la următoarea pornire a Washi, chiar și după o cădere.

### O notiță s-a schimbat pe disc cât timp o aveam deschisă. Ce fac? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Dacă nu ai modificări nesalvate, Washi încarcă singur noua versiune. Dacă ai, o bară îți cere să alegi: **Încarcă de pe disc** ia fișierul de pe disc, **Păstrează versiunea mea** îți păstrează modificările.

### Cum fac ca Washi să deschidă fișierele Markdown la dublu clic? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Apasă **Setează ca implicită** în bara care îți propune asta sau mergi la Configurări → Fișiere → Fișiere Markdown.

### Unde ajung imaginile pe care le trag într-o notiță? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Într-un dosar `assets` de lângă notiță, cu un link în notiță. Notița și imaginile ei rămân împreună.

### Cum găsesc o notiță când nu-mi amintesc unde este? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Deschide-i dosarul în bara laterală, apoi apasă <kbd>cmd-p</kbd> ca s-o găsești după nume sau <kbd>cmd-shift-f</kbd> ca să cauți în textul tuturor notițelor.

### Unde sunt stocate configurările și scurtăturile? {#where-are-the-settings-and-shortcuts-stored}

În dosarul de date: `~/Library/Application Support/dev.malikov.washi` pe Mac, `%APPDATA%\dev.malikov.washi` pe Windows și `~/.local/share/dev.malikov.washi` pe Linux. Vezi [Dosarul de date](/docs/settings/#data-folder).

### Cum resetez toate configurările? {#how-do-i-reset-all-settings}

Închide Washi, șterge `settings.json` din dosarul de date și pornește din nou Washi. Ca să resetezi doar scurtăturile, folosește **Resetează tot** pe pagina Scurtături din Configurări.

## Scurtături {#shortcuts}

### Cum modific o scurtătură? {#how-do-i-change-a-shortcut}

Configurări → Scurtături, găsește comanda, apasă **Modifică** și apasă noile taste. Vezi [Modifică o scurtătură](/docs/shortcuts/#change-a-shortcut).

### O scurtătură nu funcționează. {#a-shortcut-doesnt-work}

Poate că o altă aplicație o preia prima sau o comandă Washi folosește aceleași taste: Configurări → Scurtături arată „Folosită și de” pentru astfel de taste. Scurtăturile de formatare nu funcționează în modul sursă; apasă <kbd>cmd-/</kbd> ca să ieși din el.

### F8 și F9 nu funcționează pe tastatura mea. {#f8-and-f9-dont-work-on-my-keyboard}

Pe multe laptopuri, tastele F controlează luminozitatea și volumul. Ține apăsat Fn când le apeși sau dă comenzilor alte taste în Configurări → Scurtături: Mod mașină de scris și Mod concentrare. Ca să ieși din modul mașină de scris, merge și <kbd>escape</kbd>.

## Sincronizare și Git {#sync-and-git}

### Cum folosesc aceleași notițe pe computer și pe telefon? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Păstrează-le într-un depozit Git și folosește [sincronizarea Git](/docs/git/) sau, între dispozitive Apple, în iCloud Drive.

### „Git nu este instalat”. Ce fac? {#git-isnt-installed-what-do-i-do}

Instalează Git: pe Mac rulează `xcode-select --install` în Terminal, pe Windows instalează Git for Windows, pe Linux instalează pachetul `git`.

### „Git nu s-a putut autentifica la depozitul remote”. Ce fac? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git de pe acest computer nu are încă acces la depozit. Autentifică-te o dată într-un terminal, de exemplu cu `gh auth login` și `gh auth setup-git`, sau configurează o cheie SSH. Vezi [Autentificarea](/docs/git/#signing-in).

### Pull s-a oprit cu conflicte. {#pull-stopped-with-conflicts}

Deschide notițele marcate cu `!`, păstrează textul dorit dintre rândurile `<<<<<<<` și `>>>>>>>`, șterge rândurile de marcaj, salvează și apasă **Continuă**. **Abandonează** anulează pull-ul.

### Telefonul meu a creat un fișier numit „(conflict …)”. {#my-phone-made-a-file-called-conflict}

Notița s-a schimbat pe două dispozitive înainte ca ele să se sincronizeze. Versiunea ta a rămas pe loc, iar cealaltă a fost salvată lângă ea. Compară-le, păstrează ce vrei și șterge copia.

## Export și diapozitive {#export-and-slides}

### Exportul în EPUB cere să descarc ceva. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument și RTF au nevoie de Pandoc, un convertor gratuit de aproximativ 40 MB. Washi îl descarcă o dată și îl păstrează. PDF, Word și HTML nu au nevoie de el.

### Cum tipăresc? {#how-do-i-print}

Fișier → Tipărește. Pe Windows și Linux, notița se deschide ca PDF în vizualizatorul sistemului și tipărești de acolo.

### Cum transform o notiță în diapozitive? {#how-do-i-turn-a-note-into-slides}

Vizualizare → Pornește prezentarea (<kbd>cmd-alt-p</kbd>). Rândurile cu `---` despart diapozitivele; fără ele, fiecare titlu `#` și `##` începe unul. Vezi [Diapozitive](/docs/slides/).

### Cum îmi văd notele pentru prezentator în timpul prezentării? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Apasă <kbd>n</kbd>. Notele pentru prezentator sunt comentarii HTML pe un diapozitiv: `<!-- like this -->`.

## Asistent {#assistant}

### Asistentul spune că nu a găsit niciun asistent. {#the-assistant-says-no-assistant-was-found}

Instalează unul dintre Claude Code, Codex, Gemini CLI sau Ollama, autentifică-te în el, apoi redeschide Washi. Vezi [Asistent](/docs/assistant/).

### Washi îmi trimite notițele undeva? {#does-washi-send-my-notes-anywhere}

Doar dacă folosești asistentul și atunci doar la instrumentul AI pe care l-ai ales, în propriul tău cont. Cu Ollama, nimic nu părăsește computerul. Washi în sine nu are servere, conturi sau urmărire.

### Butonul Înlocuiește al asistentului nu funcționează. {#the-assistants-replace-button-doesnt-work}

Textul s-a schimbat cât timp asistentul lucra sau notița este în modul sursă. Apasă <kbd>cmd-/</kbd> ca să ieși din modul sursă sau copiază răspunsul și lipește-l singur.
