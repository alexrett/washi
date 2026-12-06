---
title: Sinkronizacija s Gitom u Washiju na računalu i mobitelu
description: Git u Washiju: commit, pull, push i sinkronizacija iz rubnog stupca na Macu, Windowsima i Linuxu te preko HTTPS-a ili SSH-a na iPhoneu, iPadu i Androidu.
nav: Git i sinkronizacija
h1: Git i sinkronizacija
lead: Čuvajte bilješke u Git repozitoriju i iste će se bilješke pojaviti na svakom računalu i telefonu, s cijelom poviješću.
---

Washi nema vlastiti oblak. Da biste imali iste bilješke posvuda, čuvajte ih u Git repozitoriju, na primjer u privatnom repozitoriju na GitHubu, GitLabu ili vlastitom poslužitelju. Na iPhoneu i iPadu druga je mogućnost iCloud Drive.

## Na računalu {#on-the-computer}

### Što vam treba {#what-you-need}

Washi pokreće naredbu `git` instaliranu na računalu, pa vrijede vaše Git postavke, SSH ključevi i spremljene lozinke.

| Sustav | Instalacija Gita |
|---|---|
| macOS | Pokrenite `xcode-select --install` u Terminalu ili `brew install git` |
| Windows | Instalirajte [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` ili paket vaše distribucije |

### Postavljanje repozitorija {#set-up-a-repository}

Ako su vam bilješke već u repozitoriju, prijeđite na 3. korak.

1. Izradite prazan privatni repozitorij, na primjer na GitHubu: **New repository**, nazovite ga `notes`, odaberite **Private**.
2. Klonirajte ga u terminalu:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. U Washiju odaberite Datoteka → Otvori mapu (<kbd>cmd-shift-o</kbd>) i izaberite mapu.

Na dnu kartice **Datoteke** u rubnom stupcu sada se prikazuje ploča Git: grana, broj promijenjenih datoteka, polje za poruku commita i četiri gumba.

Bilješke koje još nisu u repozitoriju možete pretvoriti u repozitorij naredbom `git init` u njihovoj mapi, a zatim `git remote add origin <address>`.

### Ploča Git {#the-git-panel}

| Gumb | Što radi | Isto kao |
|---|---|---|
| Commit | Sprema sve promjene u mapi u povijest. | `git add -A` i `git commit` |
| Pull | Preuzima commitove s poslužitelja i čuva vaše necommitane promjene. | `git pull --rebase --autostash` |
| Push | Šalje vaše commitove na poslužitelj. | `git push` |
| Sinkroniziraj | Commit, zatim Pull, zatim Push, uz zaustavljanje kod prvog problema. | sve tri |

- **Poruka commita** nije obavezna. Bez nje Washi sam sastavi poruku od naziva datoteka, npr. „Update notes: Plan.md and Ideas.md“.
- <kbd>enter</kbd> u polju za poruku izvršava commit.
- **Bez udaljenog repozitorija** Sinkroniziraj samo izvršava commit.
- **Grana koja nikad nije poslana** šalje se na `origin` (ili jedini udaljeni repozitorij) i postavlja da ga prati, kao što bi to učinio `git push -u origin <branch>`.

Uglavnom vam treba samo gumb **Sinkroniziraj**: pišete, pritisnete Sinkroniziraj, a drugo računalo dobiva bilješke pri sljedećoj sinkronizaciji.

### Slova uz datoteke u rubnom stupcu {#file-letters-in-the-sidebar}

| Slovo | Značenje |
|---|---|
| M | Izmijenjeno od posljednjeg commita |
| A | Dodano u sljedeći commit |
| U | Novo, još nije u Gitu |
| R | Preimenovano |
| D | Izbrisano |
| ! | U sukobu |

Označena je i mapa u kojoj ima promjena.

### Sukobi {#conflicts}

Kad su se isti retci promijenili na dva računala, Pull ili Sinkroniziraj se zaustavlja i to javlja, na primjer „Rebase je zaustavljen: sukobi u datotekama (1). Riješite ih, zatim odaberite Nastavi.“ Datoteke u sukobu označene su s `!`.

1. Otvorite svaku označenu bilješku. Git je u nju stavio obje verzije, između redaka s oznakama:
  ```text
  <<<<<<< HEAD
  Tekst s poslužitelja
  =======
  Vaš tekst
  >>>>>>> Vaš commit
  ```
2. Uredite bilješku tako da zadržite ono što želite, izbrišite retke s oznakama i spremite.
3. Pritisnite **Nastavi**.

**Prekini** odustaje i vraća sve kako je bilo prije Pulla.

### Prijava {#signing-in}

Ako Washi javi „Git se nije mogao prijaviti na udaljeni repozitorij“, Git na ovom računalu još nema pristup repozitoriju. Postavite to jednom u terminalu; Washi poslije koristi istu prijavu. Radi bilo što od ovoga:

- **GitHub CLI:** `gh auth login`, zatim `gh auth setup-git`.
- **SSH:** izradite ključ naredbom `ssh-keygen -t ed25519`, dodajte javni ključ na svoj račun (na GitHubu: Settings → SSH and GPG keys) i klonirajte pomoću adrese `git@github.com:you/notes.git`.
- **Upravitelj vjerodajnica:** Git for Windows i Privjesak ključeva na Macu pamte lozinku ili token nakon prvog `git pull` u terminalu.

## Na iPhoneu, iPadu i Androidu {#on-iphone-ipad-and-android}

Mobilnim aplikacijama ne treba instalirani Git: sinkronizacija je ugrađena.

### Prijava putem GitHuba {#sign-in-with-github}

1. Otvorite Postavke → **Gdje čuvati bilješke** → **Git repozitorij**.
2. Dodirnite **Prijava putem GitHuba**, zatim **Kopiraj kôd i otvori GitHub**.
3. Zalijepite kôd na stranici GitHuba i dopustite pristup. Washi čeka i nastavlja sam.
4. Odaberite repozitorij za bilješke ili dodirnite **Novi repozitorij** da ga izradite; može biti privatan.

Washi klonira repozitorij u mapu na uređaju i ondje čuva vaše bilješke.

### Bilo koji drugi Git poslužitelj {#any-other-git-server}

Odaberite **Drugi poslužitelj** ili **Postavi ručno** i ispunite:

- **Adresa**: `https://…/notes.git` ili `git@…:you/notes.git`.
- **Grana**: ostavite prazno za zadanu granu repozitorija.
- Za HTTPS adresu **Korisničko ime** i **Pristupni token**: osobni pristupni token s pravom čitanja i pisanja u repozitorij. Token se na iPhoneu i iPadu čuva u Privjesku ključeva, a na Androidu šifriran.
- Za SSH adresu **SSH ključ**: dodirnite **Stvori ključ**, zatim **Kopiraj javni ključ** i dodajte ga na poslužitelj. Na GitHubu je to Settings → SSH and GPG keys ili ključevi za postavljanje (deploy keys) repozitorija s pravom pisanja. Ili dodirnite **Zalijepi privatni ključ** da biste koristili ključ koji već imate, s njegovom zaporkom ako je ima.
- **Ime autora** i **E-pošta autora** za vaše commitove.

Zatim dodirnite **Kloniraj i koristi**.

### Kako radi sinkronizacija na mobitelu {#how-mobile-sync-works}

- Kad je uključeno **Sinkroniziraj automatski**, Washi se sinkronizira pri otvaranju i nakon što izađete iz bilješke.
- Gumb **Sinkroniziraj** u Postavkama sinkronizira u bilo kojem trenutku.
- Sinkronizacija izvršava commit vaših promjena, preuzima promjene s poslužitelja i šalje vaše.
- Nikad se ne zaustavlja zbog sukoba. Kad se bilješka promijenila na obje strane, vaša verzija ostaje, a verzija s poslužitelja sprema se pokraj nje kao `Plan (conflict 3f2a9c1).md`. Usporedite ih, zadržite što želite i izbrišite kopiju.
- Ako SSH ključ poslužitelja nije onaj koji je imao prije, Washi se odbija povezati i to javlja, kako bi vas zaštitio od lažnog poslužitelja.

## Bez Gita {#without-git}

- **iCloud Drive** (iPhone, iPad i Mac): na iOS-u odaberite Postavke → Gdje čuvati bilješke → **iCloud Drive**. Na Macu otvorite mapu iCloud Drive u Washiju pomoću Datoteka → Otvori mapu.
- **Bilo koja sinkronizirana mapa**: mape Dropbox, OneDrive, Google Drive ili Syncthing rade kao i svaka druga mapa na računalu. Otvorite ih pomoću Datoteka → Otvori mapu.
