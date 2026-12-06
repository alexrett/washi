---
title: Ustawienia Washi: wszystkie opcje z przykładami
description: Każde ustawienie Washi, jego wartość domyślna i to, co zmienia: motyw, czcionki, wielkość tekstu, szerokość kolumny, pomoc przy pisaniu, cudzysłowy, slajdy.
nav: Ustawienia
h1: Ustawienia
lead: Każda opcja w ustawieniach Washi, jej początkowa wartość i to, co zmienia.
---

Otwórz ustawienia skrótem <kbd>cmd-,</kbd> albo z menu Washi na Macu i menu ☰ na Windowsie i Linuksie. Zmiany działają od razu; nie ma przycisku zapisu. Ustawienia mają dwie strony: **Ogólne**, opisaną tutaj, i **Skróty**, opisaną w [Skrótach klawiszowych](/docs/shortcuts/#change-a-shortcut).

## Wygląd {#appearance}

| Ustawienie | Domyślnie | Co robi |
|---|---|---|
| Motyw | Systemowy | **Systemowy** podąża za jasnym lub ciemnym trybem komputera. **Jasny** i **Ciemny** ustalają jeden z nich. Pojawiają się tu też własne motywy z folderu motywów. |
| Język | Systemowy | Język menu i komunikatów. Washi mówi w 34 językach. |

<kbd>cmd-shift-l</kbd> w każdej chwili przełącza między jasnym a ciemnym. Jak zrobić własny motyw, opisuje strona [Własne motywy](/docs/views/#custom-themes).

## Tekst {#text}

| Ustawienie | Domyślnie | Co robi |
|---|---|---|
| Czcionka tekstu | Systemowa | Czcionka tekstu notatki. Dowolna czcionka zainstalowana na komputerze. |
| Czcionka kodu | Systemowa o stałej szerokości | Czcionka bloków kodu, kodu w tekście i trybu źródła. |
| Wielkość tekstu | 16 | Wielkość tekstu w punktach przy powiększeniu 100%, od 10 do 32. |
| Szerokość kolumny | 48 | Szerokość kolumny tekstu w em, od 30 do 120. Jeden em to około dwóch znaków, więc 48 mieści w wierszu około 96 znaków. |

Przykład: przy wielkości tekstu 18 i szerokości kolumny 40 tekst jest większy, a wiersze krótsze, co ułatwia czytanie na dużym ekranie. Powiększenie (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) zmienia rozmiar notatki tylko na chwilę, bez zmiany tych ustawień.

## Pisanie {#typing}

| Ustawienie | Domyślnie | Co robi | Przykład |
|---|---|---|---|
| Numery wierszy w blokach kodu | Wył. | Numeruje wiersze każdego bloku kodu. | |
| Indeks górny ^x^ | Wł. | Tekst między daszkami jest podniesiony. Eksport zapisuje go jako `<sup>`. | `x^2^` → x² |
| Indeks dolny ~x~ | Wył. | Tekst między pojedynczymi tyldami jest obniżony. Domyślnie wyłączony, bo GitHub odczytuje pojedynczą `~` jako przekreślenie. | `H~2~O` → H₂O |
| Zamykaj nawiasy i cudzysłowy | Wł. | Wpisanie nawiasu lub cudzysłowu otwierającego dodaje zamykający. Gdy tekst jest zaznaczony, otacza go, a `*`, `` ` `` i `~` go formatują. | `(` → `()` |
| Inteligentna interpunkcja | Wł. | Zamienia znaki maszynowe na typograficzne. Nigdy w kodzie. | `--` → —, `...` → …, `it's` → it’s |
| Cudzysłowy | Według języka | Cudzysłowy wstawiane przez inteligentną interpunkcję. | zobacz niżej |
| Kody emoji | Wł. | Zamienia kod między dwukropkami na emoji i podczas pisania pokazuje listę. | `:tada:` → 🎉 |
| Sprawdzaj pisownię | Wł. | Podkreśla błędne słowa czerwonymi kropkami. Kliknij jedno prawym przyciskiem, aby zobaczyć propozycje oraz **Naucz się pisowni** i **Ignoruj pisownię**. | |

### Cudzysłowy {#quotes}

| Wybór | Wpisanie `"quote"` daje |
|---|---|
| Według języka | cudzysłowy języka Washi, według listy poniżej |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Proste | "quote", bez zmian |

**Według języka** podąża za językiem menu Washi (Ustawienia → Język), a nie językiem notatki. Rosyjski, ukraiński, francuski, hiszpański, włoski, portugalski, kataloński, grecki, norweski, arabski, perski i wietnamski dostają « ». Niemiecki, czeski, słowacki, polski, rumuński, chorwacki, węgierski, duński, bułgarski i litewski dostają „ “. Wszystkie pozostałe języki dostają “ ”.

### Słowniki pisowni {#spelling-dictionaries}

- **macOS** używa własnych słowników Maca. Słowa, których nauczysz, są wspólne z innymi aplikacjami Maca.
- **Windows** używa własnych modułów sprawdzania pisowni Windowsa, dla języków dodanych w Ustawieniach systemu Windows.
- **Linux** używa słowników Hunspell z `/usr/share/hunspell` i podobnych folderów. Zainstaluj słowniki dla swoich języków, na przykład `sudo apt install hunspell-de-de` lub `sudo dnf install hunspell-de`.

Każdy system pisma jest sprawdzany w swoim języku, więc w jednej notatce sprawdzany jest zarówno tekst rosyjski, jak i angielski.

## Slajdy {#slides}

Ustawienia domyślne dla każdego pokazu slajdów. Ustawienia samej prezentacji we front matter mają pierwszeństwo. Zobacz [Slajdy](/docs/slides/).

| Ustawienie | Domyślnie | Co robi |
|---|---|---|
| Motyw | Klasyczny | **Klasyczny**, **Ciepły (Gaia)** lub **Wyśrodkowany (Uncover)**: trzy motywy Marp. |
| Ciemne slajdy | Wył. | Jasny tekst na ciemnych slajdach. Slajd z klasą `invert` jest wtedy jasny. |
| Rozmiar | 16:9 | 16:9 lub 4:3. |
| Czcionka slajdów | Jak w tekście | Czcionka tylko dla slajdów. |
| Numery slajdów | Wł. | Numer w rogu każdego slajdu. |
| Nagłówek | puste | Tekst u góry każdego slajdu. `{title}` zostaje zastąpione nazwą notatki. |
| Stopka | puste | Tekst na dole każdego slajdu, z `{title}` jak w nagłówku. |

Przykład: stopka `{title} · ACME` w notatce `Q4 review.md` pokazuje „Q4 review · ACME” na każdym slajdzie.

## Asystent {#assistant}

| Ustawienie | Domyślnie | Co robi |
|---|---|---|
| Asystent | Automatycznie | Którego narzędzia AI używać: Claude Code, Codex, Gemini CLI lub Ollama. **Automatycznie** bierze pierwsze znalezione na komputerze. |
| Model dla … | puste | Nazwa modelu dla tego narzędzia. Puste oznacza domyślny model narzędzia. |

Twój tekst trafia tylko do wybranego narzędzia. Zobacz [Asystent](/docs/assistant/).

## Pliki {#files}

| Ustawienie | Co robi |
|---|---|
| Pliki Markdown | Pokazuje, czy Washi otwiera pliki `.md` po dwukrotnym kliknięciu, z przyciskiem, który ustawia go jako domyślną aplikację. Widoczne w systemach, w których Washi może to sprawdzić. |
| Pandoc | Pokazuje, czy Pandoc jest zainstalowany, z przyciskiem do jego pobrania. Pandoc jest potrzebny tylko do eksportu EPUB, LaTeX, OpenDocument i RTF. |

## Folder danych {#data-folder}

Ustawienia, skróty, własne motywy i niezachowane karty są przechowywane w jednym folderze:

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

W środku:

- `settings.json`: ustawienia z tej strony.
- `keymap.json`: twoje własne skróty. Zobacz [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: własne motywy.

Aby wrócić do ustawień domyślnych, zakończ Washi i usuń `settings.json`. Jeśli pliku nie da się odczytać, Washi startuje z ustawieniami domyślnymi, a uszkodzony plik zachowuje jako `settings.json.bad`.

### settings.json {#settingsjson}

Plik można edytować ręcznie, gdy Washi jest zamknięty. Każdy klucz jest opcjonalny:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` lub nazwa własnego motywu.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` lub `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` oznacza wybór systemu lub Automatycznie.
- `offer_default_app`: `false` ukrywa pasek z propozycją otwierania plików Markdown w Washi.

### Osobne ustawienia do testów {#separate-settings-for-testing}

Ustaw zmienną środowiskową `WASHI_SESSION_DIR` na inny folder, aby uruchomić Washi z osobnymi ustawieniami i niezachowanymi kartami, na przykład żeby wypróbować nową wersję bez naruszania własnych:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
