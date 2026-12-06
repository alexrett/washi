---
title: Synchronizácia poznámok cez Git vo Washi
description: Nastavte Git vo Washi: commit, pull, push a synchronizácia z bočného panela na Macu, vo Windows a Linuxe a cez HTTPS či SSH na iPhone, iPade a Androide.
nav: Git a synchronizácia
h1: Git a synchronizácia
lead: Majte poznámky v repozitári Git a tie isté poznámky sa objavia na každom počítači aj telefóne, s celou históriou.
---

Washi nemá vlastný cloud. Ak chcete mať rovnaké poznámky všade, uchovávajte ich v repozitári Git, napríklad v súkromnom repozitári na GitHube, GitLabe alebo na vlastnom serveri. Na iPhone a iPade je ďalšou možnosťou iCloud Drive.

## V počítači {#on-the-computer}

### Čo potrebujete {#what-you-need}

Washi spúšťa príkaz `git` nainštalovaný v počítači, takže platia vaše vlastné nastavenia Gitu, kľúče SSH aj uložené heslá.

| Systém | Inštalácia Gitu |
|---|---|
| macOS | Spustite v Termináli `xcode-select --install` alebo `brew install git` |
| Windows | Nainštalujte [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` alebo balík vašej distribúcie |

### Nastavenie repozitára {#set-up-a-repository}

Ak už sú vaše poznámky v repozitári, prejdite na krok 3.

1. Vytvorte prázdny súkromný repozitár, napríklad na GitHube: **New repository**, pomenujte ho `notes`, zvoľte **Private**.
2. Naklonujte ho v termináli:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Vo Washi použite Súbor → Otvoriť priečinok (<kbd>cmd-shift-o</kbd>) a vyberte priečinok.

V dolnej časti karty **Súbory** na bočnom paneli sa teraz zobrazí panel Git: vetva, počet zmenených súborov, pole na správu commitu a štyri tlačidlá.

Poznámky, ktoré ešte nie sú v repozitári, z neho urobíte príkazom `git init` v ich priečinku a potom `git remote add origin <address>`.

### Panel Git {#the-git-panel}

| Tlačidlo | Čo robí | To isté ako |
|---|---|---|
| Commit | Uloží všetky zmeny v priečinku do histórie. | `git add -A` a `git commit` |
| Stiahnuť zmeny (pull) | Stiahne commity zo servera a ponechá vaše necommitnuté zmeny. | `git pull --rebase --autostash` |
| Odoslať zmeny (push) | Odošle vaše commity na server. | `git push` |
| Synchronizovať | Commit, potom pull, potom push; zastaví sa pri prvom probléme. | všetky tri |

- **Správa commitu** je nepovinná. Ak ju nenapíšete, Washi ju zostaví z názvov súborov, napríklad „Update notes: Plan.md and Ideas.md“.
- <kbd>enter</kbd> v poli správy vytvorí commit.
- **Bez vzdialeného repozitára** Synchronizovať len vytvorí commit.
- **Vetva, ktorá ešte nikdy nebola odoslaná**, sa odošle do `origin` (alebo do jediného vzdialeného repozitára) a nastaví sa na jeho sledovanie, ako by to urobil `git push -u origin <branch>`.

Väčšinou vám stačí jediné tlačidlo, **Synchronizovať**: píšte, stlačte Synchronizovať a druhý počítač dostane poznámky pri svojej ďalšej synchronizácii.

### Písmená pri súboroch na bočnom paneli {#file-letters-in-the-sidebar}

| Písmeno | Význam |
|---|---|
| M | Zmenený od posledného commitu |
| A | Pridaný do ďalšieho commitu |
| U | Nový, zatiaľ nie je v Gite |
| R | Premenovaný |
| D | Vymazaný |
| ! | V konflikte |

Označený je aj priečinok, v ktorom sú zmeny.

### Konflikty {#conflicts}

Keď sa tie isté riadky zmenili na dvoch počítačoch, pull alebo synchronizácia sa zastaví a oznámi to, napríklad „Operácia Rebase sa zastavila: konflikty v súboroch (1). Vyriešte ich a potom kliknite na Pokračovať.“ Súbory v konflikte sú označené `!`.

1. Otvorte každú označenú poznámku. Git do nej vložil obe verzie medzi značkovacie riadky:
  ```text
  <<<<<<< HEAD
  Text zo servera
  =======
  Váš text
  >>>>>>> Váš commit
  ```
2. Upravte poznámku tak, aby obsahovala, čo chcete, vymažte značkovacie riadky a uložte ju.
3. Stlačte **Pokračovať**.

**Prerušiť** naopak všetko vzdá a vráti stav spred pullu.

### Prihlásenie {#signing-in}

Ak Washi hlási „Git sa nemohol prihlásiť do vzdialeného repozitára.“, Git v tomto počítači ešte nemá prístup k repozitáru. Nastavte ho raz v termináli; Washi potom používa to isté prihlásenie. Funguje ktorákoľvek z týchto možností:

- **GitHub CLI:** `gh auth login` a potom `gh auth setup-git`.
- **SSH:** vytvorte kľúč príkazom `ssh-keygen -t ed25519`, pridajte verejný kľúč do svojho účtu (na GitHube: Settings → SSH and GPG keys) a klonujte cez adresu `git@github.com:you/notes.git`.
- **Správca poverení:** Git for Windows a Kľúčenka na Macu si heslo alebo token zapamätajú po prvom `git pull` v termináli.

## Na iPhone, iPade a Androide {#on-iphone-ipad-and-android}

Mobilné aplikácie nepotrebujú nainštalovaný Git: synchronizáciu majú vstavanú.

### Prihlásenie cez GitHub {#sign-in-with-github}

1. Otvorte Nastavenia → **Kde uchovávať poznámky** → **Repozitár Git**.
2. Ťuknite na **Prihlásiť sa cez GitHub** a potom na **Skopírovať kód a otvoriť GitHub**.
3. Vložte kód na stránke GitHubu a povoľte prístup. Washi počká a pokračuje sám.
4. Vyberte repozitár pre poznámky alebo ťuknite na **Nový repozitár** a vytvorte ho; môže byť súkromný.

Washi naklonuje repozitár do priečinka v zariadení a uchováva v ňom vaše poznámky.

### Akýkoľvek iný server Git {#any-other-git-server}

Zvoľte **Iný server** alebo **Nastaviť ručne** a vyplňte:

- **Adresa**: `https://…/notes.git` alebo `git@…:you/notes.git`.
- **Vetva**: nechajte prázdne pre predvolenú vetvu repozitára.
- Pre adresu HTTPS **Používateľské meno** a **Prístupový token**: osobný prístupový token s právom čítať a zapisovať do repozitára. Token sa uchováva v Kľúčenke na iPhone a iPade a zašifrovaný v Androide.
- Pre adresu SSH **Kľúč SSH**: ťuknite na **Vytvoriť kľúč**, potom na **Kopírovať verejný kľúč** a pridajte ho na server. Na GitHube je to Settings → SSH and GPG keys alebo kľúče nasadenia (deploy keys) repozitára s právom zápisu. Alebo ťuknite na **Vložiť súkromný kľúč** a použite kľúč, ktorý už máte, aj s heslom, ak nejaké má.
- **Meno autora** a **E-mail autora** pre vaše commity.

Potom ťuknite na **Klonovať a používať**.

### Ako funguje synchronizácia v mobile {#how-mobile-sync-works}

- Keď je zapnuté **Synchronizovať automaticky**, Washi sa synchronizuje pri otvorení a po opustení poznámky.
- Tlačidlo **Synchronizovať** v Nastaveniach synchronizuje kedykoľvek.
- Synchronizácia commitne vaše zmeny, stiahne zmeny zo servera a odošle vaše.
- Pri konflikte sa nikdy nezastaví. Keď sa poznámka zmenila na oboch stranách, vaša verzia zostane a verzia zo servera sa uloží vedľa nej ako `Plan (conflict 3f2a9c1).md`. Porovnajte ich, ponechajte, čo chcete, a kópiu vymažte.
- Ak kľúč SSH servera nie je ten, ktorý mal predtým, Washi sa odmietne pripojiť a oznámi to, aby vás chránil pred falošným serverom.

## Bez Gitu {#without-git}

- **iCloud Drive** (iPhone, iPad a Mac): v iOS zvoľte Nastavenia → Kde uchovávať poznámky → **iCloud Drive**. Na Macu otvorte priečinok iCloud Drive vo Washi cez Súbor → Otvoriť priečinok.
- **Akýkoľvek synchronizovaný priečinok**: priečinky Dropbox, OneDrive, Google Drive alebo Syncthing fungujú ako ktorýkoľvek iný priečinok v počítači. Otvorte ich cez Súbor → Otvoriť priečinok.
