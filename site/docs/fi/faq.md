---
title: Washin kysymykset ja vastaukset: nopeat korjaukset
description: Nopeat vastaukset: poistu kirjoituskone- tai keskittymistilasta, palauta sivupalkki, näe raaka Markdown, peru muotoilu, löydä tiedostot, synkronoi ja vie.
nav: Kysymyksiä ja vastauksia
h1: Kysymyksiä ja vastauksia
lead: Lyhyet vastaukset yleisimpiin kysymyksiin. Pikanäppäimet näytetään sinun järjestelmällesi.
faq: true
---

## Jokin katosi {#something-disappeared}

### Välilehdet, sivupalkki ja tilarivi ovat kadonneet. Miten saan ne takaisin? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Olet kirjoituskonetilassa. Poistu siitä painamalla <kbd>escape</kbd> tai <kbd>f9</kbd> tai osoittamalla ikkunan oikean yläkulman himmeää painiketta. Katso [Kirjoituskonetila](/docs/views/#typewriter-mode).

### Kaikki paitsi yksi kappale on himmennetty. Miten peruutan sen? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Se on keskittymistila. Paina <kbd>f8</kbd> tai valitse Näytä → Keskittymistila.

### Sivupalkki on kadonnut. Miten saan sen näkyviin? {#the-sidebar-is-gone-how-do-i-show-it-again}

Paina <kbd>cmd-\</kbd> tai valitse Näytä → Näytä tai kätke sivupalkki. Jos myös välilehdet ovat kadonneet, paina ensin <kbd>escape</kbd>.

### Näen muotoilun sijaan merkit `#`, `**` ja `|`. Miten palaan takaisin? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Muistiinpano on lähdekooditilassa. Paina <kbd>cmd-/</kbd>, niin näet sen taas muotoiltuna. Tiedostot, jotka eivät ole Markdownia, kuten `.txt`, `.json` tai `.html`, avautuvat aina lähdekoodina.

### Teksti muuttui yhtäkkiä hyvin suureksi tai pieneksi. {#the-text-suddenly-got-very-big-or-very-small}

Palaa todelliseen kokoon painamalla <kbd>cmd-0</kbd>. Jos haluat muuttaa kokoa pysyvästi, käytä kohtaa Asetukset → Tekstin koko.

### Avustajan paneeli on tiellä. {#the-assistant-panel-is-in-the-way}

Kätke se painamalla <kbd>cmd-shift-a</kbd>.

## Kirjoittaminen {#writing}

### Kirjoitin `**` tai `#` ja haluan pitää sen tekstinä, en muotoiluna. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Paina <kbd>cmd-z</kbd> heti, kun se muuttuu muotoiluksi: yksi peruminen palauttaa täsmälleen sen, mitä kirjoitit.

### Miten pääsen pois koodilohkosta? {#how-do-i-get-out-of-a-code-block}

Paina <kbd>enter</kbd> lohkon tyhjällä viimeisellä rivillä tai alanuolta muistiinpanon lopussa.

### Miten pääsen pois taulukosta? {#how-do-i-get-out-of-a-table}

Paina <kbd>cmd-enter</kbd>. Kohdistin siirtyy taulukon jälkeiselle riville.

### Miten lopetan luettelon? {#how-do-i-end-a-list}

Paina <kbd>enter</kbd> tyhjässä kohdassa.

### Miten teen rivinvaihdon ilman uutta kappaletta? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Paina <kbd>shift-enter</kbd>.

### Miten muutan otsikon takaisin tavalliseksi tekstiksi? {#how-do-i-turn-a-heading-back-into-normal-text}

Paina <kbd>cmd-alt-0</kbd> tai valitse Muoto → Kappale.

### Viivat ja lainausmerkit muuttuvat kirjoittaessani. Miten estän sen? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Poista käytöstä Asetukset → **Älykäs välimerkitys**. Jos haluat pitää sen mutta vaihtaa lainausmerkit, käytä kohtaa Asetukset → **Lainausmerkit**. Heti muutoksen jälkeen <kbd>cmd-z</kbd> peruu sen siinä kohdassa.

### Kirjoittamani sulje lisää toisen sulkeen. Miten estän sen? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Poista käytöstä Asetukset → **Sulje sulkeet ja lainausmerkit**.

### `H~2~O` näkyy yliviivattuna tai tavallisena tekstinä. Miten saan alaindeksin? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Ota käyttöön Asetukset → **Alaindeksi ~x~**. Se on aluksi pois päältä, koska GitHub tulkitsee yksittäisen `~`-merkin yliviivaukseksi.

### Miten liitän ilman muotoilua? {#how-do-i-paste-without-formatting}

Paina <kbd>cmd-shift-v</kbd>.

### Sanat on alleviivattu punaisella. Miten poistan oikeinkirjoituksen tarkistuksen käytöstä? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Poista käytöstä Asetukset → **Tarkista oikeinkirjoitus**. Jos haluat hyväksyä yksittäisen sanan, napsauta sitä hiiren oikealla painikkeella ja valitse **Opi oikeinkirjoitus**.

### Oikeinkirjoituksen tarkistus ei toimi Linuxissa. {#spell-checking-doesnt-work-on-linux}

Washi käyttää järjestelmän Hunspell-sanakirjoja. Asenna omien kieliesi sanakirjat, esimerkiksi `sudo apt install hunspell-en-us hunspell-ru`, ja käynnistä Washi uudelleen.

## Tiedostot {#files}

### Minne muistiinpanoni tallennetaan? {#where-are-my-notes-saved}

Sinne, minne tallennat ne: Washi käsittelee tavallisia `.md`-tiedostoja omissa kansioissasi. Uusi muistiinpano kysyy paikkaa, kun painat ensimmäisen kerran <kbd>cmd-s</kbd>. Muistiinpanoja ei koskaan säilytetä piilotetussa tietokannassa.

### Lopetin tallentamatta. Menetinkö tekstini? {#i-quit-without-saving-is-my-text-lost}

Et. Tallentamattomat välilehdet säilyvät ja palaavat, kun Washi seuraavan kerran käynnistyy, jopa kaatumisen jälkeen.

### Muistiinpano muuttui levyllä, kun se oli auki. Mitä nyt? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Jos sinulla ei ole tallentamattomia muutoksia, Washi lataa uuden version itse. Jos on, palkki pyytää valitsemaan: **Lataa levyltä** ottaa levyllä olevan tiedoston, **Säilytä oma versio** säilyttää muutoksesi.

### Miten saan Washin avaamaan Markdown-tiedostot kaksoisosoituksella? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Valitse **Aseta oletukseksi** palkissa, joka tarjoaa sitä, tai siirry kohtaan Asetukset → Tiedostot → Markdown-tiedostot.

### Minne kuvat menevät, kun pudotan ne muistiinpanoon? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Muistiinpanon viereiseen `assets`-kansioon, ja muistiinpanoon tulee linkki. Muistiinpano ja sen kuvat pysyvät yhdessä.

### Miten löydän muistiinpanon, kun en muista, missä se on? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Avaa sen kansio sivupalkkiin ja paina sitten <kbd>cmd-p</kbd>, niin voit etsiä sen nimellä, tai <kbd>cmd-shift-f</kbd>, niin voit etsiä kaikkien muistiinpanojen tekstistä.

### Missä asetukset ja pikanäppäimet säilytetään? {#where-are-the-settings-and-shortcuts-stored}

Datakansiossa: Macilla `~/Library/Application Support/dev.malikov.washi`, Windowsissa `%APPDATA%\dev.malikov.washi` ja Linuxissa `~/.local/share/dev.malikov.washi`. Katso [Datakansio](/docs/settings/#data-folder).

### Miten palautan kaikki asetukset? {#how-do-i-reset-all-settings}

Lopeta Washi, poista `settings.json` datakansiosta ja käynnistä Washi uudelleen. Jos haluat palauttaa vain pikanäppäimet, käytä Asetusten Pikanäppäimet-sivun painiketta **Palauta kaikki**.

## Pikanäppäimet {#shortcuts}

### Miten muutan pikanäppäintä? {#how-do-i-change-a-shortcut}

Asetukset → Pikanäppäimet: etsi komento, valitse **Muuta** ja paina uusia näppäimiä. Katso [Pikanäppäimen muuttaminen](/docs/shortcuts/#change-a-shortcut).

### Pikanäppäin ei toimi. {#a-shortcut-doesnt-work}

Toinen sovellus voi siepata sen ensin, tai jokin Washin komento voi käyttää samoja näppäimiä: Asetukset → Pikanäppäimet näyttää tällaisille näppäimille ”Käytössä myös”. Muotoilun pikanäppäimet eivät toimi lähdekooditilassa; poistu siitä painamalla <kbd>cmd-/</kbd>.

### F8 ja F9 eivät toimi näppäimistölläni. {#f8-and-f9-dont-work-on-my-keyboard}

Monissa kannettavissa F-näppäimet säätävät kirkkautta ja äänenvoimakkuutta. Pidä Fn-näppäintä pohjassa niitä painaessasi tai anna komennoille muut näppäimet kohdassa Asetukset → Pikanäppäimet: Kirjoituskonetila ja Keskittymistila. Kirjoituskonetilasta pääsee pois myös näppäimellä <kbd>escape</kbd>.

## Synkronointi ja Git {#sync-and-git}

### Miten käytän samoja muistiinpanoja tietokoneella ja puhelimella? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Säilytä ne Git-repositoriossa ja käytä [Git-synkronointia](/docs/git/), tai Apple-laitteiden välillä iCloud Drivessa.

### ”Gitiä ei ole asennettu”. Mitä teen? {#git-isnt-installed-what-do-i-do}

Asenna Git: Macilla suorita Päätteessä `xcode-select --install`, Windowsissa asenna Git for Windows, Linuxissa asenna `git`-paketti.

### ”Git ei voinut kirjautua etärepoon”. Mitä teen? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Tämän tietokoneen Gitillä ei vielä ole pääsyä repositorioon. Kirjaudu kerran päätteessä, esimerkiksi komennoilla `gh auth login` ja `gh auth setup-git`, tai määritä SSH-avain. Katso [Kirjautuminen](/docs/git/#signing-in).

### Pull pysähtyi ristiriitoihin. {#pull-stopped-with-conflicts}

Avaa `!`-merkillä merkityt muistiinpanot, säilytä haluamasi teksti `<<<<<<<`- ja `>>>>>>>`-rivien välistä, poista merkkirivit, tallenna ja paina **Jatka**. **Keskeytä** peruu pullin.

### Puhelimeni teki tiedoston nimeltä ”(conflict …)”. {#my-phone-made-a-file-called-conflict}

Muistiinpano muuttui kahdella laitteella ennen kuin ne synkronoitiin. Sinun versiosi jäi paikalleen, ja toinen tallennettiin sen viereen. Vertaa niitä, säilytä haluamasi ja poista kopio.

## Vienti ja diat {#export-and-slides}

### EPUB-vienti pyytää lataamaan jotain. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument ja RTF tarvitsevat Pandocin, noin 40 Mt:n kokoisen ilmaisen muuntimen. Washi lataa sen kerran ja säilyttää sen. PDF, Word ja HTML eivät tarvitse sitä.

### Miten tulostan? {#how-do-i-print}

Arkisto → Tulosta. Windowsissa ja Linuxissa muistiinpano avautuu PDF:nä järjestelmän katseluohjelmassa, ja tulostat sieltä.

### Miten teen muistiinpanosta diat? {#how-do-i-turn-a-note-into-slides}

Näytä → Toista diaesitys (<kbd>cmd-alt-p</kbd>). `---`-rivit jakavat diat; ilman niitä jokainen `#`- ja `##`-otsikko aloittaa dian. Katso [Diat](/docs/slides/).

### Miten näen puhujan muistiinpanot diaesityksen aikana? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Paina <kbd>n</kbd>. Puhujan muistiinpanot ovat dian HTML-kommentteja: `<!-- like this -->`.

## Avustaja {#assistant}

### Avustaja sanoo, ettei avustajaa löytynyt. {#the-assistant-says-no-assistant-was-found}

Asenna jokin näistä ja kirjaudu siihen: Claude Code, Codex, Gemini CLI tai Ollama. Avaa sitten Washi uudelleen. Katso [Avustaja](/docs/assistant/).

### Lähettääkö Washi muistiinpanojani minnekään? {#does-washi-send-my-notes-anywhere}

Vain jos käytät avustajaa, ja silloinkin vain valitsemallesi tekoälytyökalulle omalla tililläsi. Ollamaa käytettäessä mikään ei poistu tietokoneelta. Washilla itsellään ei ole palvelimia, tilejä eikä seurantaa.

### Avustajan Korvaa-painike ei toimi. {#the-assistants-replace-button-doesnt-work}

Teksti muuttui avustajan työskennellessä, tai muistiinpano on lähdekooditilassa. Poistu lähdekooditilasta painamalla <kbd>cmd-/</kbd>, tai kopioi vastaus ja liitä se itse.
