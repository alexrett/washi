---
title: Washi pitanja i odgovori: brza rješenja i upute
description: Brzi odgovori za Washi: izlaz iz načina pisaćeg stroja ili fokusa, vraćanje rubnog stupca, sirovi Markdown, poništavanje oblikovanja, sinkronizacija, izvoz.
nav: Pitanja i odgovori
h1: Pitanja i odgovori
lead: Kratki odgovori na najčešća pitanja. Prečaci su prikazani za vaš sustav.
faq: true
---

## Nešto je nestalo {#something-disappeared}

### Nestali su kartice, rubni stupac i traka stanja. Kako ih vratiti? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Uključen je način pisaćeg stroja. Pritisnite <kbd>escape</kbd> ili <kbd>f9</kbd> da izađete iz njega ili kliknite diskretan gumb u gornjem desnom kutu prozora. Pogledajte [Način pisaćeg stroja](/docs/views/#typewriter-mode).

### Sve osim jednog odlomka je izblijedjelo. Kako to poništiti? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

To je način fokusa. Pritisnite <kbd>f8</kbd> ili odaberite Prikaz → Način fokusa.

### Rubni stupac je nestao. Kako ga ponovno prikazati? {#the-sidebar-is-gone-how-do-i-show-it-again}

Pritisnite <kbd>cmd-\</kbd> ili odaberite Prikaz → Prikaži ili sakrij rubni stupac. Ako su nestale i kartice, najprije pritisnite <kbd>escape</kbd>.

### Umjesto oblikovanja vidim `#`, `**` i `|`. Kako se vratiti? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Bilješka je u načinu izvornog koda. Pritisnite <kbd>cmd-/</kbd> da je ponovno vidite oblikovanu. Datoteke koje nisu Markdown, poput `.txt`, `.json` ili `.html`, uvijek se otvaraju kao izvorni kod.

### Tekst je odjednom postao jako velik ili jako malen. {#the-text-suddenly-got-very-big-or-very-small}

Pritisnite <kbd>cmd-0</kbd> za povratak na stvarnu veličinu. Za trajnu promjenu veličine upotrijebite Postavke → Veličina teksta.

### Ploča asistenta smeta. {#the-assistant-panel-is-in-the-way}

Pritisnite <kbd>cmd-shift-a</kbd> da je sakrijete.

## Pisanje {#writing}

### Kako `**` ili `#` zadržati kao tekst, a ne kao oblikovanje? {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Pritisnite <kbd>cmd-z</kbd> odmah nakon što se pretvori u oblikovanje: jedno poništavanje vraća točno ono što ste upisali.

### Kako izaći iz bloka koda? {#how-do-i-get-out-of-a-code-block}

Pritisnite <kbd>enter</kbd> u praznom posljednjem retku bloka ili strelicu dolje na kraju bilješke.

### Kako izaći iz tablice? {#how-do-i-get-out-of-a-table}

Pritisnite <kbd>cmd-enter</kbd>. Kursor prelazi u redak ispod tablice.

### Kako završiti popis? {#how-do-i-end-a-list}

Pritisnite <kbd>enter</kbd> na praznoj stavci.

### Kako prijeći u novi redak bez novog odlomka? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Pritisnite <kbd>shift-enter</kbd>.

### Kako naslov vratiti u običan tekst? {#how-do-i-turn-a-heading-back-into-normal-text}

Pritisnite <kbd>cmd-alt-0</kbd> ili odaberite Format → Odlomak.

### Crtice i navodnici mijenjaju se dok tipkam. Kako to zaustaviti? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Isključite Postavke → **Pametna interpunkcija**. Ako je želite zadržati, a promijeniti navodnike, upotrijebite Postavke → **Navodnici**. Odmah nakon promjene <kbd>cmd-z</kbd> je poništava na tom jednom mjestu.

### Kad upišem zagradu, dodaje se i druga. Kako to zaustaviti? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Isključite Postavke → **Zatvaranje zagrada i navodnika**.

### `H~2~O` prikazuje se precrtano ili kao običan tekst. Kako dobiti donji indeks? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Uključite Postavke → **Donji indeks ~x~**. Isprva je isključen jer GitHub jednu `~` čita kao precrtano.

### Kako zalijepiti bez oblikovanja? {#how-do-i-paste-without-formatting}

Pritisnite <kbd>cmd-shift-v</kbd>.

### Riječi su podcrtane crveno. Kako isključiti provjeru pravopisa? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Isključite Postavke → **Provjeravaj pravopis**. Da prihvatite jednu riječ, kliknite je desnom tipkom i odaberite **Nauči pravopis**.

### Provjera pravopisa ne radi na Linuxu. {#spell-checking-doesnt-work-on-linux}

Washi koristi sistemske rječnike Hunspell. Instalirajte rječnike za svoje jezike, na primjer `sudo apt install hunspell-en-us hunspell-ru`, i ponovno pokrenite Washi.

## Datoteke {#files}

### Gdje se spremaju moje bilješke? {#where-are-my-notes-saved}

Ondje gdje ih spremite: Washi radi s običnim `.md` datotekama u vašim mapama. Nova bilješka traži mjesto kad prvi put pritisnete <kbd>cmd-s</kbd>. Bilješke se nikad ne čuvaju u skrivenoj bazi podataka.

### Aplikacija je zatvorena bez spremanja. Je li tekst izgubljen? {#i-quit-without-saving-is-my-text-lost}

Nije. Nespremljene kartice čuvaju se i vraćaju pri sljedećem pokretanju Washija, čak i nakon rušenja.

### Bilješka se promijenila na disku dok je bila otvorena. Što sad? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Ako nemate nespremljenih izmjena, Washi sam učitava novu verziju. Ako ih imate, traka traži da odaberete: **Učitaj s diska** uzima datoteku s diska, **Zadrži moju verziju** zadržava vaše izmjene.

### Kako postići da Washi otvara Markdown datoteke dvostrukim klikom? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Kliknite **Postavi kao zadano** na traci koja to nudi ili otvorite Postavke → Datoteke → Markdown datoteke.

### Kamo idu slike koje ispustim u bilješku? {#where-do-pictures-go-when-i-drop-them-into-a-note}

U mapu `assets` pokraj bilješke, s poveznicom u bilješci. Bilješka i njezine slike ostaju zajedno.

### Kako pronaći bilješku kad se ne sjećam gdje je? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Otvorite njezinu mapu u rubnom stupcu, zatim pritisnite <kbd>cmd-p</kbd> da je pronađete po nazivu ili <kbd>cmd-shift-f</kbd> da pretražite tekst svih bilježaka.

### Gdje se čuvaju postavke i prečaci? {#where-are-the-settings-and-shortcuts-stored}

U podatkovnoj mapi: `~/Library/Application Support/dev.malikov.washi` na Macu, `%APPDATA%\dev.malikov.washi` na Windowsima i `~/.local/share/dev.malikov.washi` na Linuxu. Pogledajte [Podatkovnu mapu](/docs/settings/#data-folder).

### Kako vratiti sve postavke na zadane? {#how-do-i-reset-all-settings}

Zatvorite Washi, izbrišite `settings.json` iz podatkovne mape i ponovno pokrenite Washi. Za vraćanje samo prečaca upotrijebite **Resetiraj sve** na stranici Prečaci u Postavkama.

## Prečaci {#shortcuts}

### Kako promijeniti prečac? {#how-do-i-change-a-shortcut}

Postavke → Prečaci, pronađite naredbu, kliknite **Promijeni** i pritisnite nove tipke. Pogledajte [Promjenu prečaca](/docs/shortcuts/#change-a-shortcut).

### Prečac ne radi. {#a-shortcut-doesnt-work}

Možda ga prije preuzima druga aplikacija ili iste tipke koristi neka naredba Washija: Postavke → Prečaci za takve tipke prikazuju „Također koristi“. Prečaci za oblikovanje ne rade u načinu izvornog koda; pritisnite <kbd>cmd-/</kbd> da izađete iz njega.

### F8 i F9 ne rade na mojoj tipkovnici. {#f8-and-f9-dont-work-on-my-keyboard}

Na mnogim prijenosnim računalima tipke F upravljaju svjetlinom i glasnoćom. Držite Fn dok ih pritišćete ili naredbama dodijelite druge tipke u Postavke → Prečaci: Način pisaćeg stroja i Način fokusa. Za izlazak iz načina pisaćeg stroja radi i <kbd>escape</kbd>.

## Sinkronizacija i Git {#sync-and-git}

### Kako koristiti iste bilješke na računalu i telefonu? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Čuvajte ih u Git repozitoriju i koristite [sinkronizaciju s Gitom](/docs/git/) ili, između Appleovih uređaja, na iCloud Driveu.

### „Git nije instaliran“. Što učiniti? {#git-isnt-installed-what-do-i-do}

Instalirajte Git: na Macu pokrenite `xcode-select --install` u Terminalu, na Windowsima instalirajte Git for Windows, na Linuxu instalirajte paket `git`.

### „Git se nije mogao prijaviti na udaljeni repozitorij“. Što učiniti? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git na ovom računalu još nema pristup repozitoriju. Prijavite se jednom u terminalu, na primjer pomoću `gh auth login` i `gh auth setup-git`, ili postavite SSH ključ. Pogledajte [Prijavu](/docs/git/#signing-in).

### Pull se zaustavio zbog sukoba. {#pull-stopped-with-conflicts}

Otvorite bilješke označene s `!`, zadržite željeni tekst između redaka `<<<<<<<` i `>>>>>>>`, izbrišite retke s oznakama, spremite i pritisnite **Nastavi**. **Prekini** otkazuje pull.

### Telefon je napravio datoteku „(conflict …)“. {#my-phone-made-a-file-called-conflict}

Bilješka se promijenila na dva uređaja prije nego što su se sinkronizirali. Vaša je verzija ostala na mjestu, a druga je spremljena pokraj nje. Usporedite ih, zadržite što želite i izbrišite kopiju.

## Izvoz i slajdovi {#export-and-slides}

### Izvoz u EPUB traži da se nešto preuzme. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument i RTF trebaju Pandoc, besplatan pretvarač od oko 40 MB. Washi ga preuzima jednom i zadržava. PDF, Word i HTML ne trebaju ga.

### Kako ispisati? {#how-do-i-print}

Datoteka → Ispis. Na Windowsima i Linuxu bilješka se otvara kao PDF u sistemskom pregledniku, a ispisujete iz njega.

### Kako bilješku pretvoriti u slajdove? {#how-do-i-turn-a-note-into-slides}

Prikaz → Pokreni prezentaciju (<kbd>cmd-alt-p</kbd>). Retci s `---` dijele slajdove; bez njih svaki naslov `#` i `##` započinje novi. Pogledajte [Slajdove](/docs/slides/).

### Kako vidjeti bilješke govornika tijekom prezentacije? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Pritisnite <kbd>n</kbd>. Bilješke govornika su HTML komentari na slajdu: `<!-- like this -->`.

## Asistent {#assistant}

### Asistent javlja da nije pronađen nijedan asistent. {#the-assistant-says-no-assistant-was-found}

Instalirajte jedan od alata Claude Code, Codex, Gemini CLI ili Ollama, prijavite se u njega, zatim ponovno otvorite Washi. Pogledajte [Asistent](/docs/assistant/).

### Šalje li Washi moje bilješke nekamo? {#does-washi-send-my-notes-anywhere}

Samo ako koristite asistenta, i tada samo AI alatu koji ste odabrali, pod vašim vlastitim računom. S Ollamom ništa ne napušta računalo. Sam Washi nema poslužitelje, račune ni praćenje.

### Gumb Zamijeni u asistentu ne radi. {#the-assistants-replace-button-doesnt-work}

Tekst se promijenio dok je asistent radio ili je bilješka u načinu izvornog koda. Pritisnite <kbd>cmd-/</kbd> da izađete iz načina izvornog koda ili kopirajte odgovor i sami ga zalijepite.
