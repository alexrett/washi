---
title: Notities synchroniseren met Git in Washi, desktop en mobiel
description: Git in Washi: committen, pullen, pushen en synchroniseren vanuit de navigatiekolom op Mac, Windows en Linux, en via HTTPS of SSH op iPhone, iPad en Android.
nav: Git en synchronisatie
h1: Git en synchronisatie
lead: Bewaar je notities in een Git-repository en dezelfde notities verschijnen op elke computer en telefoon, met de hele geschiedenis erbij.
---

Washi heeft geen eigen cloud. Wil je overal dezelfde notities, bewaar ze dan in een Git-repository, bijvoorbeeld een privérepository op GitHub, GitLab of je eigen server. Op iPhone en iPad is iCloud Drive de andere keuze.

## Op de computer {#on-the-computer}

### Wat je nodig hebt {#what-you-need}

Washi gebruikt de opdracht `git` die op de computer is geïnstalleerd, dus je eigen Git-instellingen, SSH-sleutels en bewaarde wachtwoorden gelden ook hier.

| Systeem | Git installeren |
|---|---|
| macOS | Voer `xcode-select --install` uit in Terminal, of `brew install git` |
| Windows | Installeer [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` of het pakket van je distributie |

### Een repository instellen {#set-up-a-repository}

Staan je notities al in een repository, ga dan naar stap 3.

1. Maak een lege privérepository, bijvoorbeeld op GitHub: **New repository**, noem hem `notes`, kies **Private**.
2. Kloon hem in een terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Kies in Washi Archief → Open map (<kbd>cmd-shift-o</kbd>) en selecteer de map.

Onderaan het tabblad **Bestanden** van de navigatiekolom staat nu het Git-paneel: de branch, het aantal gewijzigde bestanden, een veld voor het commitbericht en vier knoppen.

Notities die nog niet in een repository staan, maak je er een van met `git init` in hun map, gevolgd door `git remote add origin <address>`.

### Het Git-paneel {#the-git-panel}

| Knop | Wat hij doet | Hetzelfde als |
|---|---|---|
| Commit | Legt elke wijziging in de map vast in de geschiedenis. | `git add -A` en `git commit` |
| Pull | Haalt commits op van de server en behoudt je niet-gecommitte wijzigingen. | `git pull --rebase --autostash` |
| Push | Stuurt je commits naar de server. | `git push` |
| Synchroniseer | Commit, dan Pull, dan Push, en stopt bij het eerste probleem. | alle drie |

- **Het commitbericht** is optioneel. Zonder bericht schrijft Washi er een op basis van de bestandsnamen, zoals ‘Update notes: Plan.md and Ideas.md’.
- <kbd>enter</kbd> in het berichtveld maakt een commit.
- **Zonder remote** maakt Synchroniseer alleen een commit.
- **Een branch die nog nooit is gepusht** gaat naar `origin` (of de enige remote) en volgt die voortaan, zoals `git push -u origin <branch>` zou doen.

Meestal is **Synchroniseer** de enige knop die je nodig hebt: schrijf, druk op Synchroniseer, en de andere computer krijgt de notities bij zijn volgende synchronisatie.

### Letters bij bestanden in de navigatiekolom {#file-letters-in-the-sidebar}

| Letter | Betekenis |
|---|---|
| M | Gewijzigd sinds de laatste commit |
| A | Toegevoegd aan de volgende commit |
| U | Nieuw, nog niet in Git |
| R | Hernoemd |
| D | Verwijderd |
| ! | In conflict |

Een map met wijzigingen erin wordt ook gemarkeerd.

### Conflicten {#conflicts}

Zijn dezelfde regels op twee computers gewijzigd, dan stopt Pull of Synchroniseer en meldt dat, bijvoorbeeld: “Rebase gestopt: conflicten in 1 bestanden. Los ze op en klik dan op ‘Ga door’.” De bestanden met een conflict worden gemarkeerd met `!`.

1. Open elke gemarkeerde notitie. Git heeft er beide versies in gezet, tussen markeringsregels:
  ```text
  <<<<<<< HEAD
  De tekst van de server
  =======
  Jouw tekst
  >>>>>>> Jouw commit
  ```
2. Bewerk de notitie zodat je houdt wat je wilt, verwijder de markeringsregels en bewaar.
3. Druk op **Ga door**.

**Breek af** geeft het in plaats daarvan op en zet alles terug zoals het was vóór de Pull.

### Inloggen {#signing-in}

Meldt Washi ‘Git kon niet inloggen bij de remote’, dan heeft Git op deze computer nog geen toegang tot de repository. Stel het één keer in via een terminal; daarna gebruikt Washi dezelfde aanmelding. Elk van deze manieren werkt:

- **GitHub CLI:** `gh auth login`, en daarna `gh auth setup-git`.
- **SSH:** maak een sleutel met `ssh-keygen -t ed25519`, voeg de openbare sleutel toe aan je account (op GitHub: Settings → SSH and GPG keys) en kloon met het adres `git@github.com:you/notes.git`.
- **Een wachtwoordbeheerder:** Git for Windows en de Sleutelhanger van de Mac onthouden het wachtwoord of token na de eerste `git pull` in een terminal.

## Op iPhone, iPad en Android {#on-iphone-ipad-and-android}

De mobiele apps hebben geen geïnstalleerde Git nodig: synchronisatie is ingebouwd.

### Inloggen met GitHub {#sign-in-with-github}

1. Open Instellingen → **Bewaar notities** → **Git-repository**.
2. Tik op **Log in met GitHub** en daarna op **Kopieer code en open GitHub**.
3. Plak de code op de pagina van GitHub en geef toegang. Washi wacht en gaat zelf verder.
4. Kies een repository voor notities, of tik op **Nieuwe repository** om er een te maken; die mag privé zijn.

Washi kloont de repository naar een map op het apparaat en bewaart je notities daar.

### Elke andere Git-server {#any-other-git-server}

Kies **Andere server** of **Handmatig instellen** en vul in:

- **Adres**: `https://…/notes.git` of `git@…:you/notes.git`.
- **Branch**: laat leeg voor de standaardbranch van de repository.
- Bij een HTTPS-adres: **Gebruikersnaam** en een **Toegangstoken**, een persoonlijk toegangstoken met lees- en schrijftoegang tot de repository. Op iPhone en iPad wordt het token bewaard in de Sleutelhanger, op Android versleuteld.
- Bij een SSH-adres: een **SSH-sleutel**. Tik op **Maak sleutel**, daarna op **Kopieer openbare sleutel**, en voeg die toe aan de server. Op GitHub is dat Settings → SSH and GPG keys, of de deploy keys van de repository met schrijftoegang. Of tik op **Plak privésleutel** om een sleutel te gebruiken die je al hebt, met de wachtwoordzin als die er een heeft.
- **Naam van auteur** en **E-mailadres van auteur** voor je commits.

Tik daarna op **Kloon en gebruik**.

### Zo werkt synchroniseren op mobiel {#how-mobile-sync-works}

- Staat **Synchroniseer automatisch** aan, dan synchroniseert Washi bij het openen en nadat je een notitie verlaat.
- De knop **Synchroniseer** in Instellingen synchroniseert op elk moment.
- Synchroniseren commit je wijzigingen, haalt die van de server op en stuurt de jouwe.
- Het stopt nooit bij een conflict. Is een notitie aan beide kanten gewijzigd, dan blijft jouw versie staan en wordt die van de server ernaast bewaard als `Plan (conflict 3f2a9c1).md`. Vergelijk de twee, houd wat je wilt en verwijder de kopie.
- Is de SSH-sleutel van een server niet meer dezelfde als eerder, dan weigert Washi verbinding te maken en meldt dat, om je te beschermen tegen een nepserver.

## Zonder Git {#without-git}

- **iCloud Drive** (iPhone, iPad en de Mac): kies op iOS Instellingen → Bewaar notities → **iCloud Drive**. Open op de Mac de map iCloud Drive in Washi met Archief → Open map.
- **Elke gesynchroniseerde map**: mappen van Dropbox, OneDrive, Google Drive of Syncthing werken zoals elke andere map op de computer. Open ze met Archief → Open map.
