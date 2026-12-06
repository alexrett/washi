---
title: Synkroniser noter med Git i Washi på computer og mobil
description: Opsæt Git i Washi: commit, pull, push og synkroniser fra sidepanelet på Mac, Windows og Linux, og synkroniser via HTTPS eller SSH på iPhone, iPad og Android.
nav: Git og synkronisering
h1: Git og synkronisering
lead: Gem dine noter i et Git-repository, så har du de samme noter på alle computere og telefoner, med hele historikken bevaret.
---

Washi har ingen sky af sin egen. Hvis du vil have de samme noter overalt, så gem dem i et Git-repository, for eksempel et privat repository på GitHub, GitLab eller din egen server. På iPhone og iPad er iCloud Drive den anden mulighed.

## På computeren {#on-the-computer}

### Det skal du bruge {#what-you-need}

Washi kører den `git`-kommando, der er installeret på computeren, så dine egne Git-indstillinger, SSH-nøgler og gemte adgangskoder gælder.

| System | Installer Git |
|---|---|
| macOS | Kør `xcode-select --install` i Terminal, eller `brew install git` |
| Windows | Installer [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` eller din distributions pakke |

### Opret et repository {#set-up-a-repository}

Hvis dine noter allerede ligger i et repository, så spring til trin 3.

1. Opret et tomt privat repository, for eksempel på GitHub: **New repository**, giv det navnet `notes`, og vælg **Private**.
2. Klon det i en terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. I Washi skal du vælge Arkiv → Åbn mappe (<kbd>cmd-shift-o</kbd>) og vælge mappen.

Nederst på sidepanelets fane **Filer** vises nu Git-panelet: grenen, antallet af ændrede filer, et felt til commit-beskeden og fire knapper.

Noter, der endnu ikke ligger i et repository, kan gøres til et med `git init` i deres mappe og derefter `git remote add origin <address>`.

### Git-panelet {#the-git-panel}

| Knap | Hvad den gør | Svarer til |
|---|---|---|
| Commit | Gemmer alle ændringer i mappen i historikken. | `git add -A` og `git commit` |
| Pull | Henter commits fra serveren og beholder dine ændringer, der ikke er committet. | `git pull --rebase --autostash` |
| Push | Sender dine commits til serveren. | `git push` |
| Synkroniser | Commit, derefter Pull, derefter Push, og stopper ved første problem. | alle tre |

- **Commit-beskeden** er valgfri. Uden en besked skriver Washi en ud fra filnavnene, fx »Update notes: Plan.md and Ideas.md«.
- <kbd>enter</kbd> i beskedfeltet laver et commit.
- **Uden et fjernlager** laver Synkroniser kun et commit.
- **En gren, der aldrig er blevet pushet**, sendes til `origin` (eller det eneste fjernlager) og sættes til at følge det, som `git push -u origin <branch>` ville gøre.

Det meste af tiden er **Synkroniser** den eneste knap, du har brug for: skriv, tryk på Synkroniser, og den anden computer får noterne ved sin næste synkronisering.

### Bogstaver ved filer i sidepanelet {#file-letters-in-the-sidebar}

| Bogstav | Betydning |
|---|---|
| M | Ændret siden sidste commit |
| A | Tilføjet til næste commit |
| U | Ny, endnu ikke i Git |
| R | Omdøbt |
| D | Slettet |
| ! | I konflikt |

En mappe med ændringer indeni markeres også.

### Konflikter {#conflicts}

Når de samme linjer er ændret på to computere, stopper Pull eller Synkroniser og siger det, for eksempel »Rebase stoppede: konflikter i 1 filer. Ret dem, og vælg derefter Fortsæt.« Filerne i konflikt er markeret med `!`.

1. Åbn hver markeret note. Git har sat begge versioner ind i den mellem markeringslinjer:
  ```text
  <<<<<<< HEAD
  Teksten fra serveren
  =======
  Din tekst
  >>>>>>> Dit commit
  ```
2. Rediger noten, så den indeholder det, du vil beholde, slet markeringslinjerne, og gem.
3. Tryk på **Fortsæt**.

**Afbryd** opgiver i stedet og sætter alt tilbage, som det var før Pull.

### Log ind {#signing-in}

Hvis Washi siger »Git kunne ikke logge ind på fjernlageret«, har Git på denne computer endnu ikke adgang til repositoryet. Sæt det op én gang i en terminal; derefter bruger Washi samme login. Hver af disse virker:

- **GitHub CLI:** `gh auth login` og derefter `gh auth setup-git`.
- **SSH:** lav en nøgle med `ssh-keygen -t ed25519`, føj den offentlige nøgle til din konto (på GitHub: Settings → SSH and GPG keys), og klon med adressen `git@github.com:you/notes.git`.
- **En adgangskodeadministrator:** Git for Windows og Macens nøglering husker adgangskoden eller tokenet efter første `git pull` i en terminal.

## På iPhone, iPad og Android {#on-iphone-ipad-and-android}

Mobilapps kræver ikke, at Git er installeret: synkronisering er indbygget.

### Log ind med GitHub {#sign-in-with-github}

1. Åbn Indstillinger → **Gem noter** → **Git-arkiv**.
2. Tryk på **Log ind med GitHub** og derefter **Kopiér kode og åbn GitHub**.
3. Indsæt koden på GitHub-siden, og giv adgang. Washi venter og fortsætter af sig selv.
4. Vælg et repository til noter, eller tryk på **Nyt arkiv** for at oprette et; det kan være privat.

Washi kloner repositoryet til en mappe på enheden og gemmer dine noter der.

### Enhver anden Git-server {#any-other-git-server}

Vælg **Anden server** eller **Konfigurer manuelt**, og udfyld:

- **Adresse**: `https://…/notes.git` eller `git@…:you/notes.git`.
- **Gren**: lad den være tom for repositoryets standard.
- Til en HTTPS-adresse: **Brugernavn** og et **Adgangstoken**: et personligt adgangstoken med læse- og skriveadgang til repositoryet. Tokenet gemmes i nøgleringen på iPhone og iPad og krypteret på Android.
- Til en SSH-adresse: en **SSH-nøgle**: tryk på **Opret nøgle**, derefter **Kopiér offentlig nøgle**, og føj den til serveren. På GitHub er det Settings → SSH and GPG keys eller repositoryets deploy keys med skriveadgang. Eller tryk på **Indsæt privat nøgle** for at bruge en nøgle, du allerede har, med dens adgangssætning, hvis den har en.
- **Forfatterens navn** og **Forfatterens e-mail** til dine commits.

Tryk derefter på **Klon og brug**.

### Sådan virker synkronisering på mobil {#how-mobile-sync-works}

- Med **Synkroniser automatisk** slået til synkroniserer Washi, når appen åbnes, og når du forlader en note.
- Knappen **Synkroniser** i Indstillinger synkroniserer når som helst.
- Synkronisering committer dine ændringer, henter serverens og sender dine.
- Den stopper aldrig ved en konflikt. Når en note er ændret begge steder, bliver din version, og serverens gemmes ved siden af som `Plan (conflict 3f2a9c1).md`. Sammenlign de to, behold det, du vil have, og slet kopien.
- Hvis en servers SSH-nøgle ikke er den samme som før, nægter Washi at oprette forbindelse og siger det, for at beskytte dig mod en falsk server.

## Uden Git {#without-git}

- **iCloud Drive** (iPhone, iPad og Mac): på iOS skal du vælge Indstillinger → Gem noter → **iCloud Drive**. På Mac åbner du iCloud Drive-mappen i Washi med Arkiv → Åbn mappe.
- **Enhver synkroniseret mappe**: Dropbox-, OneDrive-, Google Drive- eller Syncthing-mapper virker som alle andre mapper på computeren. Åbn dem med Arkiv → Åbn mappe.
