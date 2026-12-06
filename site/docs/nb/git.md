---
title: Synkroniser notater med Git i Washi på datamaskin og mobil
description: Sett opp Git i Washi: commit, pull, push og synk fra sidepanelet på Mac, Windows og Linux, og synk via HTTPS eller SSH på iPhone, iPad og Android.
nav: Git og synkronisering
h1: Git og synkronisering
lead: Ha notatene i et Git-repo, så får du de samme notatene på alle datamaskiner og telefoner, med hele historikken bevart.
---

Washi har ingen egen sky. Vil du ha de samme notatene overalt, kan du ha dem i et Git-repo, for eksempel et privat repo på GitHub, GitLab eller din egen tjener. På iPhone og iPad er iCloud Drive det andre alternativet.

## På datamaskinen {#on-the-computer}

### Dette trenger du {#what-you-need}

Washi kjører `git`-kommandoen som er installert på datamaskinen, så dine egne Git-innstillinger, SSH-nøkler og lagrede passord gjelder.

| System | Installer Git |
|---|---|
| macOS | Kjør `xcode-select --install` i Terminal, eller `brew install git` |
| Windows | Installer [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` eller pakken i distribusjonen din |

### Sett opp et repo {#set-up-a-repository}

Ligger notatene allerede i et repo, går du rett til trinn 3.

1. Opprett et tomt privat repo, for eksempel på GitHub: **New repository**, gi det navnet `notes`, velg **Private**.
2. Klon det i en terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. I Washi velger du Arkiv → Åpne mappe (<kbd>cmd-shift-o</kbd>) og mappen.

Nederst i fanen **Filer** i sidepanelet vises nå Git-panelet: grenen, antall endrede filer, et felt for commit-meldingen og fire knapper.

Notater som ikke ligger i et repo ennå, kan gjøres om til et med `git init` i mappen deres, og deretter `git remote add origin <address>`.

### Git-panelet {#the-git-panel}

| Knapp | Hva den gjør | Tilsvarer |
|---|---|---|
| Commit | Lagrer alle endringer i mappen i historikken. | `git add -A` og `git commit` |
| Pull | Henter commits fra tjeneren og beholder endringene du ikke har committet. | `git pull --rebase --autostash` |
| Push | Sender commitene dine til tjeneren. | `git push` |
| Synkroniser | Commit, så Pull, så Push, og stopper ved første problem. | alle tre |

- **Commit-meldingen** er valgfri. Uten en melding lager Washi en ut fra filnavnene, for eksempel «Update notes: Plan.md and Ideas.md».
- <kbd>enter</kbd> i meldingsfeltet committer.
- **Uten fjernlager** gjør Synkroniser bare en commit.
- **En gren som aldri er pushet**, sendes til `origin` (eller det eneste fjernlageret) og settes til å følge det, slik `git push -u origin <branch>` ville gjort.

Som regel er **Synkroniser** den eneste knappen du trenger: skriv, trykk på Synkroniser, så får den andre datamaskinen notatene ved neste synkronisering.

### Bokstaver ved filene i sidepanelet {#file-letters-in-the-sidebar}

| Bokstav | Betydning |
|---|---|
| M | Endret siden forrige commit |
| A | Lagt til i neste commit |
| U | Ny, ikke i Git ennå |
| R | Endret navn |
| D | Slettet |
| ! | I konflikt |

En mappe med endringer inni blir også merket.

### Konflikter {#conflicts}

Når de samme linjene er endret på to datamaskiner, stopper Pull eller Synkroniser og sier fra, for eksempel «Rebase stoppet: konflikter i 1 filer. Løs dem, og velg deretter Fortsett.» Filene med konflikt merkes med `!`.

1. Åpne hvert merkede notat. Git har lagt begge versjonene inn i det, mellom markeringslinjer:
  ```text
  <<<<<<< HEAD
  Teksten fra tjeneren
  =======
  Teksten din
  >>>>>>> Your commit
  ```
2. Rediger notatet så det inneholder det du vil beholde, slett markeringslinjene og lagre.
3. Trykk på **Fortsett**.

**Avbryt** gir opp i stedet og setter alt tilbake slik det var før Pull.

### Pålogging {#signing-in}

Hvis Washi sier «Git kunne ikke logge på fjernlageret», har Git på denne datamaskinen ikke tilgang til repoet ennå. Sett det opp én gang i en terminal; Washi bruker den samme påloggingen etterpå. Alle disse virker:

- **GitHub CLI:** `gh auth login`, deretter `gh auth setup-git`.
- **SSH:** lag en nøkkel med `ssh-keygen -t ed25519`, legg den offentlige nøkkelen til kontoen din (på GitHub: Settings → SSH and GPG keys), og klon med adressen `git@github.com:you/notes.git`.
- **En legitimasjonsbehandler:** Git for Windows og Nøkkelring på Mac husker passordet eller tokenet etter første `git pull` i en terminal.

## På iPhone, iPad og Android {#on-iphone-ipad-and-android}

Mobilappene trenger ikke Git installert: synkronisering er innebygd.

### Logg på med GitHub {#sign-in-with-github}

1. Åpne Innstillinger → **Oppbevar notater** → **Git-arkiv**.
2. Trykk på **Logg på med GitHub**, og deretter på **Kopier kode og åpne GitHub**.
3. Lim inn koden på GitHub-siden og gi tilgang. Washi venter og fortsetter av seg selv.
4. Velg et repo for notatene, eller trykk på **Nytt arkiv** for å lage et; det kan være privat.

Washi kloner repoet til en mappe på enheten og oppbevarer notatene dine der.

### En hvilken som helst annen Git-tjener {#any-other-git-server}

Velg **Annen tjener** eller **Sett opp manuelt**, og fyll ut:

- **Adresse**: `https://…/notes.git` eller `git@…:you/notes.git`.
- **Gren**: la feltet stå tomt for repoets standardgren.
- For en HTTPS-adresse: **Brukernavn** og et **Tilgangstoken**, et personlig tilgangstoken med lese- og skrivetilgang til repoet. Tokenet lagres i Nøkkelring på iPhone og iPad, og kryptert på Android.
- For en SSH-adresse: en **SSH-nøkkel**. Trykk på **Opprett nøkkel**, deretter **Kopier offentlig nøkkel**, og legg den til på tjeneren. På GitHub er det Settings → SSH and GPG keys, eller repoets deploy keys med skrivetilgang. Du kan også trykke på **Lim inn privat nøkkel** for å bruke en nøkkel du allerede har, med passfrasen hvis den har en.
- **Forfatternavn** og **Forfatterens e-post** for commitene dine.

Trykk deretter på **Klon og bruk**.

### Slik virker synkronisering på mobil {#how-mobile-sync-works}

- Med **Synkroniser automatisk** på synkroniserer Washi når appen åpnes og etter at du forlater et notat.
- Knappen **Synkroniser** i Innstillinger synkroniserer når som helst.
- Synkroniseringen committer endringene dine, henter tjenerens endringer og sender dine.
- Den stopper aldri ved en konflikt. Når et notat er endret på begge sider, blir din versjon værende, og tjenerens lagres ved siden av som `Plan (conflict 3f2a9c1).md`. Sammenlign de to, behold det du vil, og slett kopien.
- Hvis SSH-nøkkelen til en tjener ikke er den samme som før, nekter Washi å koble til og sier fra, for å beskytte deg mot en falsk tjener.

## Uten Git {#without-git}

- **iCloud Drive** (iPhone, iPad og Mac): på iOS velger du Innstillinger → Oppbevar notater → **iCloud Drive**. På Mac åpner du iCloud Drive-mappen i Washi med Arkiv → Åpne mappe.
- **En hvilken som helst synkronisert mappe**: mapper i Dropbox, OneDrive, Google Drive eller Syncthing virker som alle andre mapper på datamaskinen. Åpne dem med Arkiv → Åpne mappe.
