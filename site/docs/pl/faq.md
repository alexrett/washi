---
title: Washi: pytania i odpowiedzi, szybkie rozwiązania
description: Szybkie odpowiedzi o Washi: wyjście z trybu maszyny do pisania i skupienia, pasek boczny, surowy Markdown, cofanie formatowania, synchronizacja, eksport.
nav: Pytania i odpowiedzi
h1: Pytania i odpowiedzi
lead: Krótkie odpowiedzi na najczęstsze pytania. Skróty są pokazane dla twojego systemu.
faq: true
---

## Coś zniknęło {#something-disappeared}

### Zniknęły karty, pasek boczny i pasek stanu. Jak je przywrócić? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Jesteś w trybie maszyny do pisania. Naciśnij <kbd>escape</kbd> lub <kbd>f9</kbd>, aby z niego wyjść, albo kliknij dyskretny przycisk w prawym górnym rogu okna. Zobacz [Tryb maszyny do pisania](/docs/views/#typewriter-mode).

### Wszystko poza jednym akapitem jest wyblakłe. Jak to cofnąć? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

To tryb skupienia. Naciśnij <kbd>f8</kbd> albo wybierz Widok → Tryb skupienia.

### Zniknął pasek boczny. Jak go znowu pokazać? {#the-sidebar-is-gone-how-do-i-show-it-again}

Naciśnij <kbd>cmd-\</kbd> albo wybierz Widok → Pokaż lub ukryj pasek boczny. Jeśli zniknęły też karty, najpierw naciśnij <kbd>escape</kbd>.

### Zamiast formatowania widzę `#`, `**` i `|`. Jak wrócić? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Notatka jest w trybie źródła. Naciśnij <kbd>cmd-/</kbd>, aby znów zobaczyć ją sformatowaną. Pliki, które nie są w Markdown, na przykład `.txt`, `.json` czy `.html`, zawsze otwierają się jako źródło.

### Tekst nagle zrobił się bardzo duży albo bardzo mały. {#the-text-suddenly-got-very-big-or-very-small}

Naciśnij <kbd>cmd-0</kbd>, aby wrócić do rzeczywistego rozmiaru. Aby zmienić rozmiar na stałe, użyj Ustawienia → Wielkość tekstu.

### Panel asystenta przeszkadza. {#the-assistant-panel-is-in-the-way}

Naciśnij <kbd>cmd-shift-a</kbd>, aby go ukryć.

## Pisanie {#writing}

### Wpisany `**` albo `#` ma zostać tekstem, a nie formatowaniem. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Naciśnij <kbd>cmd-z</kbd> zaraz po tym, jak tekst zamieni się w formatowanie: jedno cofnięcie przywraca dokładnie to, co wpisano.

### Jak wyjść z bloku kodu? {#how-do-i-get-out-of-a-code-block}

Naciśnij <kbd>enter</kbd> w pustym ostatnim wierszu bloku albo strzałkę w dół na końcu notatki.

### Jak wyjść z tabeli? {#how-do-i-get-out-of-a-table}

Naciśnij <kbd>cmd-enter</kbd>. Kursor przejdzie do wiersza pod tabelą.

### Jak zakończyć listę? {#how-do-i-end-a-list}

Naciśnij <kbd>enter</kbd> na pustym elemencie.

### Jak złamać wiersz bez zaczynania nowego akapitu? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Naciśnij <kbd>shift-enter</kbd>.

### Jak zamienić nagłówek z powrotem w zwykły tekst? {#how-do-i-turn-a-heading-back-into-normal-text}

Naciśnij <kbd>cmd-alt-0</kbd> albo wybierz Format → Akapit.

### Myślniki i cudzysłowy zmieniają się podczas pisania. Jak to wyłączyć? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Wyłącz Ustawienia → **Inteligentna interpunkcja**. Aby ją zostawić, ale zmienić cudzysłowy, użyj Ustawienia → **Cudzysłowy**. Zaraz po zamianie <kbd>cmd-z</kbd> cofa ją w tym jednym miejscu.

### Wpisany nawias dodaje drugi. Jak to wyłączyć? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Wyłącz Ustawienia → **Zamykaj nawiasy i cudzysłowy**.

### `H~2~O` wyświetla się jako przekreślenie albo zwykły tekst. Jak uzyskać indeks dolny? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Włącz Ustawienia → **Indeks dolny ~x~**. Domyślnie jest wyłączony, bo GitHub odczytuje pojedynczą `~` jako przekreślenie.

### Jak wkleić bez formatowania? {#how-do-i-paste-without-formatting}

Naciśnij <kbd>cmd-shift-v</kbd>.

### Słowa są podkreślone na czerwono. Jak wyłączyć sprawdzanie pisowni? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Wyłącz Ustawienia → **Sprawdzaj pisownię**. Aby zaakceptować jedno słowo, kliknij je prawym przyciskiem i wybierz **Naucz się pisowni**.

### Sprawdzanie pisowni nie działa na Linuksie. {#spell-checking-doesnt-work-on-linux}

Washi używa systemowych słowników Hunspell. Zainstaluj słowniki dla swoich języków, na przykład `sudo apt install hunspell-en-us hunspell-ru`, i uruchom Washi ponownie.

## Pliki {#files}

### Gdzie są zapisane moje notatki? {#where-are-my-notes-saved}

Tam, gdzie je zapiszesz: Washi pracuje na zwykłych plikach `.md` w twoich własnych folderach. Nowa notatka pyta o miejsce, gdy pierwszy raz naciśniesz <kbd>cmd-s</kbd>. Notatki nigdy nie trafiają do ukrytej bazy danych.

### Aplikacja została zamknięta bez zapisywania. Czy tekst przepadł? {#i-quit-without-saving-is-my-text-lost}

Nie. Niezachowane karty są przechowywane i wracają przy następnym uruchomieniu Washi, nawet po awarii.

### Notatka zmieniła się na dysku, gdy była otwarta. Co teraz? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Jeśli nie masz niezachowanych zmian, Washi sam wczyta nową wersję. Jeśli masz, pasek poprosi o wybór: **Wczytaj z dysku** bierze plik z dysku, **Zachowaj moją wersję** zostawia twoje zmiany.

### Jak sprawić, by Washi otwierał pliki Markdown po dwukrotnym kliknięciu? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Kliknij **Ustaw jako domyślną** na pasku, który to proponuje, albo przejdź do Ustawienia → Pliki → Pliki Markdown.

### Gdzie trafiają obrazy upuszczone na notatkę? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Do folderu `assets` obok notatki, z linkiem w notatce. Notatka i jej obrazy są razem.

### Jak znaleźć notatkę, gdy nie pamiętam, gdzie jest? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Otwórz jej folder na pasku bocznym, a potem naciśnij <kbd>cmd-p</kbd>, aby znaleźć ją po nazwie, albo <kbd>cmd-shift-f</kbd>, aby przeszukać tekst wszystkich notatek.

### Gdzie są przechowywane ustawienia i skróty? {#where-are-the-settings-and-shortcuts-stored}

W folderze danych: `~/Library/Application Support/dev.malikov.washi` na Macu, `%APPDATA%\dev.malikov.washi` na Windowsie i `~/.local/share/dev.malikov.washi` na Linuksie. Zobacz [Folder danych](/docs/settings/#data-folder).

### Jak przywrócić wszystkie ustawienia domyślne? {#how-do-i-reset-all-settings}

Zakończ Washi, usuń `settings.json` z folderu danych i uruchom Washi ponownie. Aby przywrócić tylko skróty, użyj **Przywróć wszystkie** na stronie Skróty w ustawieniach.

## Skróty {#shortcuts}

### Jak zmienić skrót? {#how-do-i-change-a-shortcut}

Ustawienia → Skróty, znajdź polecenie, kliknij **Zmień** i naciśnij nowe klawisze. Zobacz [Zmiana skrótu](/docs/shortcuts/#change-a-shortcut).

### Skrót nie działa. {#a-shortcut-doesnt-work}

Może przechwytuje go inna aplikacja albo te same klawisze ma inne polecenie Washi: Ustawienia → Skróty pokazują przy takich klawiszach „Używany też przez”. Skróty formatowania nie działają w trybie źródła; naciśnij <kbd>cmd-/</kbd>, aby z niego wyjść.

### F8 i F9 nie działają na mojej klawiaturze. {#f8-and-f9-dont-work-on-my-keyboard}

Na wielu laptopach klawisze F sterują jasnością i głośnością. Przytrzymaj Fn, naciskając je, albo przypisz poleceniom inne klawisze w Ustawienia → Skróty: Tryb maszyny do pisania i Tryb skupienia. Z trybu maszyny do pisania wyjdziesz też klawiszem <kbd>escape</kbd>.

## Synchronizacja i Git {#sync-and-git}

### Jak mieć te same notatki na komputerze i telefonie? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Trzymaj je w repozytorium Git i używaj [synchronizacji przez Git](/docs/git/) albo, między urządzeniami Apple, w iCloud Drive.

### „Git nie jest zainstalowany”. Co zrobić? {#git-isnt-installed-what-do-i-do}

Zainstaluj Git: na Macu uruchom `xcode-select --install` w Terminalu, na Windowsie zainstaluj Git for Windows, na Linuksie zainstaluj pakiet `git`.

### „Git nie mógł zalogować się do repozytorium zdalnego”. Co zrobić? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git na tym komputerze nie ma jeszcze dostępu do repozytorium. Zaloguj się raz w terminalu, na przykład przez `gh auth login` i `gh auth setup-git`, albo skonfiguruj klucz SSH. Zobacz [Logowanie](/docs/git/#signing-in).

### Pobieranie zmian zatrzymało się na konfliktach. {#pull-stopped-with-conflicts}

Otwórz notatki oznaczone `!`, zostaw tekst, który chcesz, spomiędzy wierszy `<<<<<<<` i `>>>>>>>`, usuń wiersze znaczników, zachowaj i naciśnij **Kontynuuj**. **Przerwij** anuluje pobieranie zmian.

### Telefon utworzył plik o nazwie „(conflict …)”. {#my-phone-made-a-file-called-conflict}

Notatka zmieniła się na dwóch urządzeniach przed ich synchronizacją. Twoja wersja została na miejscu, a druga została zapisana obok. Porównaj je, zostaw to, co chcesz, i usuń kopię.

## Eksport i slajdy {#export-and-slides}

### Eksport do EPUB chce coś pobrać. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument i RTF wymagają programu Pandoc, darmowego konwertera o rozmiarze około 40 MB. Washi pobiera go raz i zachowuje. PDF, Word i HTML go nie potrzebują.

### Jak drukować? {#how-do-i-print}

Plik → Drukuj… Na Windowsie i Linuksie notatka otwiera się jako PDF w systemowej przeglądarce i stamtąd się ją drukuje.

### Jak zamienić notatkę w slajdy? {#how-do-i-turn-a-note-into-slides}

Widok → Odtwórz pokaz slajdów (<kbd>cmd-alt-p</kbd>). Wiersze z `---` dzielą slajdy; bez nich każdy nagłówek `#` i `##` zaczyna nowy. Zobacz [Slajdy](/docs/slides/).

### Jak zobaczyć notatki prelegenta podczas pokazu? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Naciśnij <kbd>n</kbd>. Notatki prelegenta to komentarze HTML na slajdzie: `<!-- like this -->`.

## Asystent {#assistant}

### Asystent pisze, że nie znaleziono asystenta. {#the-assistant-says-no-assistant-was-found}

Zainstaluj Claude Code, Codex, Gemini CLI lub Ollama i zaloguj się w nim, a potem ponownie otwórz Washi. Zobacz [Asystent](/docs/assistant/).

### Czy Washi gdzieś wysyła moje notatki? {#does-washi-send-my-notes-anywhere}

Tylko jeśli używasz asystenta, i wtedy tylko do wybranego narzędzia AI, na twoim własnym koncie. Z Ollama nic nie opuszcza komputera. Sam Washi nie ma serwerów, kont ani śledzenia.

### Przycisk Zastąp w asystencie nie działa. {#the-assistants-replace-button-doesnt-work}

Tekst zmienił się, gdy asystent pracował, albo notatka jest w trybie źródła. Naciśnij <kbd>cmd-/</kbd>, aby wyjść z trybu źródła, albo skopiuj odpowiedź i wklej ją sam.
