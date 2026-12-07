---
title: Washi – otázky a odpovědi: rychlá řešení a návody
description: Rychlé odpovědi k Washi: opuštění režimu psacího stroje či soustředění, návrat bočního panelu, surový Markdown, hledání souborů, synchronizace a export.
nav: Otázky a odpovědi
h1: Otázky a odpovědi
lead: Krátké odpovědi na nejčastější dotazy. Klávesové zkratky se zobrazují pro váš systém.
faq: true
---

## Něco zmizelo {#something-disappeared}

### Zmizely karty, boční panel a stavový řádek. Jak je vrátím? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Jste v režimu psacího stroje. Opustíte ho klávesou <kbd>escape</kbd> nebo <kbd>f9</kbd>, nebo kliknutím na nenápadné tlačítko vpravo nahoře v okně. Viz [Režim psacího stroje](/docs/views/#typewriter-mode).

### Vše kromě jednoho odstavce je vybledlé. Jak to zruším? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

To je režim soustředění. Stiskněte <kbd>f8</kbd>, nebo zvolte Zobrazení → Režim soustředění.

### Zmizel boční panel. Jak ho znovu zobrazím? {#the-sidebar-is-gone-how-do-i-show-it-again}

Stiskněte <kbd>cmd-\</kbd>, nebo zvolte Zobrazení → Zobrazit nebo skrýt boční panel. Pokud zmizely i karty, stiskněte nejdřív <kbd>escape</kbd>.

### Místo formátování vidím `#`, `**` a `|`. Jak se vrátím? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Poznámka je v režimu zdroje. Stiskněte <kbd>cmd-/</kbd> a uvidíte ji znovu formátovanou. Soubory, které nejsou Markdown, například `.txt`, `.json` nebo `.html`, se vždy otevřou jako zdroj.

### Text je najednou velmi velký nebo velmi malý. {#the-text-suddenly-got-very-big-or-very-small}

Stiskněte <kbd>cmd-0</kbd> a vrátíte se ke skutečné velikosti. Velikost natrvalo změníte v Nastavení → Velikost textu.

### Panel asistenta překáží. {#the-assistant-panel-is-in-the-way}

Skryjete ho klávesami <kbd>cmd-shift-a</kbd>.

## Psaní {#writing}

### Napsal jsem `**` nebo `#` a chci to ponechat jako text, ne jako formátování. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Stiskněte <kbd>cmd-z</kbd> hned poté, co se text změní ve formátování: jedno odvolání vrátí přesně to, co jste napsali.

### Jak se dostanu z bloku kódu? {#how-do-i-get-out-of-a-code-block}

Stiskněte <kbd>enter</kbd> na prázdném posledním řádku bloku, nebo šipku dolů na konci poznámky.

### Jak se dostanu z tabulky? {#how-do-i-get-out-of-a-table}

Stiskněte <kbd>cmd-enter</kbd>. Kurzor přejde na řádek za tabulkou.

### Jak ukončím seznam? {#how-do-i-end-a-list}

Stiskněte <kbd>enter</kbd> na prázdné položce.

### Jak zalomím řádek bez nového odstavce? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Stiskněte <kbd>shift-enter</kbd>.

### Jak změním nadpis zpět na běžný text? {#how-do-i-turn-a-heading-back-into-normal-text}

Stiskněte <kbd>cmd-alt-0</kbd>, nebo zvolte Formát → Odstavec.

### Pomlčky a uvozovky se mi při psaní mění. Jak to vypnu? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Vypněte Nastavení → **Chytrá interpunkce**. Chcete-li ji ponechat, ale změnit uvozovky, použijte Nastavení → **Uvozovky**. Hned po změně ji <kbd>cmd-z</kbd> na tom jednom místě vrátí.

### Když napíšu závorku, přidá se druhá. Jak to vypnu? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Vypněte Nastavení → **Uzavírat závorky a uvozovky**.

### `H~2~O` se zobrazuje přeškrtnuté nebo jako prostý text. Jak dostanu dolní index? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Zapněte Nastavení → **Dolní index ~x~**. Ve výchozím stavu je vypnutý, protože GitHub čte samostatnou `~` jako přeškrtnutí.

### Jak vložím text bez formátování? {#how-do-i-paste-without-formatting}

Stiskněte <kbd>cmd-shift-v</kbd>.

### Slova jsou podtržená červeně. Jak vypnu kontrolu pravopisu? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Vypněte Nastavení → **Kontrolovat pravopis**. Chcete-li přijmout jedno slovo, klikněte na něj pravým tlačítkem a zvolte **Naučit pravopis**.

### Kontrola pravopisu v Linuxu nefunguje. {#spell-checking-doesnt-work-on-linux}

Washi používá systémové slovníky Hunspell. Nainstalujte slovníky pro své jazyky, například `sudo apt install hunspell-en-us hunspell-ru`, a Washi restartujte.

## Soubory {#files}

### Kam se ukládají moje poznámky? {#where-are-my-notes-saved}

Tam, kam je uložíte: Washi pracuje s obyčejnými soubory `.md` ve vašich vlastních složkách. Nová poznámka se na místo zeptá, když poprvé stisknete <kbd>cmd-s</kbd>. Poznámky se nikdy neukládají do skryté databáze.

### Ukončil jsem aplikaci bez uložení. Přišel jsem o text? {#i-quit-without-saving-is-my-text-lost}

Ne. Neuložené karty se uchovají a vrátí se při příštím spuštění Washi, i po pádu aplikace.

### Poznámka se na disku změnila, zatímco jsem ji měl otevřenou. Co teď? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Pokud nemáte neuložené úpravy, Washi novou verzi načte sám. Pokud je máte, pruh vás vyzve k volbě: **Načíst z disku** vezme soubor z disku, **Ponechat moji verzi** zachová vaše úpravy.

### Jak nastavím, aby Washi otevíral soubory Markdown dvojitým kliknutím? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klikněte na **Nastavit jako výchozí** v pruhu, který to nabízí, nebo přejděte do Nastavení → Soubory → Soubory Markdown.

### Kam se ukládají obrázky, které přetáhnu do poznámky? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Do složky `assets` vedle poznámky, s odkazem v poznámce. Poznámka a její obrázky zůstanou pohromadě.

### Jak najdu poznámku, když nevím, kde je? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Otevřete její složku v bočním panelu a stiskněte <kbd>cmd-p</kbd> pro hledání podle názvu, nebo <kbd>cmd-shift-f</kbd> pro hledání v textu všech poznámek.

### Kde jsou uložená nastavení a zkratky? {#where-are-the-settings-and-shortcuts-stored}

Ve složce s daty: `~/Library/Application Support/dev.malikov.washi` na Macu, `%APPDATA%\dev.malikov.washi` ve Windows a `~/.local/share/dev.malikov.washi` v Linuxu. Viz [Složka s daty](/docs/settings/#data-folder).

### Jak obnovím všechna nastavení? {#how-do-i-reset-all-settings}

Ukončete Washi, smažte `settings.json` ze složky s daty a Washi znovu spusťte. Chcete-li obnovit jen zkratky, použijte **Obnovit vše** na stránce Zkratky v Nastavení.

## Zkratky {#shortcuts}

### Jak změním zkratku? {#how-do-i-change-a-shortcut}

Nastavení → Zkratky, najděte příkaz, klikněte na **Změnit** a stiskněte nové klávesy. Viz [Změna zkratky](/docs/shortcuts/#change-a-shortcut).

### Zkratka nefunguje. {#a-shortcut-doesnt-work}

Může ji zachytávat jiná aplikace, nebo stejné klávesy používá jiný příkaz Washi: Nastavení → Zkratky u takových kláves ukazuje „Používá také“. Zkratky pro formátování v režimu zdroje nefungují; opustíte ho klávesami <kbd>cmd-/</kbd>.

### F8 a F9 na mé klávesnici nefungují. {#f8-and-f9-dont-work-on-my-keyboard}

Na mnoha noteboocích ovládají klávesy F jas a hlasitost. Při jejich stisknutí držte Fn, nebo příkazům přidělte jiné klávesy v Nastavení → Zkratky: Režim psacího stroje a Režim soustředění. Režim psacího stroje opustíte také klávesou <kbd>escape</kbd>.

## Synchronizace a Git {#sync-and-git}

### Jak mít stejné poznámky v počítači i v telefonu? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Ukládejte je do repozitáře Git a používejte [synchronizaci přes Git](/docs/git/), nebo mezi zařízeními Apple na iCloud Drive.

### „Git není nainstalován“. Co mám dělat? {#git-isnt-installed-what-do-i-do}

Nainstalujte Git: na Macu spusťte v Terminálu `xcode-select --install`, ve Windows nainstalujte Git for Windows, v Linuxu nainstalujte balíček `git`.

### „Git se nemohl přihlásit ke vzdálenému repozitáři“. Co mám dělat? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git v tomto počítači zatím k repozitáři nemá přístup. Přihlaste se jednou v terminálu, například pomocí `gh auth login` a `gh auth setup-git`, nebo nastavte klíč SSH. Viz [Přihlášení](/docs/git/#signing-in).

### Stahování změn se zastavilo na konfliktech. {#pull-stopped-with-conflicts}

Otevřete poznámky označené `!`, ponechte text, který chcete, mezi řádky `<<<<<<<` a `>>>>>>>`, smažte značkovací řádky, uložte a klikněte na **Pokračovat**. **Přerušit** stahování změn zruší.

### Telefon vytvořil soubor s názvem „(conflict …)“. {#my-phone-made-a-file-called-conflict}

Poznámka se změnila na dvou zařízeních dřív, než se synchronizovala. Vaše verze zůstala na místě a ta druhá se uložila vedle ní. Porovnejte je, ponechte, co chcete, a kopii smažte.

## Export a prezentace {#export-and-slides}

### Export do EPUB chce něco stahovat. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument a RTF potřebují Pandoc, bezplatný převodník o velikosti asi 40 MB. Washi ho stáhne jednou a ponechá si ho. PDF, Word a HTML ho nepotřebují.

### Jak tisknout? {#how-do-i-print}

Soubor → Tisk. Ve Windows a v Linuxu se poznámka otevře jako PDF v systémovém prohlížeči a tisknete odtud.

### Jak udělám z poznámky prezentaci? {#how-do-i-turn-a-note-into-slides}

Zobrazení → Přehrát prezentaci (<kbd>cmd-alt-p</kbd>). Řádky s `---` oddělují snímky; bez nich začíná snímek u každého nadpisu `#` a `##`. Viz [Prezentace](/docs/slides/).

### Jak během prezentace vidím své poznámky řečníka? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Stiskněte <kbd>n</kbd>. Poznámky řečníka jsou komentáře HTML na snímku: `<!-- like this -->`.

## Asistent {#assistant}

### Asistent hlásí, že žádný asistent nebyl nalezen. {#the-assistant-says-no-assistant-was-found}

Nainstalujte a přihlaste jeden z nástrojů Claude Code, Codex, Gemini CLI nebo Ollama a Washi znovu otevřete. Viz [Asistent](/docs/assistant/).

### Posílá Washi moje poznámky někam? {#does-washi-send-my-notes-anywhere}

Jen pokud použijete asistenta, a i pak jen do AI nástroje, který jste zvolili, pod vaším vlastním účtem. S Ollamou nic neopustí počítač. Washi sám nemá žádné servery, účty ani sledování.

### Tlačítko Nahradit u asistenta nefunguje. {#the-assistants-replace-button-doesnt-work}

Text se změnil, zatímco asistent pracoval, nebo je poznámka v režimu zdroje. Režim zdroje opustíte klávesami <kbd>cmd-/</kbd>, případně odpověď zkopírujte a vložte sami.
