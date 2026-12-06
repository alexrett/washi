---
title: Synchronizacja notatek przez Git w Washi
description: Git w Washi: commit, pull, push i synchronizacja z paska bocznego na Macu, Windowsie i Linuksie oraz przez HTTPS lub SSH na iPhonie, iPadzie i Androidzie.
nav: Git i synchronizacja
h1: Git i synchronizacja
lead: Trzymaj notatki w repozytorium Git, a te same notatki pojawią się na każdym komputerze i telefonie, z zachowaną całą historią.
---

Washi nie ma własnej chmury. Aby mieć te same notatki wszędzie, trzymaj je w repozytorium Git, na przykład prywatnym na GitHubie, GitLabie lub własnym serwerze. Na iPhonie i iPadzie drugą możliwością jest iCloud Drive.

## Na komputerze {#on-the-computer}

### Czego potrzebujesz {#what-you-need}

Washi uruchamia polecenie `git` zainstalowane na komputerze, więc obowiązują twoje własne ustawienia Git, klucze SSH i zapisane hasła.

| System | Instalacja Git |
|---|---|
| macOS | Uruchom `xcode-select --install` w Terminalu albo `brew install git` |
| Windows | Zainstaluj [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` lub pakiet twojej dystrybucji |

### Konfiguracja repozytorium {#set-up-a-repository}

Jeśli notatki są już w repozytorium, przejdź od razu do kroku 3.

1. Utwórz puste prywatne repozytorium, na przykład na GitHubie: **New repository**, nazwa `notes`, opcja **Private**.
2. Sklonuj je w terminalu:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. W Washi wybierz Plik → Otwórz folder… (<kbd>cmd-shift-o</kbd>) i wskaż ten folder.

Na dole karty **Pliki** na pasku bocznym pojawia się panel Git: gałąź, liczba zmienionych plików, pole na opis commita i cztery przyciski.

Notatki, które nie są jeszcze w repozytorium, można w nie zamienić poleceniem `git init` w ich folderze, a potem `git remote add origin <address>`.

### Panel Git {#the-git-panel}

| Przycisk | Co robi | Odpowiednik |
|---|---|---|
| Commit | Zapisuje w historii wszystkie zmiany w folderze. | `git add -A` i `git commit` |
| Pobierz zmiany (pull) | Pobiera commity z serwera, zachowując twoje niezatwierdzone zmiany. | `git pull --rebase --autostash` |
| Wypchnij zmiany (push) | Wysyła twoje commity na serwer. | `git push` |
| Synchronizuj | Commit, potem pull, potem push, z zatrzymaniem przy pierwszym problemie. | wszystkie trzy |

- **Opis commita** jest opcjonalny. Bez niego Washi tworzy opis z nazw plików, na przykład „Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> w polu opisu tworzy commit.
- **Bez repozytorium zdalnego** Synchronizuj robi tylko commit.
- **Gałąź, która nigdy nie była wypychana**, trafia do `origin` (lub jedynego repozytorium zdalnego) i zostaje ustawiona do śledzenia, tak jak zrobiłoby `git push -u origin <branch>`.

Zwykle wystarczy jeden przycisk, **Synchronizuj**: piszesz, naciskasz Synchronizuj, a drugi komputer dostaje notatki przy swojej następnej synchronizacji.

### Litery przy plikach na pasku bocznym {#file-letters-in-the-sidebar}

| Litera | Znaczenie |
|---|---|
| M | Zmieniony od ostatniego commita |
| A | Dodany do następnego commita |
| U | Nowy, jeszcze nie w Git |
| R | Ze zmienioną nazwą |
| D | Usunięty |
| ! | W konflikcie |

Folder ze zmianami w środku też jest oznaczony.

### Konflikty {#conflicts}

Gdy te same wiersze zmieniono na dwóch komputerach, pull lub synchronizacja zatrzymuje się i to zgłasza, na przykład: „Operacja Rebase została wstrzymana: konflikty w plikach (1). Rozwiąż je i kliknij Kontynuuj.” Pliki w konflikcie są oznaczone `!`.

1. Otwórz każdą oznaczoną notatkę. Git umieścił w niej obie wersje, między wierszami znaczników:
  ```text
  <<<<<<< HEAD
  Tekst z serwera
  =======
  Twój tekst
  >>>>>>> Twój commit
  ```
2. Popraw notatkę, zostawiając to, co chcesz, usuń wiersze znaczników i zachowaj.
3. Naciśnij **Kontynuuj**.

**Przerwij** rezygnuje i przywraca wszystko do stanu sprzed pobrania zmian.

### Logowanie {#signing-in}

Jeśli Washi pokazuje „Git nie mógł zalogować się do repozytorium zdalnego.”, Git na tym komputerze nie ma jeszcze dostępu do repozytorium. Skonfiguruj go raz w terminalu; potem Washi korzysta z tego samego logowania. Działa każdy z tych sposobów:

- **GitHub CLI:** `gh auth login`, potem `gh auth setup-git`.
- **SSH:** utwórz klucz poleceniem `ssh-keygen -t ed25519`, dodaj klucz publiczny do swojego konta (na GitHubie: Settings → SSH and GPG keys) i sklonuj repozytorium z adresu `git@github.com:you/notes.git`.
- **Menedżer poświadczeń:** Git for Windows i pęk kluczy na Macu zapamiętują hasło lub token po pierwszym `git pull` w terminalu.

## Na iPhonie, iPadzie i Androidzie {#on-iphone-ipad-and-android}

Aplikacje mobilne nie wymagają instalowania Git: synchronizacja jest wbudowana.

### Logowanie przez GitHub {#sign-in-with-github}

1. Otwórz Ustawienia → **Przechowuj notatki** → **Repozytorium Git**.
2. Stuknij **Zaloguj się przez GitHub**, a potem **Skopiuj kod i otwórz GitHub**.
3. Wklej kod na stronie GitHuba i zezwól na dostęp. Washi czeka i sam kontynuuje.
4. Wybierz repozytorium na notatki albo stuknij **Nowe repozytorium**, aby je utworzyć; może być prywatne.

Washi klonuje repozytorium do folderu na urządzeniu i tam przechowuje notatki.

### Inny serwer Git {#any-other-git-server}

Wybierz **Inny serwer** lub **Skonfiguruj ręcznie** i wypełnij:

- **Adres**: `https://…/notes.git` albo `git@…:you/notes.git`.
- **Gałąź**: zostaw puste, aby użyć domyślnej gałęzi repozytorium.
- Dla adresu HTTPS: **Nazwa użytkownika** i **Token dostępu**, czyli osobisty token dostępu z prawem odczytu i zapisu w repozytorium. Na iPhonie i iPadzie token jest przechowywany w pęku kluczy, a na Androidzie w postaci zaszyfrowanej.
- Dla adresu SSH: **Klucz SSH**. Stuknij **Utwórz klucz**, potem **Skopiuj klucz publiczny** i dodaj go na serwerze. Na GitHubie to Settings → SSH and GPG keys albo klucze wdrożeniowe (deploy keys) repozytorium z prawem zapisu. Możesz też stuknąć **Wklej klucz prywatny**, aby użyć klucza, który już masz, razem z jego hasłem, jeśli je ma.
- **Imię i nazwisko autora** oraz **E-mail autora** dla twoich commitów.

Następnie stuknij **Sklonuj i używaj**.

### Jak działa synchronizacja mobilna {#how-mobile-sync-works}

- Gdy opcja **Synchronizuj automatycznie** jest włączona, Washi synchronizuje przy otwarciu i po wyjściu z notatki.
- Przycisk **Synchronizuj** w ustawieniach synchronizuje w dowolnej chwili.
- Synchronizacja tworzy commit z twoimi zmianami, pobiera zmiany z serwera i wysyła twoje.
- Nigdy nie zatrzymuje się na konflikcie. Gdy notatka zmieniła się po obu stronach, twoja wersja zostaje, a wersja z serwera zostaje zapisana obok jako `Plan (conflict 3f2a9c1).md`. Porównaj je, zostaw to, co chcesz, i usuń kopię.
- Jeśli klucz SSH serwera nie jest tym, który miał wcześniej, Washi odmawia połączenia i to zgłasza, aby chronić cię przed fałszywym serwerem.

## Bez Git {#without-git}

- **iCloud Drive** (iPhone, iPad i Mac): na iOS wybierz Ustawienia → Przechowuj notatki → **iCloud Drive**. Na Macu otwórz folder iCloud Drive w Washi przez Plik → Otwórz folder….
- **Dowolny synchronizowany folder**: foldery Dropbox, OneDrive, Google Drive czy Syncthing działają jak każdy inny folder na komputerze. Otwórz je przez Plik → Otwórz folder….
