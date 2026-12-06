---
title: Notizen mit Git synchronisieren: Washi auf Desktop und Handy
description: Git in Washi: Commit, Pull, Push und Sync in der Seitenleiste auf Mac, Windows und Linux, Synchronisierung per HTTPS oder SSH auf iPhone, iPad und Android.
nav: Git und Synchronisierung
h1: Git und Synchronisierung
lead: Leg deine Notizen in einem Git-Repository ab, und dieselben Notizen erscheinen auf jedem Computer und Telefon, mit dem gesamten Verlauf.
---

Washi hat keine eigene Cloud. Damit du überall dieselben Notizen hast, lege sie in einem Git-Repository ab, etwa in einem privaten auf GitHub, GitLab oder deinem eigenen Server. Auf iPhone und iPad ist iCloud Drive die Alternative.

## Auf dem Computer {#on-the-computer}

### Was du brauchst {#what-you-need}

Washi führt den `git`-Befehl aus, der auf dem Computer installiert ist. Deine eigenen Git-Einstellungen, SSH-Schlüssel und gespeicherten Passwörter gelten also.

| System | Git installieren |
|---|---|
| macOS | Führe `xcode-select --install` im Terminal aus, oder `brew install git` |
| Windows | Installiere [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` oder das Paket deiner Distribution |

### Ein Repository einrichten {#set-up-a-repository}

Liegen deine Notizen schon in einem Repository, spring zu Schritt 3.

1. Erstelle ein leeres privates Repository, zum Beispiel auf GitHub: **New repository**, nenne es `notes`, wähle **Private**.
2. Klone es im Terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Wähle in Washi Ablage → Ordner öffnen (<kbd>cmd-shift-o</kbd>) und dann den Ordner.

Unten im Tab **Dateien** der Seitenleiste erscheint jetzt das Git-Feld: der Branch, die Zahl der geänderten Dateien, ein Feld für die Commit-Nachricht und vier Schaltflächen.

Notizen, die noch in keinem Repository liegen, machst du mit `git init` in ihrem Ordner zu einem, danach mit `git remote add origin <address>`.

### Das Git-Feld {#the-git-panel}

| Schaltfläche | Was sie macht | Entspricht |
|---|---|---|
| Commit | Speichert jede Änderung im Ordner im Verlauf. | `git add -A` und `git commit` |
| Pull | Holt Commits vom Server und behält deine nicht committeten Änderungen. | `git pull --rebase --autostash` |
| Push | Sendet deine Commits an den Server. | `git push` |
| Synchronisieren | Commit, dann Pull, dann Push; hält beim ersten Problem an. | allen dreien |

- **Die Commit-Nachricht** ist optional. Ohne sie schreibt Washi eine aus den Dateinamen, etwa „Update notes: Plan.md and Ideas.md“.
- <kbd>enter</kbd> im Nachrichtenfeld committet.
- **Ohne Remote** committet Synchronisieren nur.
- **Ein Branch, der noch nie gepusht wurde,** geht an `origin` (oder das einzige Remote) und wird so eingerichtet, dass er ihm folgt, wie es `git push -u origin <branch>` tun würde.

Meistens brauchst du nur **Synchronisieren**: schreiben, Synchronisieren drücken, und der andere Computer erhält die Notizen bei seiner nächsten Synchronisierung.

### Buchstaben an Dateien in der Seitenleiste {#file-letters-in-the-sidebar}

| Buchstabe | Bedeutung |
|---|---|
| M | Seit dem letzten Commit geändert |
| A | Zum nächsten Commit hinzugefügt |
| U | Neu, noch nicht in Git |
| R | Umbenannt |
| D | Gelöscht |
| ! | Im Konflikt |

Auch ein Ordner mit Änderungen darin wird markiert.

### Konflikte {#conflicts}

Wurden dieselben Zeilen auf zwei Computern geändert, hält Pull oder Synchronisieren an und meldet das, zum Beispiel „Rebase angehalten: Konflikte in 1 Dateien. Behebe sie und klicke dann auf „Fortsetzen“.“ Die Dateien im Konflikt sind mit `!` markiert.

1. Öffne jede markierte Notiz. Git hat beide Versionen hineingeschrieben, zwischen Markierungszeilen:
  ```text
  <<<<<<< HEAD
  Der Text vom Server
  =======
  Dein Text
  >>>>>>> Dein Commit
  ```
2. Bearbeite die Notiz so, dass sie enthält, was du willst, lösche die Markierungszeilen und sichere.
3. Drücke **Fortsetzen**.

**Abbrechen** gibt stattdessen auf und stellt alles so wieder her, wie es vor dem Pull war.

### Anmelden {#signing-in}

Meldet Washi „Git konnte sich nicht beim Remote anmelden.“, hat Git auf diesem Computer noch keinen Zugriff auf das Repository. Richte ihn einmal im Terminal ein; danach nutzt Washi dieselbe Anmeldung. Jeder dieser Wege funktioniert:

- **GitHub CLI:** `gh auth login`, dann `gh auth setup-git`.
- **SSH:** Erzeuge einen Schlüssel mit `ssh-keygen -t ed25519`, füge den öffentlichen Schlüssel deinem Konto hinzu (auf GitHub: Settings → SSH and GPG keys) und klone mit der Adresse `git@github.com:you/notes.git`.
- **Ein Anmeldedaten-Manager:** Git for Windows und der Schlüsselbund des Mac merken sich Passwort oder Token nach dem ersten `git pull` im Terminal.

## Auf iPhone, iPad und Android {#on-iphone-ipad-and-android}

Die Mobil-Apps brauchen kein installiertes Git: Die Synchronisierung ist eingebaut.

### Mit GitHub anmelden {#sign-in-with-github}

1. Öffne Einstellungen → **Notizen speichern** → **Git-Repository**.
2. Tippe auf **Mit GitHub anmelden**, dann auf **Code kopieren und GitHub öffnen**.
3. Füge den Code auf der GitHub-Seite ein und erlaube den Zugriff. Washi wartet und macht von selbst weiter.
4. Wähle ein Repository für Notizen oder tippe auf **Neues Repository**, um eines zu erstellen; es kann privat sein.

Washi klont das Repository in einen Ordner auf dem Gerät und speichert deine Notizen dort.

### Jeder andere Git-Server {#any-other-git-server}

Wähle **Anderer Server** oder **Manuell einrichten** und fülle aus:

- **Adresse**: `https://…/notes.git` oder `git@…:you/notes.git`.
- **Branch**: leer lassen für den Standard des Repositorys.
- Bei einer HTTPS-Adresse **Benutzername** und ein **Zugriffstoken**: ein persönliches Zugriffstoken mit Lese- und Schreibzugriff auf das Repository. Das Token wird auf iPhone und iPad im Schlüsselbund gespeichert, auf Android verschlüsselt.
- Bei einer SSH-Adresse ein **SSH-Schlüssel**: Tippe auf **Schlüssel erstellen**, dann auf **Öffentlichen Schlüssel kopieren**, und füge ihn dem Server hinzu. Auf GitHub ist das Settings → SSH and GPG keys oder die Deploy Keys des Repositorys mit Schreibzugriff. Oder tippe auf **Privaten Schlüssel einfügen**, um einen vorhandenen Schlüssel zu nutzen, samt Passphrase, falls er eine hat.
- **Name des Autors** und **E-Mail des Autors** für deine Commits.

Tippe dann auf **Klonen und verwenden**.

### So funktioniert die Synchronisierung auf dem Handy {#how-mobile-sync-works}

- Ist **Automatisch synchronisieren** an, synchronisiert Washi beim Öffnen und nachdem du eine Notiz verlassen hast.
- Die Schaltfläche **Synchronisieren** in den Einstellungen synchronisiert jederzeit.
- Die Synchronisierung committet deine Änderungen, holt die des Servers und sendet deine.
- Sie hält bei einem Konflikt nie an. Wurde eine Notiz auf beiden Seiten geändert, bleibt deine Version, und die des Servers wird daneben als `Plan (conflict 3f2a9c1).md` gesichert. Vergleiche beide, behalte, was du willst, und lösche die Kopie.
- Ist der SSH-Schlüssel eines Servers nicht mehr derselbe wie zuvor, verweigert Washi die Verbindung und sagt das, um dich vor einem gefälschten Server zu schützen.

## Ohne Git {#without-git}

- **iCloud Drive** (iPhone, iPad und Mac): Wähle unter iOS Einstellungen → Notizen speichern → **iCloud Drive**. Öffne auf dem Mac den iCloud-Drive-Ordner in Washi mit Ablage → Ordner öffnen.
- **Jeder synchronisierte Ordner**: Ordner von Dropbox, OneDrive, Google Drive oder Syncthing funktionieren wie jeder andere Ordner auf dem Computer. Öffne sie mit Ablage → Ordner öffnen.
