---
title: Otázky a odpovede o Washi: rýchle riešenia a návody
description: Rýchle odpovede: ako opustiť režim písacieho stroja či sústredenia, vrátiť bočný panel, vidieť surový Markdown, nájsť súbory, synchronizovať, exportovať.
nav: Otázky a odpovede
h1: Otázky a odpovede
lead: Krátke odpovede na najčastejšie otázky. Skratky sa zobrazujú pre váš systém.
faq: true
---

## Niečo zmizlo {#something-disappeared}

### Zmizli karty, bočný panel a stavový riadok. Ako ich vrátim? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Ste v režime písacieho stroja. Opustíte ho klávesom <kbd>escape</kbd> alebo <kbd>f9</kbd>, alebo kliknutím na nenápadné tlačidlo vpravo hore v okne. Pozrite [Režim písacieho stroja](/docs/views/#typewriter-mode).

### Všetko okrem jedného odseku je vyblednuté. Ako to zruším? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

To je režim sústredenia. Stlačte <kbd>f8</kbd> alebo zvoľte Zobraziť → Režim sústredenia.

### Zmizol bočný panel. Ako ho znova zobrazím? {#the-sidebar-is-gone-how-do-i-show-it-again}

Stlačte <kbd>cmd-\</kbd> alebo zvoľte Zobraziť → Zobraziť alebo skryť bočný panel. Ak zmizli aj karty, najprv stlačte <kbd>escape</kbd>.

### Namiesto formátovania vidím `#`, `**` a `|`. Ako sa vrátim? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Poznámka je v režime zdroja. Stlačte <kbd>cmd-/</kbd> a znova ju uvidíte formátovanú. Súbory, ktoré nie sú v Markdowne, napríklad `.txt`, `.json` alebo `.html`, sa vždy otvoria ako zdroj.

### Text sa zrazu veľmi zväčšil alebo zmenšil. {#the-text-suddenly-got-very-big-or-very-small}

Stlačte <kbd>cmd-0</kbd> a vrátite sa na skutočnú veľkosť. Ak chcete veľkosť zmeniť natrvalo, použite Nastavenia → Veľkosť textu.

### Panel asistenta prekáža. {#the-assistant-panel-is-in-the-way}

Skryjete ho skratkou <kbd>cmd-shift-a</kbd>.

## Písanie {#writing}

### Chcem ponechať napísané `**` alebo `#` ako text, nie formátovanie. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Stlačte <kbd>cmd-z</kbd> hneď potom, ako sa zmení na formátovanie: jedno odvolanie vráti presne to, čo ste napísali.

### Ako sa dostanem z bloku kódu? {#how-do-i-get-out-of-a-code-block}

Stlačte <kbd>enter</kbd> na prázdnom poslednom riadku bloku alebo šípku nadol na konci poznámky.

### Ako sa dostanem z tabuľky? {#how-do-i-get-out-of-a-table}

Stlačte <kbd>cmd-enter</kbd>. Kurzor sa presunie na riadok za tabuľkou.

### Ako ukončím zoznam? {#how-do-i-end-a-list}

Stlačte <kbd>enter</kbd> na prázdnej položke.

### Ako zalomím riadok bez nového odseku? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Stlačte <kbd>shift-enter</kbd>.

### Ako zmením nadpis späť na bežný text? {#how-do-i-turn-a-heading-back-into-normal-text}

Stlačte <kbd>cmd-alt-0</kbd> alebo zvoľte Formát → Odsek.

### Pomlčky a úvodzovky sa pri písaní menia. Ako to vypnem? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Vypnite Nastavenia → **Inteligentná interpunkcia**. Ak ju chcete ponechať a len zmeniť úvodzovky, použite Nastavenia → **Úvodzovky**. Hneď po zmene ju <kbd>cmd-z</kbd> na danom mieste odvolá.

### Keď napíšem zátvorku, pridá sa druhá. Ako to vypnem? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Vypnite Nastavenia → **Uzatvárať zátvorky a úvodzovky**.

### `H~2~O` sa zobrazuje prečiarknuté alebo ako obyčajný text. Ako získam dolný index? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Zapnite Nastavenia → **Dolný index ~x~**. Na začiatku je vypnutý, lebo GitHub číta samostatnú `~` ako prečiarknutie.

### Ako vložím text bez formátovania? {#how-do-i-paste-without-formatting}

Stlačte <kbd>cmd-shift-v</kbd>.

### Slová sú podčiarknuté červenou. Ako vypnem kontrolu pravopisu? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Vypnite Nastavenia → **Kontrolovať pravopis**. Ak chcete prijať jedno slovo, kliknite naň pravým tlačidlom a zvoľte **Naučiť pravopis**.

### Kontrola pravopisu v Linuxe nefunguje. {#spell-checking-doesnt-work-on-linux}

Washi používa systémové slovníky Hunspell. Nainštalujte tie pre svoje jazyky, napríklad `sudo apt install hunspell-en-us hunspell-ru`, a reštartujte Washi.

## Súbory {#files}

### Kam sa ukladajú moje poznámky? {#where-are-my-notes-saved}

Tam, kam ich uložíte: Washi pracuje s obyčajnými súbormi `.md` vo vašich vlastných priečinkoch. Nová poznámka sa na miesto opýta, keď prvýkrát stlačíte <kbd>cmd-s</kbd>. Poznámky sa nikdy neuchovávajú v skrytej databáze.

### Aplikácia sa ukončila bez uloženia. Je text stratený? {#i-quit-without-saving-is-my-text-lost}

Nie. Neuložené karty sa uchovajú a vrátia sa pri ďalšom spustení Washi, aj po páde.

### Otvorená poznámka sa zmenila na disku. Čo teraz? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Ak nemáte neuložené úpravy, Washi novú verziu načíta sám. Ak ich máte, lišta vás vyzve vybrať si: **Načítať z disku** vezme súbor z disku, **Ponechať moju verziu** zachová vaše úpravy.

### Ako nastavím, aby Washi otváral súbory Markdown dvojklikom? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Kliknite na **Nastaviť ako predvolenú** na lište, ktorá to ponúka, alebo prejdite do Nastavenia → Súbory → Súbory Markdown.

### Kam sa ukladajú obrázky, keď ich presuniem do poznámky? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Do priečinka `assets` vedľa poznámky, s odkazom v poznámke. Poznámka a jej obrázky tak zostanú spolu.

### Ako nájdem poznámku, keď si nepamätám, kde je? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Otvorte jej priečinok v bočnom paneli a potom ju nájdite podľa názvu skratkou <kbd>cmd-p</kbd> alebo prehľadajte text všetkých poznámok skratkou <kbd>cmd-shift-f</kbd>.

### Kde sú uložené nastavenia a skratky? {#where-are-the-settings-and-shortcuts-stored}

V priečinku s dátami: `~/Library/Application Support/dev.malikov.washi` na Macu, `%APPDATA%\dev.malikov.washi` vo Windows a `~/.local/share/dev.malikov.washi` v Linuxe. Pozrite [Priečinok s dátami](/docs/settings/#data-folder).

### Ako obnovím všetky nastavenia? {#how-do-i-reset-all-settings}

Ukončite Washi, vymažte `settings.json` z priečinka s dátami a znova Washi spustite. Ak chcete obnoviť len skratky, použite **Obnoviť všetko** na stránke Skratky v Nastaveniach.

## Skratky {#shortcuts}

### Ako zmením skratku? {#how-do-i-change-a-shortcut}

Nastavenia → Skratky, nájdite príkaz, kliknite na **Zmeniť** a stlačte nové klávesy. Pozrite [Zmena skratky](/docs/shortcuts/#change-a-shortcut).

### Skratka nefunguje. {#a-shortcut-doesnt-work}

Možno ju skôr zachytí iná aplikácia alebo rovnaké klávesy používa iný príkaz Washi: pri takých klávesoch ukazuje Nastavenia → Skratky „Používa aj“. Skratky formátovania nefungujú v režime zdroja; opustíte ho klávesmi <kbd>cmd-/</kbd>.

### Klávesy F8 a F9 na mojej klávesnici nefungujú. {#f8-and-f9-dont-work-on-my-keyboard}

Na mnohých notebookoch ovládajú klávesy F jas a hlasitosť. Pri ich stlačení držte Fn alebo priraďte príkazom Režim písacieho stroja a Režim sústredenia iné klávesy v Nastavenia → Skratky. Režim písacieho stroja opustíte aj klávesom <kbd>escape</kbd>.

## Synchronizácia a Git {#sync-and-git}

### Ako používať rovnaké poznámky v počítači aj v telefóne? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Uchovávajte ich v repozitári Git a použite [synchronizáciu cez Git](/docs/git/), alebo medzi zariadeniami Apple na iCloud Drive.

### „Git nie je nainštalovaný“. Čo mám robiť? {#git-isnt-installed-what-do-i-do}

Nainštalujte Git: na Macu spustite v Termináli `xcode-select --install`, vo Windows nainštalujte Git for Windows, v Linuxe nainštalujte balík `git`.

### „Git sa nemohol prihlásiť do vzdialeného repozitára“. Čo mám robiť? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git v tomto počítači ešte nemá prístup k repozitáru. Prihláste sa raz v termináli, napríklad cez `gh auth login` a `gh auth setup-git`, alebo nastavte kľúč SSH. Pozrite [Prihlásenie](/docs/git/#signing-in).

### Pull sa zastavil na konfliktoch. {#pull-stopped-with-conflicts}

Otvorte poznámky označené `!`, ponechajte text, ktorý chcete, medzi riadkami `<<<<<<<` a `>>>>>>>`, vymažte značkovacie riadky, uložte a stlačte **Pokračovať**. **Prerušiť** pull zruší.

### Telefón vytvoril súbor s názvom „(conflict …)“. {#my-phone-made-a-file-called-conflict}

Poznámka sa zmenila na dvoch zariadeniach skôr, než sa synchronizovali. Vaša verzia zostala na mieste a tá druhá sa uložila vedľa nej. Porovnajte ich, ponechajte, čo chcete, a kópiu vymažte.

## Export a prezentácie {#export-and-slides}

### Export do EPUB chce niečo stiahnuť. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument a RTF potrebujú Pandoc, bezplatný konvertor s veľkosťou asi 40 MB. Washi ho stiahne raz a ponechá si ho. PDF, Word a HTML ho nepotrebujú.

### Ako tlačiť? {#how-do-i-print}

Súbor → Tlačiť. Vo Windows a Linuxe sa poznámka otvorí ako PDF v systémovom prehliadači a tlačíte odtiaľ.

### Ako urobím z poznámky prezentáciu? {#how-do-i-turn-a-note-into-slides}

Zobraziť → Prehrať prezentáciu (<kbd>cmd-alt-p</kbd>). Riadky s `---` oddeľujú snímky; ak nie sú, každý nadpis `#` a `##` začne novú. Pozrite [Prezentácie](/docs/slides/).

### Ako uvidím poznámky rečníka počas prezentácie? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Stlačte <kbd>n</kbd>. Poznámky rečníka sú komentáre HTML na snímke: `<!-- like this -->`.

## Asistent {#assistant}

### Asistent hlási, že sa nenašiel žiadny asistent. {#the-assistant-says-no-assistant-was-found}

Nainštalujte Claude Code, Codex, Gemini CLI alebo Ollama, prihláste sa doň a znova otvorte Washi. Pozrite [Asistent](/docs/assistant/).

### Posiela Washi moje poznámky niekam? {#does-washi-send-my-notes-anywhere}

Len ak používate asistenta, a aj vtedy len AI nástroju, ktorý ste vybrali, pod vaším vlastným účtom. S Ollamou nič neopustí počítač. Samotné Washi nemá servery, účty ani sledovanie.

### Tlačidlo Nahradiť v asistentovi nefunguje. {#the-assistants-replace-button-doesnt-work}

Text sa zmenil, kým asistent pracoval, alebo je poznámka v režime zdroja. Režim zdroja opustíte klávesmi <kbd>cmd-/</kbd>, prípadne odpoveď skopírujte a vložte sami.
