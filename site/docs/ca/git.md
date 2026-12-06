---
title: Sincronitza les notes amb Git al Washi: ordinador i mòbil
description: Configura el Git al Washi: commit, pull, push i sincronització des de la barra lateral al Mac, Windows i Linux, i per HTTPS o SSH a l'iPhone, l'iPad i Android.
nav: Git i sincronització
h1: Git i sincronització
lead: Desa les notes en un repositori Git i tindràs les mateixes notes a tots els ordinadors i telèfons, amb tot l'historial.
---

El Washi no té un núvol propi. Per tenir les mateixes notes a tot arreu, desa-les en un repositori Git, per exemple un de privat a GitHub, a GitLab o al teu propi servidor. A l'iPhone i l'iPad, l'altra opció és l'iCloud Drive.

## A l'ordinador {#on-the-computer}

### Què necessites {#what-you-need}

El Washi executa l'ordre `git` instal·lada a l'ordinador, de manera que s'apliquen la teva configuració del Git, les teves claus SSH i les contrasenyes desades.

| Sistema | Instal·la el Git |
|---|---|
| macOS | Executa `xcode-select --install` al Terminal, o `brew install git` |
| Windows | Instal·la [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` o el paquet de la teva distribució |

### Configura un repositori {#set-up-a-repository}

Si les notes ja són en un repositori, salta al pas 3.

1. Crea un repositori privat buit, per exemple a GitHub: **New repository**, posa-li el nom `notes` i tria **Private**.
2. Clona'l en un terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Al Washi, Arxiu → Obre una carpeta… (<kbd>cmd-shift-o</kbd>) i tria la carpeta.

A la part inferior de la pestanya **Arxius** de la barra lateral apareix ara el tauler del Git: la branca, el nombre de fitxers canviats, un quadre per al missatge del commit i quatre botons.

Les notes que encara no són en un repositori es poden convertir en un amb `git init` a la seva carpeta i, després, `git remote add origin <address>`.

### El tauler del Git {#the-git-panel}

| Botó | Què fa | Equival a |
|---|---|---|
| Commit | Desa a l'historial tots els canvis de la carpeta. | `git add -A` i `git commit` |
| Pull | Porta els commits del servidor i conserva els teus canvis sense commit. | `git pull --rebase --autostash` |
| Push | Envia els teus commits al servidor. | `git push` |
| Sincronitza | Commit, després Pull i després Push, i s'atura al primer problema. | les tres coses |

- **El missatge del commit** és opcional. Si no n'hi ha cap, el Washi n'escriu un a partir dels noms dels fitxers, com ara «Update notes: Plan.md and Ideas.md».
- <kbd>enter</kbd> al quadre del missatge fa el commit.
- **Sense remot**, Sincronitza només fa el commit.
- **Una branca que no s'ha enviat mai** va a `origin` (o a l'únic remot) i queda configurada per seguir-lo, com faria `git push -u origin <branch>`.

La major part del temps, **Sincronitza** és l'únic botó que necessites: escriu, prem Sincronitza i l'altre ordinador rebrà les notes en la seva propera sincronització.

### Lletres dels fitxers a la barra lateral {#file-letters-in-the-sidebar}

| Lletra | Significat |
|---|---|
| M | Modificat des de l'últim commit |
| A | Afegit al proper commit |
| U | Nou, encara no és al Git |
| R | Canviat de nom |
| D | Eliminat |
| ! | En conflicte |

Una carpeta que conté canvis també queda marcada.

### Conflictes {#conflicts}

Quan les mateixes línies han canviat en dos ordinadors, Pull o Sincronitza s'aturen i ho diuen, per exemple «Rebase aturat: conflictes en 1 fitxers. Resol-los i fes clic a Continua.». Els fitxers en conflicte es marquen amb `!`.

1. Obre cada nota marcada. El Git hi ha posat les dues versions, entre línies de marca:
  ```text
  <<<<<<< HEAD
  El text del servidor
  =======
  El teu text
  >>>>>>> El teu commit
  ```
2. Edita la nota per quedar-te amb el que vulguis, elimina les línies de marca i desa.
3. Prem **Continua**.

**Avorta**, en canvi, ho abandona i ho deixa tot com estava abans del pull.

### Inici de sessió {#signing-in}

Si el Washi diu «El Git no ha pogut iniciar la sessió al remot.», el Git d'aquest ordinador encara no té accés al repositori. Configura-ho una vegada en un terminal; després el Washi fa servir el mateix inici de sessió. Qualsevol d'aquestes opcions funciona:

- **GitHub CLI:** `gh auth login` i després `gh auth setup-git`.
- **SSH:** crea una clau amb `ssh-keygen -t ed25519`, afegeix la clau pública al teu compte (a GitHub: Settings → SSH and GPG keys) i clona amb l'adreça `git@github.com:you/notes.git`.
- **Un gestor de credencials:** Git for Windows i el Clauer del Mac recorden la contrasenya o el token després del primer `git pull` en un terminal.

## A l'iPhone, l'iPad i Android {#on-iphone-ipad-and-android}

Les apps mòbils no necessiten tenir el Git instal·lat: la sincronització ja hi és integrada.

### Inicia la sessió amb GitHub {#sign-in-with-github}

1. Obre Configuració → **On desar les notes** → **Repositori Git**.
2. Toca **Inicia la sessió amb GitHub** i després **Copia el codi i obre GitHub**.
3. Enganxa el codi a la pàgina de GitHub i permet l'accés. El Washi espera i continua per si sol.
4. Tria un repositori per a les notes, o toca **Repositori nou** per crear-ne un; pot ser privat.

El Washi clona el repositori en una carpeta del dispositiu i hi desa les notes.

### Qualsevol altre servidor Git {#any-other-git-server}

Tria **Un altre servidor** o **Configura manualment** i omple:

- **Adreça**: `https://…/notes.git` o `git@…:you/notes.git`.
- **Branca**: deixa-ho buit per fer servir la branca per defecte del repositori.
- Per a una adreça HTTPS, el **Nom d’usuari** i un **Testimoni d’accés**: un token d'accés personal amb permisos de lectura i escriptura al repositori. El token es desa al Clauer a l'iPhone i l'iPad, i xifrat a Android.
- Per a una adreça SSH, una **Clau SSH**: toca **Crea una clau**, després **Copia la clau pública** i afegeix-la al servidor. A GitHub és a Settings → SSH and GPG keys, o a les deploy keys del repositori amb accés d'escriptura. O toca **Enganxa la clau privada** per fer servir una clau que ja tinguis, amb la seva contrasenya si en té.
- El **Nom de l’autor** i el **Correu de l’autor** per als teus commits.

Després toca **Clona i utilitza**.

### Com funciona la sincronització al mòbil {#how-mobile-sync-works}

- Amb **Sincronitza automàticament** activat, el Washi se sincronitza en obrir-se i quan surts d'una nota.
- El botó **Sincronitza** de la configuració sincronitza en qualsevol moment.
- La sincronització fa commit dels teus canvis, porta els del servidor i envia els teus.
- No s'atura mai per un conflicte. Quan una nota ha canviat a les dues bandes, la teva versió es queda i la del servidor es desa al costat com a `Plan (conflict 3f2a9c1).md`. Compara-les, queda't amb el que vulguis i elimina la còpia.
- Si la clau SSH d'un servidor no és la que tenia abans, el Washi es nega a connectar-s'hi i t'ho diu, per protegir-te d'un servidor fals.

## Sense Git {#without-git}

- **iCloud Drive** (iPhone, iPad i Mac): a iOS, tria Configuració → On desar les notes → **iCloud Drive**. Al Mac, obre la carpeta de l'iCloud Drive al Washi amb Arxiu → Obre una carpeta….
- **Qualsevol carpeta sincronitzada**: les carpetes de Dropbox, OneDrive, Google Drive o Syncthing funcionen com qualsevol altra carpeta de l'ordinador. Obre-les amb Arxiu → Obre una carpeta….
