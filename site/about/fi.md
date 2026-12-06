---
title: Washi – ilmainen Markdown-editori kaikille laitteille
description: Miksi Washi on olemassa, mitä se lupaa, miten se on tehty Rustilla ja GPUI:lla ja mitä on tulossa. Ilmainen viidellä alustalla, avoin lähdekoodi, ei seurantaa.
nav: Tietoja
h1: Tietoja Washista
lead: Markdown-editori, jonka halusin itselleni, kaikille laitteilleni, ilmaiseksi ja ilman mitään rekisteröitymistä.
---

## Miksi tein sen {#why}

Käytin Typoraa vuosia ja olin siihen enimmäkseen tyytyväinen. Sitten kysyin itseltäni, antoiko se minulle kaiken, mitä tarvitsin, ja vastaus oli ei, kahdesti.

- Halusin saman editorin puhelimeeni, eikä Typoralla ole mobiilisovellusta.
- Lisenssi toimii kolmella laitteella. Uuden lisääminen tarkoittaa, että yhdestä vanhasta on luovuttava. Ja miksi tekstieditorin ylipäätään pitäisi maksaa?

Muitakin editoreja tietysti on. Obsidian on hyvä, mutta synkronointi ja julkaiseminen ovat [maksullisia palveluja](/obsidian-alternative/). Tuntuu, että kaikki ovat jo kirjoittaneet oman editorinsa, mutta kokeilemani olivat joko maksullisia tai niistä puuttui jotain, mitä käytän joka päivä.

Joten kirjoitin Washin. Se on editori, jolla kirjoitan nyt joka päivä.

## Mitä Washi lupaa {#promises}

- **Ilmainen, kaikilla alustoilla.** Mac, Windows, Linux, iPhone ja iPad sekä Android. Ei kokeilujaksoa, ei maksullista tasoa, ei lisenssiavaimia. Tästä ei tule kaupallista tuotetta.
- **Muistiinpanosi ovat tavallisia tiedostoja.** Jokainen muistiinpano on `.md`-tiedosto valitsemassasi kansiossa. Mikä tahansa muu editori avaa ne, tänään ja kahdenkymmenen vuoden päästä.
- **Ei tiliä, ei seurantaa.** Ei telemetriaa, ei analytiikkaa, ei mainoksia. Sovellus käyttää verkkoa vain, kun itse pyydät: synkronoidakseen Gitin kanssa, näyttääkseen verkosta kuvan, johon muistiinpano linkittää, tai ladatakseen Pandocin.
- **Ei automaattisia päivityksiä.** Uudet versiot tulevat kaupasta, Homebrew’sta tai GitHubista silloin, kun itse päätät asentaa ne.
- **Avoin lähdekoodi.** Koodi on [GitHubissa](https://github.com/alexrett/washi). Jos et luota valmiiseen versioon, käännä se itse.

## Mitä se osaa {#features}

- Markdownia, joka näyttää valmiilta tekstiltä jo kirjoittaessa: taulukot, tehtävälistat, korostettu koodi, alaviitteet, linkit muistiinpanojen välillä. Yksi näppäin vaihtaa lähdetekstiin.
- LaTeX-kaavat ja Mermaid-kaaviot piirrettynä suoraan muistiinpanoon.
- Vienti PDF-, Word-, HTML-, EPUB- ja LaTeX-muotoon.
- Oman järjestelmäsi oikeinkirjoituksen tarkistus, omilla kielilläsi.
- Yksinkertaiset diat Markdownilla kirjoitettuna, [Marp](https://marp.app/)-tyyliin.
- Avustaja, joka käyttää jo valmiiksi käyttämääsi tekoälytyökalua, kuten Claude Codea, Codexia, Gemini CLI:tä tai Ollamaa, suoraan työpöytäsovelluksessa. Washillä ei ole omaa tekoälypalvelua.
- Vähän häiriötekijöitä: lähes kaikkeen on pikanäppäin, on keskittymistila ja kirjoituskonetila, ja tekstikoko muuttuu näppäinpainalluksella.
- Vaalea ja tumma väriteema sekä omat teemat.
- Mitään ei tarvitse tallentaa käsin. Ala kirjoittaa, niin muistiinpano on jo tallessa sovelluksessa, kunnes annat sille paikan levyllä, samaan tapaan kuin Sublime Textissä.
- Kolme tapaa pitää muistiinpanot useilla laitteilla:
  - lähetä muistiinpano minkä tahansa laitteesi sovelluksen kautta;
  - pidä kansio iCloud Drivessa, Dropboxissa, OneDrivessa tai muussa kansiosynkronoinnissa;
  - synkronoi Gitillä. Git on sisäänrakennettuna puhelin- ja tablettisovelluksissa. Tietokoneella Washi käyttää koneellasi olevaa Gitiä, ja sovelluksessa on apuri sen käyttöön.
- Työn alla: asettelu taittuvalle iPhone Duolle.

Kaikki on kuvattu vaihe vaiheelta [käyttöoppaassa](/docs/).

## Miten se on tehty {#how}

Washi on kirjoitettu Rustilla, ja se piirtää oman käyttöliittymänsä [GPUI](https://www.gpui.rs/):lla, samalla kehyksellä, jolla [Zed](https://zed.dev/)-editori on tehty. Sisällä ei ole verkkosivua: se käynnistyy nopeasti ja pysyy kevyenä.

Yksi koodipohja palvelee kaikkia viittä alustaa. GPUI toimii Macilla, Windowsilla ja Linuxilla; iPhonelle, iPadille ja Androidille Washillä on siitä omat porttauksensa. Käyttöliittymä on käännetty 34 kielelle, ja niin on tämä sivustokin.

Ensimmäinen rivi kirjoitettiin 29. marraskuuta 2026, ja versio 1.0 julkaistiin samana päivänä. Ensimmäisellä viikollaan Washistä julkaistiin 14 versiota. Suurin osa koodista on kirjoitettu yhdessä tekoälykoodausavustajan kanssa: jokaisen itseään kunnioittavan kehittäjän on jossain vaiheessa kirjoitettava tekstieditori, ja tämä on minun.

Jokainen versio käännetään kaikille viidelle alustalle GitHubin ilmaisilla koontikoneilla. Se vie aikaa, joten uusia versioita tulee kahden–neljän viikon välein.

## Mitä seuraavaksi {#next}

- Pienemmät sovellukset: käännöksissä on yhä paljon virheenjäljitystietoa.
- Suurten tiedostojen nopeampi avaaminen.
- Viimeistelyä kaikilla alustoilla. Testaan enimmäkseen Macilla ja iPhonella; Windows, Linux ja Android toimivat, mutta kaipaavat enemmän huomiota.
- Parempi tuntuma kokonaisuutena, pienissä yksityiskohdissa.
- Lisää automaattisia testejä kaikilla alustoilla.

## Kiitokset {#thanks}

Washiä ei olisi ilman Zedin tiimiä ja yhteisöä ja heidän GPUI:taan. Se nojaa myös [Typstiin](https://typst.app/) PDF:n ja diojen osalta, RaTeXiin kaavoissa, merman-kirjastoon Mermaidissa, cosmic-textiin tekstissä, syntectiin ja tree-sitteriin koodin korostuksessa, libgit2:een Gitissä puhelimilla, [Pandociin](https://pandoc.org/) EPUBissa ja LaTeXissa sekä moniin muihin avoimen lähdekoodin projekteihin.

## Tule mukaan {#join}

Jos tällainen tapa tehdä asioita on sinulle läheinen, tervetuloa. Käytä Washiä, [kerro ongelmista ja ideoista](https://github.com/alexrett/washi/issues) ja lähetä muutoksia [GitHubissa](https://github.com/alexrett/washi). Tekstin kirjoittamisen pitäisi olla mukavaa, millä tahansa laitteella, ja ilmaista.
