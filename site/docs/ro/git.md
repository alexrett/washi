---
title: Sincronizează notițele cu Git în Washi, pe desktop și mobil
description: Configurează Git în Washi: commit, pull, push și sincronizare din bara laterală pe Mac, Windows și Linux, prin HTTPS sau SSH pe iPhone, iPad și Android.
nav: Git și sincronizare
h1: Git și sincronizare
lead: Păstrează notițele într-un depozit Git și aceleași notițe apar pe fiecare computer și telefon, cu tot istoricul păstrat.
---

Washi nu are un cloud propriu. Ca să ai aceleași notițe peste tot, păstrează-le într-un depozit Git, de exemplu unul privat pe GitHub, pe GitLab sau pe propriul server. Pe iPhone și iPad, cealaltă variantă este iCloud Drive.

## Pe computer {#on-the-computer}

### De ce ai nevoie {#what-you-need}

Washi rulează comanda `git` instalată pe computer, așa că se aplică propriile tale configurări Git, chei SSH și parole salvate.

| Sistem | Instalarea Git |
|---|---|
| macOS | Rulează `xcode-select --install` în Terminal sau `brew install git` |
| Windows | Instalează [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` sau pachetul distribuției tale |

### Configurează un depozit {#set-up-a-repository}

Dacă notițele tale sunt deja într-un depozit, sari la pasul 3.

1. Creează un depozit privat gol, de exemplu pe GitHub: **New repository**, numește-l `notes`, alege **Private**.
2. Clonează-l într-un terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. În Washi, Fișier → Deschide dosarul (<kbd>cmd-shift-o</kbd>) și alege dosarul.

În partea de jos a filei **Fișiere** din bara laterală apare acum panoul Git: ramura, numărul de fișiere modificate, o casetă pentru mesajul de commit și patru butoane.

Notițele care nu sunt încă într-un depozit pot deveni unul cu `git init` în dosarul lor, apoi `git remote add origin <address>`.

### Panoul Git {#the-git-panel}

| Buton | Ce face | Echivalent cu |
|---|---|---|
| Commit | Salvează în istoric toate modificările din dosar. | `git add -A` și `git commit` |
| Pull | Aduce commit-urile de pe server, păstrând modificările tale necomise. | `git pull --rebase --autostash` |
| Push | Trimite commit-urile tale pe server. | `git push` |
| Sincronizează | Commit, apoi Pull, apoi Push, cu oprire la prima problemă. | toate trei |

- **Mesajul de commit** este opțional. Dacă lipsește, Washi scrie unul din numele fișierelor, de exemplu „Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> în caseta mesajului face commit.
- **Fără un remote**, Sincronizează doar face commit.
- **O ramură care n-a fost niciodată trimisă cu push** merge în `origin` (sau în singurul remote) și este setată să-l urmărească, cum ar face `git push -u origin <branch>`.

De cele mai multe ori, **Sincronizează** este singurul buton de care ai nevoie: scrii, apeși Sincronizează, iar celălalt computer primește notițele la următoarea lui sincronizare.

### Literele fișierelor din bara laterală {#file-letters-in-the-sidebar}

| Literă | Înseamnă |
|---|---|
| M | Modificat de la ultimul commit |
| A | Adăugat la următorul commit |
| U | Nou, încă nu e în Git |
| R | Redenumit |
| D | Șters |
| ! | În conflict |

Un dosar cu modificări înăuntru este marcat și el.

### Conflicte {#conflicts}

Când aceleași rânduri s-au schimbat pe două computere, Pull sau Sincronizează se oprește și îți spune, de exemplu „Rebase oprit: conflicte în fișiere (1). Rezolvă-le, apoi apasă Continuă.” Fișierele în conflict sunt marcate cu `!`.

1. Deschide fiecare notiță marcată. Git a pus în ea ambele versiuni, între rânduri de marcaj:
  ```text
  <<<<<<< HEAD
  Textul de pe server
  =======
  Textul tău
  >>>>>>> Commit-ul tău
  ```
2. Editează notița ca să păstrezi ce vrei, șterge rândurile de marcaj și salvează.
3. Apasă **Continuă**.

**Abandonează** renunță și readuce totul cum era înainte de Pull.

### Autentificarea {#signing-in}

Dacă Washi spune „Git nu s-a putut autentifica la depozitul remote”, Git de pe acest computer nu are încă acces la depozit. Configurează-l o dată într-un terminal; după aceea Washi folosește aceeași autentificare. Oricare dintre acestea funcționează:

- **GitHub CLI:** `gh auth login`, apoi `gh auth setup-git`.
- **SSH:** creează o cheie cu `ssh-keygen -t ed25519`, adaugă cheia publică în contul tău (pe GitHub: Settings → SSH and GPG keys) și clonează cu adresa `git@github.com:you/notes.git`.
- **Un manager de credențiale:** Git for Windows și Keychain de pe Mac rețin parola sau tokenul după primul `git pull` dintr-un terminal.

## Pe iPhone, iPad și Android {#on-iphone-ipad-and-android}

Aplicațiile mobile nu au nevoie de Git instalat: sincronizarea este integrată.

### Autentificare cu GitHub {#sign-in-with-github}

1. Deschide Configurări → **Păstrează notițele** → **Depozit Git**.
2. Atinge **Autentifică-te cu GitHub**, apoi **Copiază codul și deschide GitHub**.
3. Lipește codul pe pagina GitHub și permite accesul. Washi așteaptă și continuă singur.
4. Alege un depozit pentru notițe sau atinge **Depozit nou** ca să creezi unul; poate fi privat.

Washi clonează depozitul într-un dosar de pe dispozitiv și îți păstrează notițele acolo.

### Orice alt server Git {#any-other-git-server}

Alege **Alt server** sau **Configurează manual** și completează:

- **Adresă**: `https://…/notes.git` sau `git@…:you/notes.git`.
- **Ramură**: las-o goală pentru ramura implicită a depozitului.
- Pentru o adresă HTTPS, **Nume de utilizator** și un **Token de acces**: un token de acces personal cu drept de citire și scriere în depozit. Tokenul este păstrat în Keychain pe iPhone și iPad și criptat pe Android.
- Pentru o adresă SSH, o **Cheie SSH**: atinge **Creează o cheie**, apoi **Copiază cheia publică** și adaug-o pe server. Pe GitHub, asta înseamnă Settings → SSH and GPG keys sau deploy keys ale depozitului, cu drept de scriere. Sau atinge **Lipește cheia privată** ca să folosești o cheie pe care o ai deja, cu fraza ei de acces, dacă are una.
- **Numele autorului** și **E-mailul autorului** pentru commit-urile tale.

Apoi atinge **Clonează și folosește**.

### Cum funcționează sincronizarea pe mobil {#how-mobile-sync-works}

- Cu **Sincronizează automat** activat, Washi sincronizează când se deschide și după ce ieși dintr-o notiță.
- Butonul **Sincronizează** din Configurări sincronizează oricând.
- Sincronizarea face commit modificărilor tale, aduce modificările de pe server și le trimite pe ale tale.
- Nu se oprește niciodată la un conflict. Când o notiță s-a schimbat de ambele părți, versiunea ta rămâne, iar cea de pe server se salvează lângă ea ca `Plan (conflict 3f2a9c1).md`. Compară-le, păstrează ce vrei și șterge copia.
- Dacă cheia SSH a unui server nu mai este cea pe care o avea înainte, Washi refuză să se conecteze și îți spune, ca să te protejeze de un server fals.

## Fără Git {#without-git}

- **iCloud Drive** (iPhone, iPad și Mac): pe iOS, alege Configurări → Păstrează notițele → **iCloud Drive**. Pe Mac, deschide dosarul iCloud Drive în Washi cu Fișier → Deschide dosarul.
- **Orice dosar sincronizat**: dosarele Dropbox, OneDrive, Google Drive sau Syncthing funcționează ca orice alt dosar de pe computer. Deschide-le cu Fișier → Deschide dosarul.
