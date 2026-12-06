---
title: Sincronizzare le note con Git in Washi, su computer e mobile
description: Configura Git in Washi: commit, pull, push e sincronizzazione dalla barra laterale su Mac, Windows e Linux, e via HTTPS o SSH su iPhone, iPad e Android.
nav: Git e sincronizzazione
h1: Git e sincronizzazione
lead: Tieni le note in un repository Git: le stesse note compaiono su ogni computer e telefono, con tutta la cronologia conservata.
---

Washi non ha un cloud proprio. Per avere le stesse note ovunque, tienile in un repository Git, ad esempio uno privato su GitHub, GitLab o sul tuo server. Su iPhone e iPad l'alternativa è iCloud Drive.

## Sul computer {#on-the-computer}

### Cosa serve {#what-you-need}

Washi esegue il comando `git` installato sul computer, quindi valgono le tue impostazioni Git, le chiavi SSH e le password salvate.

| Sistema | Installare Git |
|---|---|
| macOS | Esegui `xcode-select --install` nel Terminale, oppure `brew install git` |
| Windows | Installa [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` o il pacchetto della tua distribuzione |

### Configurare un repository {#set-up-a-repository}

Se le tue note sono già in un repository, passa al punto 3.

1. Crea un repository privato vuoto, ad esempio su GitHub: **New repository**, chiamalo `notes`, scegli **Private**.
2. Clonalo da un terminale:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. In Washi, Archivio → Apri cartella (<kbd>cmd-shift-o</kbd>) e scegli la cartella.

In fondo alla scheda **File** della barra laterale compare ora il pannello Git: il branch, il numero di file modificati, un campo per il messaggio di commit e quattro pulsanti.

Le note che non sono ancora in un repository si possono trasformare in uno con `git init` nella loro cartella, seguito da `git remote add origin <address>`.

### Il pannello Git {#the-git-panel}

| Pulsante | Cosa fa | Equivale a |
|---|---|---|
| Commit | Salva nella cronologia tutte le modifiche della cartella. | `git add -A` e `git commit` |
| Pull | Scarica i commit dal server, mantenendo le modifiche non ancora committate. | `git pull --rebase --autostash` |
| Push | Invia i tuoi commit al server. | `git push` |
| Sincronizza | Commit, poi Pull, poi Push, fermandosi al primo problema. | tutti e tre |

- **Il messaggio di commit** è facoltativo. Se manca, Washi ne scrive uno a partire dai nomi dei file, come “Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> nel campo del messaggio esegue il commit.
- **Senza un remoto**, Sincronizza esegue solo il commit.
- **Un branch mai inviato** va su `origin` (o sull'unico remoto) e viene impostato per seguirlo, come farebbe `git push -u origin <branch>`.

Quasi sempre **Sincronizza** è l'unico pulsante che ti serve: scrivi, premi Sincronizza, e l'altro computer riceve le note alla sua prossima sincronizzazione.

### Lettere dei file nella barra laterale {#file-letters-in-the-sidebar}

| Lettera | Significato |
|---|---|
| M | Modificato dall'ultimo commit |
| A | Aggiunto al prossimo commit |
| U | Nuovo, non ancora in Git |
| R | Rinominato |
| D | Eliminato |
| ! | In conflitto |

Anche una cartella che contiene modifiche viene contrassegnata.

### Conflitti {#conflicts}

Quando le stesse righe sono cambiate su due computer, Pull o Sincronizza si fermano e lo segnalano, ad esempio “Rebase interrotto: conflitti in 1 file. Risolvili, quindi fai clic su Continua.” I file in conflitto sono contrassegnati con `!`.

1. Apri ogni nota contrassegnata. Git vi ha inserito entrambe le versioni, tra righe di marcatura:
  ```text
  <<<<<<< HEAD
  Il testo dal server
  =======
  Il tuo testo
  >>>>>>> Il tuo commit
  ```
2. Modifica la nota per tenere ciò che vuoi, elimina le righe di marcatura e salva.
3. Premi **Continua**.

**Interrompi** invece rinuncia e riporta tutto com'era prima del Pull.

### Accesso {#signing-in}

Se Washi dice “Git non è riuscito ad accedere al remoto”, Git su questo computer non ha ancora accesso al repository. Configuralo una volta da un terminale; da quel momento Washi usa lo stesso accesso. Va bene uno qualsiasi di questi metodi:

- **GitHub CLI:** `gh auth login`, poi `gh auth setup-git`.
- **SSH:** crea una chiave con `ssh-keygen -t ed25519`, aggiungi la chiave pubblica al tuo account (su GitHub: Settings → SSH and GPG keys) e clona con l'indirizzo `git@github.com:you/notes.git`.
- **Un gestore di credenziali:** Git for Windows e il Portachiavi del Mac ricordano la password o il token dopo il primo `git pull` da un terminale.

## Su iPhone, iPad e Android {#on-iphone-ipad-and-android}

Le app mobili non richiedono Git installato: la sincronizzazione è integrata.

### Accedere con GitHub {#sign-in-with-github}

1. Apri Impostazioni → **Dove salvare le note** → **Repository Git**.
2. Tocca **Accedi con GitHub**, poi **Copia il codice e apri GitHub**.
3. Incolla il codice nella pagina di GitHub e consenti l'accesso. Washi aspetta e prosegue da solo.
4. Scegli un repository per le note, oppure tocca **Nuovo repository** per crearne uno; può essere privato.

Washi clona il repository in una cartella del dispositivo e vi conserva le tue note.

### Qualsiasi altro server Git {#any-other-git-server}

Scegli **Altro server** o **Configura manualmente** e compila:

- **Indirizzo**: `https://…/notes.git` o `git@…:you/notes.git`.
- **Branch**: lascialo vuoto per usare quello predefinito del repository.
- Per un indirizzo HTTPS, **Nome utente** e un **Token di accesso**: un token di accesso personale con accesso in lettura e scrittura al repository. Il token è conservato nel Portachiavi su iPhone e iPad, e cifrato su Android.
- Per un indirizzo SSH, una **Chiave SSH**: tocca **Crea chiave**, poi **Copia chiave pubblica**, e aggiungila al server. Su GitHub si fa in Settings → SSH and GPG keys, oppure tra le deploy key del repository con accesso in scrittura. In alternativa tocca **Incolla chiave privata** per usare una chiave che hai già, con la sua passphrase se ne ha una.
- **Nome dell’autore** e **Email dell’autore** per i tuoi commit.

Poi tocca **Clona e usa**.

### Come funziona la sincronizzazione su mobile {#how-mobile-sync-works}

- Con **Sincronizza automaticamente** attivo, Washi sincronizza all'apertura e dopo che esci da una nota.
- Il pulsante **Sincronizza** nelle Impostazioni sincronizza in qualsiasi momento.
- La sincronizzazione esegue il commit delle tue modifiche, scarica quelle del server e invia le tue.
- Non si ferma mai per un conflitto. Quando una nota è cambiata da entrambe le parti, la tua versione resta e quella del server viene salvata accanto come `Plan (conflict 3f2a9c1).md`. Confrontale, tieni ciò che vuoi ed elimina la copia.
- Se la chiave SSH di un server non è quella che aveva prima, Washi rifiuta di connettersi e lo segnala, per proteggerti da un server falso.

## Senza Git {#without-git}

- **iCloud Drive** (iPhone, iPad e Mac): su iOS, scegli Impostazioni → Dove salvare le note → **iCloud Drive**. Su Mac, apri la cartella di iCloud Drive in Washi con Archivio → Apri cartella.
- **Qualsiasi cartella sincronizzata**: le cartelle di Dropbox, OneDrive, Google Drive o Syncthing funzionano come qualsiasi altra cartella del computer. Aprile con Archivio → Apri cartella.
