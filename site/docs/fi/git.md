---
title: Synkronoi muistiinpanot Gitillä Washissa ja mobiilissa
description: Git Washissa: commit, pull, push ja synkronointi sivupalkista Macilla, Windowsilla ja Linuxilla, HTTPS- tai SSH-synkronointi iPhonella, iPadilla ja Androidilla.
nav: Git ja synkronointi
h1: Git ja synkronointi
lead: Säilytä muistiinpanot Git-repositoriossa, niin samat muistiinpanot näkyvät jokaisella tietokoneella ja puhelimella, ja koko historia säilyy.
---

Washilla ei ole omaa pilvipalvelua. Jos haluat samat muistiinpanot kaikkialle, säilytä ne Git-repositoriossa, esimerkiksi yksityisessä repositoriossa GitHubissa, GitLabissa tai omalla palvelimellasi. iPhonella ja iPadilla toinen vaihtoehto on iCloud Drive.

## Tietokoneella {#on-the-computer}

### Mitä tarvitset {#what-you-need}

Washi käyttää tietokoneeseen asennettua `git`-komentoa, joten omat Git-asetuksesi, SSH-avaimesi ja tallennetut salasanasi ovat voimassa.

| Järjestelmä | Asenna Git |
|---|---|
| macOS | Suorita Päätteessä `xcode-select --install` tai `brew install git` |
| Windows | Asenna [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` tai jakelusi paketti |

### Repositorion käyttöönotto {#set-up-a-repository}

Jos muistiinpanosi ovat jo repositoriossa, siirry vaiheeseen 3.

1. Luo tyhjä yksityinen repositorio, esimerkiksi GitHubissa: **New repository**, anna nimeksi `notes`, valitse **Private**.
2. Kloonaa se päätteessä:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Valitse Washissa Arkisto → Avaa kansio (<kbd>cmd-shift-o</kbd>) ja valitse kansio.

Sivupalkin **Tiedostot**-välilehden alaosassa näkyy nyt Git-paneeli: haara, muuttuneiden tiedostojen määrä, kenttä commit-viestille ja neljä painiketta.

Muistiinpanot, jotka eivät vielä ole repositoriossa, saa repositorioksi komennolla `git init` niiden kansiossa ja sen jälkeen komennolla `git remote add origin <address>`.

### Git-paneeli {#the-git-panel}

| Painike | Mitä se tekee | Vastaa komentoa |
|---|---|---|
| Commit | Tallentaa kaikki kansion muutokset historiaan. | `git add -A` ja `git commit` |
| Pull | Hakee commitit palvelimelta ja säilyttää commitoimattomat muutoksesi. | `git pull --rebase --autostash` |
| Push | Lähettää commitisi palvelimelle. | `git push` |
| Synkronoi | Commit, sitten Pull, sitten Push; pysähtyy ensimmäiseen ongelmaan. | kaikki kolme |

- **Commit-viesti** on valinnainen. Jos sitä ei ole, Washi kirjoittaa sen tiedostojen nimistä, esimerkiksi ”Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> viestikentässä tekee commitin.
- **Ilman etärepoa** Synkronoi tekee vain commitin.
- **Haara, jota ei ole koskaan pushattu**, lähetetään `origin`-etärepoon (tai ainoaan etärepoon) ja asetetaan seuraamaan sitä, kuten `git push -u origin <branch>` tekisi.

Useimmiten **Synkronoi** on ainoa tarvitsemasi painike: kirjoita, paina Synkronoi, ja toinen tietokone saa muistiinpanot seuraavalla synkronoinnillaan.

### Tiedostojen kirjaimet sivupalkissa {#file-letters-in-the-sidebar}

| Kirjain | Merkitys |
|---|---|
| M | Muutettu edellisen commitin jälkeen |
| A | Lisätty seuraavaan commitiin |
| U | Uusi, ei vielä Gitissä |
| R | Nimetty uudelleen |
| D | Poistettu |
| ! | Ristiriidassa |

Myös kansio, jonka sisällä on muutoksia, merkitään.

### Ristiriidat {#conflicts}

Kun samat rivit ovat muuttuneet kahdella tietokoneella, Pull tai Synkronoi pysähtyy ja kertoo sen, esimerkiksi ”Rebase pysähtyi: ristiriitoja 1 tiedostossa. Korjaa ne ja valitse Jatka.” Ristiriidassa olevat tiedostot merkitään `!`-merkillä.

1. Avaa jokainen merkitty muistiinpano. Git on lisännyt siihen molemmat versiot merkkirivien väliin:
  ```text
  <<<<<<< HEAD
  Teksti palvelimelta
  =======
  Sinun tekstisi
  >>>>>>> Sinun commitisi
  ```
2. Muokkaa muistiinpanoa niin, että siihen jää haluamasi, poista merkkirivit ja tallenna.
3. Paina **Jatka**.

**Keskeytä** luopuu sen sijaan ja palauttaa kaiken siihen tilaan, jossa se oli ennen Pull-toimintoa.

### Kirjautuminen {#signing-in}

Jos Washi sanoo ”Git ei voinut kirjautua etärepoon”, tämän tietokoneen Gitillä ei vielä ole pääsyä repositorioon. Määritä se kerran päätteessä; sen jälkeen Washi käyttää samaa kirjautumista. Mikä tahansa näistä toimii:

- **GitHub CLI:** `gh auth login`, sitten `gh auth setup-git`.
- **SSH:** luo avain komennolla `ssh-keygen -t ed25519`, lisää julkinen avain tiliisi (GitHubissa: Settings → SSH and GPG keys) ja kloonaa osoitteella `git@github.com:you/notes.git`.
- **Tunnistetietojen hallinta:** Git for Windows ja Macin avainnippu muistavat salasanan tai tunnuksen ensimmäisen päätteessä tehdyn `git pull` -komennon jälkeen.

## iPhonella, iPadilla ja Androidilla {#on-iphone-ipad-and-android}

Mobiilisovellukset eivät tarvitse asennettua Gitiä: synkronointi on sisäänrakennettu.

### Kirjaudu GitHubilla {#sign-in-with-github}

1. Avaa Asetukset → **Muistiinpanojen sijainti** → **Git-arkisto**.
2. Napauta **Kirjaudu GitHubilla** ja sitten **Kopioi koodi ja avaa GitHub**.
3. Liitä koodi GitHubin sivulle ja salli pääsy. Washi odottaa ja jatkaa itse.
4. Valitse repositorio muistiinpanoille tai luo uusi napauttamalla **Uusi arkisto**; se voi olla yksityinen.

Washi kloonaa repositorion laitteen kansioon ja säilyttää muistiinpanosi siellä.

### Mikä tahansa muu Git-palvelin {#any-other-git-server}

Valitse **Muu palvelin** tai **Määritä käsin** ja täytä:

- **Osoite**: `https://…/notes.git` tai `git@…:you/notes.git`.
- **Haara**: jätä tyhjäksi, niin käytetään repositorion oletushaaraa.
- HTTPS-osoitteelle **Käyttäjänimi** ja **Käyttöoikeustunnus**: henkilökohtainen käyttöoikeustunnus, jolla on luku- ja kirjoitusoikeus repositorioon. Tunnus säilytetään iPhonella ja iPadilla avainnipussa ja Androidilla salattuna.
- SSH-osoitteelle **SSH-avain**: napauta **Luo avain**, sitten **Kopioi julkinen avain**, ja lisää se palvelimelle. GitHubissa se on Settings → SSH and GPG keys tai repositorion deploy keys kirjoitusoikeudella. Voit myös napauttaa **Liitä yksityinen avain** ja käyttää olemassa olevaa avainta, tarvittaessa tunnuslauseen kanssa.
- **Tekijän nimi** ja **Tekijän sähköposti** commiteillesi.

Napauta sitten **Kloonaa ja ota käyttöön**.

### Näin mobiilisynkronointi toimii {#how-mobile-sync-works}

- Kun **Synkronoi automaattisesti** on päällä, Washi synkronoi avautuessaan ja kun poistut muistiinpanosta.
- Asetusten **Synkronoi**-painike synkronoi milloin tahansa.
- Synkronointi commitoi muutoksesi, hakee palvelimen muutokset ja lähettää omasi.
- Se ei koskaan pysähdy ristiriitaan. Kun muistiinpano on muuttunut molemmilla puolilla, sinun versiosi säilyy ja palvelimen versio tallennetaan sen viereen nimellä `Plan (conflict 3f2a9c1).md`. Vertaa niitä, säilytä haluamasi ja poista kopio.
- Jos palvelimen SSH-avain ei ole sama kuin aiemmin, Washi kieltäytyy muodostamasta yhteyttä ja kertoo sen. Näin se suojaa sinua väärennetyltä palvelimelta.

## Ilman Gitiä {#without-git}

- **iCloud Drive** (iPhone, iPad ja Mac): valitse iOS:ssä Asetukset → Muistiinpanojen sijainti → **iCloud Drive**. Avaa Macilla iCloud Drive -kansio Washissa kohdasta Arkisto → Avaa kansio.
- **Mikä tahansa synkronoitu kansio**: Dropbox-, OneDrive-, Google Drive- tai Syncthing-kansiot toimivat kuten mikä tahansa muu tietokoneen kansio. Avaa ne kohdasta Arkisto → Avaa kansio.
