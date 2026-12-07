---
title: Kérdések és válaszok a Washiról: gyors megoldások
description: Gyors válaszok a Washihoz: kilépés az írógép- vagy fókuszmódból, az oldalsáv visszahozása, nyers Markdown, formázás visszavonása, fájlok, szinkron, exportálás.
nav: Kérdések és válaszok
h1: Kérdések és válaszok
lead: Rövid válaszok a leggyakoribb kérdésekre. A billentyűparancsok az Ön rendszerének megfelelően jelennek meg.
faq: true
---

## Valami eltűnt {#something-disappeared}

### Eltűntek a lapok, az oldalsáv és az állapotsor. Hogyan kaphatom vissza őket? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Írógépmódban van. A kilépéshez nyomja meg az <kbd>escape</kbd> vagy az <kbd>f9</kbd> billentyűt, vagy kattintson az ablak jobb felső sarkában lévő halvány gombra. Lásd: [Írógépmód](/docs/views/#typewriter-mode).

### Egy bekezdés kivételével minden halvány. Hogyan kapcsolhatom ki? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Ez a fókuszmód. Nyomja meg az <kbd>f8</kbd> billentyűt, vagy válassza a Nézet → Fókuszmód menüpontot.

### Eltűnt az oldalsáv. Hogyan jeleníthetem meg újra? {#the-sidebar-is-gone-how-do-i-show-it-again}

Nyomja meg a <kbd>cmd-\</kbd> billentyűparancsot, vagy válassza a Nézet → Oldalsáv megjelenítése vagy elrejtése menüpontot. Ha a lapok is eltűntek, előbb nyomja meg az <kbd>escape</kbd> billentyűt.

### Formázás helyett `#`, `**` és `|` jeleket látok. Hogyan térhetek vissza? {#i-see-and-instead-of-formatting-how-do-i-go-back}

A jegyzet forrásmódban van. Nyomja meg a <kbd>cmd-/</kbd> billentyűparancsot, hogy újra formázva lássa. A nem Markdown-fájlok, például a `.txt`, a `.json` vagy a `.html`, mindig forrásként nyílnak meg.

### A szöveg hirtelen nagyon nagy vagy nagyon kicsi lett. {#the-text-suddenly-got-very-big-or-very-small}

A <kbd>cmd-0</kbd> visszaállítja a tényleges méretet. A méret tartós módosításához használja a Beállítások → Szövegméret lehetőséget.

### Útban van az asszisztens panelje. {#the-assistant-panel-is-in-the-way}

Nyomja meg a <kbd>cmd-shift-a</kbd> billentyűparancsot az elrejtéséhez.

## Írás {#writing}

### `**` vagy `#` jelet gépeltem, és szövegként szeretném megtartani, nem formázásként. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Nyomja meg a <kbd>cmd-z</kbd> billentyűparancsot közvetlenül azután, hogy formázássá alakult: egyetlen visszavonás pontosan azt hozza vissza, amit begépelt.

### Hogyan léphetek ki egy kódblokkból? {#how-do-i-get-out-of-a-code-block}

Nyomja meg az <kbd>enter</kbd> billentyűt a blokk utolsó, üres sorában, vagy a lefelé nyilat a jegyzet végén.

### Hogyan léphetek ki egy táblázatból? {#how-do-i-get-out-of-a-table}

Nyomja meg a <kbd>cmd-enter</kbd> billentyűparancsot. A kurzor a táblázat utáni sorba kerül.

### Hogyan fejezhetek be egy listát? {#how-do-i-end-a-list}

Nyomja meg az <kbd>enter</kbd> billentyűt egy üres elemen.

### Hogyan törhetek sort új bekezdés nélkül? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Nyomja meg a <kbd>shift-enter</kbd> billentyűparancsot.

### Hogyan alakíthatok vissza egy címsort normál szöveggé? {#how-do-i-turn-a-heading-back-into-normal-text}

Nyomja meg a <kbd>cmd-alt-0</kbd> billentyűparancsot, vagy válassza a Formátum → Bekezdés menüpontot.

### Gépelés közben megváltoznak a kötőjelek és az idézőjelek. Hogyan kapcsolhatom ki? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Kapcsolja ki a Beállítások → **Intelligens írásjelek** lehetőséget. Ha meg szeretné tartani, de más idézőjeleket szeretne, használja a Beállítások → **Idézőjelek** lehetőséget. Közvetlenül egy csere után a <kbd>cmd-z</kbd> azon az egy helyen visszavonja.

### Ha zárójelet gépelek, egy második is megjelenik. Hogyan kapcsolhatom ki? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Kapcsolja ki a Beállítások → **Zárójelek és idézőjelek bezárása** lehetőséget.

### A `H~2~O` áthúzottként vagy egyszerű szövegként jelenik meg. Hogyan kaphatok alsó indexet? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Kapcsolja be a Beállítások → **Alsó index ~x~** lehetőséget. Kezdetben ki van kapcsolva, mert a GitHub az önálló `~` jelet áthúzásnak olvassa.

### Hogyan illeszthetek be formázás nélkül? {#how-do-i-paste-without-formatting}

Nyomja meg a <kbd>cmd-shift-v</kbd> billentyűparancsot.

### Egyes szavak pirossal alá vannak húzva. Hogyan kapcsolhatom ki a helyesírás-ellenőrzést? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Kapcsolja ki a Beállítások → **Helyesírás-ellenőrzés** lehetőséget. Egyetlen szó elfogadásához kattintson rá jobb gombbal, és válassza a **Helyesírás megtanulása** lehetőséget.

### Linuxon nem működik a helyesírás-ellenőrzés. {#spell-checking-doesnt-work-on-linux}

A Washi a rendszer Hunspell-szótárait használja. Telepítse a nyelveinek megfelelőket, például: `sudo apt install hunspell-en-us hunspell-ru`, majd indítsa újra a Washit.

## Fájlok {#files}

### Hová mentődnek a jegyzeteim? {#where-are-my-notes-saved}

Oda, ahová menti őket: a Washi közönséges `.md` fájlokkal dolgozik a saját mappáiban. Egy új jegyzet a <kbd>cmd-s</kbd> első megnyomásakor kér helyet. A jegyzetek sosem kerülnek rejtett adatbázisba.

### Mentés nélkül léptem ki. Elveszett a szövegem? {#i-quit-without-saving-is-my-text-lost}

Nem. A mentetlen lapok megmaradnak, és a Washi következő indításakor visszatérnek, még összeomlás után is.

### Egy jegyzet megváltozott a lemezen, miközben nyitva volt. Mi a teendő? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Ha nincsenek mentetlen módosításai, a Washi magától betölti az új változatot. Ha vannak, egy sáv kéri, hogy válasszon: a **Betöltés lemezről** a lemezen lévő fájlt veszi, a **Saját verzió megtartása** megtartja a módosításait.

### Hogyan nyithatja meg a Washi dupla kattintásra a Markdown-fájlokat? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Kattintson a **Legyen alapértelmezett** gombra az ezt felajánló sávon, vagy lépjen a Beállítások → Fájlok → Markdown-fájlok lehetőségre.

### Hová kerülnek a jegyzetbe húzott képek? {#where-do-pictures-go-when-i-drop-them-into-a-note}

A jegyzet melletti `assets` mappába, a jegyzetben pedig hivatkozás kerül rájuk. A jegyzet és a képei együtt maradnak.

### Hogyan találhatok meg egy jegyzetet, ha nem emlékszem, hol van? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Nyissa meg a mappáját az oldalsávon, majd a <kbd>cmd-p</kbd> billentyűparanccsal keresse név szerint, vagy a <kbd>cmd-shift-f</kbd> billentyűparanccsal az összes jegyzet szövegében.

### Hol tárolódnak a beállítások és a billentyűparancsok? {#where-are-the-settings-and-shortcuts-stored}

Az adatmappában: Macen `~/Library/Application Support/dev.malikov.washi`, Windowson `%APPDATA%\dev.malikov.washi`, Linuxon `~/.local/share/dev.malikov.washi`. Lásd: [Adatmappa](/docs/settings/#data-folder).

### Hogyan állíthatom vissza az összes beállítást? {#how-do-i-reset-all-settings}

Lépjen ki a Washiból, törölje a `settings.json` fájlt az adatmappából, és indítsa újra a Washit. Ha csak a billentyűparancsokat szeretné visszaállítani, használja az **Összes visszaállítása** gombot a Beállítások Billentyűparancsok oldalán.

## Billentyűparancsok {#shortcuts}

### Hogyan módosíthatok egy billentyűparancsot? {#how-do-i-change-a-shortcut}

Beállítások → Billentyűparancsok: keresse meg a parancsot, kattintson a **Módosítás** gombra, és nyomja le az új billentyűket. Lásd: [Billentyűparancs módosítása](/docs/shortcuts/#change-a-shortcut).

### Egy billentyűparancs nem működik. {#a-shortcut-doesnt-work}

Lehet, hogy egy másik alkalmazás előbb elkapja, vagy a Washi egy másik parancsa használja ugyanazokat a billentyűket: a Beállítások → Billentyűparancsok az ilyen billentyűknél kiírja: „Ezek is használják”. A formázási billentyűparancsok forrásmódban nem működnek; a kilépéshez nyomja meg a <kbd>cmd-/</kbd> billentyűparancsot.

### Az F8 és az F9 nem működik a billentyűzetemen. {#f8-and-f9-dont-work-on-my-keyboard}

Sok laptopon az F billentyűk a fényerőt és a hangerőt szabályozzák. Tartsa lenyomva az Fn billentyűt, miközben megnyomja őket, vagy adjon más billentyűket a parancsoknak a Beállítások → Billentyűparancsok oldalon: Írógépmód és Fókuszmód. Az írógépmódból az <kbd>escape</kbd> billentyűvel is kiléphet.

## Szinkronizálás és Git {#sync-and-git}

### Hogyan használhatom ugyanazokat a jegyzeteket a számítógépen és a telefonon? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Tárolja őket Git-tárhelyen, és használja a [Git-szinkront](/docs/git/), vagy Apple-eszközök között az iCloud Drive-ot.

### „A Git nincs telepítve”. Mi a teendő? {#git-isnt-installed-what-do-i-do}

Telepítse a Gitet: Macen futtassa a Terminálban az `xcode-select --install` parancsot, Windowson telepítse a Git for Windows programot, Linuxon a `git` csomagot.

### „A Git nem tudott bejelentkezni a távoli tárolóba”. Mi a teendő? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

A számítógépen futó Git még nem fér hozzá a tárhelyhez. Jelentkezzen be egyszer egy terminálban, például a `gh auth login` és a `gh auth setup-git` paranccsal, vagy állítson be egy SSH-kulcsot. Lásd: [Bejelentkezés](/docs/git/#signing-in).

### A Pull ütközések miatt leállt. {#pull-stopped-with-conflicts}

Nyissa meg a `!` jellel jelölt jegyzeteket, tartsa meg a kívánt szöveget a `<<<<<<<` és a `>>>>>>>` sorok között, törölje a jelölősorokat, mentsen, és nyomja meg a **Folytatás** gombot. A **Megszakítás** visszavonja a pullt.

### A telefonom létrehozott egy „(conflict …)” nevű fájlt. {#my-phone-made-a-file-called-conflict}

A jegyzet két eszközön is megváltozott, mielőtt szinkronizálódtak volna. Az Ön változata a helyén maradt, a másik pedig mellé mentődött. Hasonlítsa össze őket, tartsa meg, amit szeretne, és törölje a másolatot.

## Exportálás és diák {#export-and-slides}

### Az EPUB-exportálás valaminek a letöltését kéri. {#export-to-epub-asks-to-download-something}

Az EPUB, LaTeX, OpenDocument és RTF formátumhoz Pandoc kell, egy kb. 40 MB-os ingyenes konverter. A Washi egyszer letölti és megtartja. A PDF-hez, a Wordhöz és a HTML-hez nem kell.

### Hogyan nyomtathatok? {#how-do-i-print}

Fájl → Nyomtatás. Windowson és Linuxon a jegyzet PDF-ként nyílik meg a rendszer megjelenítőjében, és onnan nyomtathat.

### Hogyan készíthetek diákat egy jegyzetből? {#how-do-i-turn-a-note-into-slides}

Nézet → Diavetítés indítása (<kbd>cmd-alt-p</kbd>). A `---` sorok választják el a diákat; ezek nélkül minden `#` és `##` címsor új diát kezd. Lásd: [Diák](/docs/slides/).

### Hogyan láthatom az előadói jegyzeteimet diavetítés közben? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Nyomja meg az <kbd>n</kbd> billentyűt. Az előadói jegyzetek HTML-megjegyzések a dián: `<!-- like this -->`.

## Asszisztens {#assistant}

### Az asszisztens szerint nem található asszisztens. {#the-assistant-says-no-assistant-was-found}

Telepítse a Claude Code, Codex, Gemini CLI vagy Ollama valamelyikét, jelentkezzen be, majd nyissa meg újra a Washit. Lásd: [Asszisztens](/docs/assistant/).

### Elküldi valahová a Washi a jegyzeteimet? {#does-washi-send-my-notes-anywhere}

Csak ha az asszisztenst használja, és akkor is csak a kiválasztott MI-eszköznek, az Ön saját fiókjával. Ollamával semmi sem hagyja el a számítógépet. Magának a Washinak nincsenek szerverei, nincs fiók és nincs követés.

### Nem működik az asszisztens Csere gombja. {#the-assistants-replace-button-doesnt-work}

A szöveg megváltozott, miközben az asszisztens dolgozott, vagy a jegyzet forrásmódban van. Nyomja meg a <kbd>cmd-/</kbd> billentyűparancsot a forrásmódból való kilépéshez, vagy másolja ki a választ, és illessze be saját maga.
