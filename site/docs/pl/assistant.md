---
title: Asystent Washi: edytuj notatki własnym narzędziem AI
description: Użyj Claude Code, Codex, Gemini CLI lub Ollama w Washi, aby ulepszyć, skrócić, przetłumaczyć lub streścić notatkę albo zrobić z niej slajdy. Bez własnego AI.
nav: Asystent
h1: Asystent
lead: Zapytaj o notatkę albo pozwól narzędziu AI ją ulepszyć, skrócić lub przetłumaczyć. Washi korzysta z narzędzia, które już masz; nie ma własnej usługi AI.
---

Asystent jest dostępny w aplikacji na komputery: na Macu, Windowsie i Linuksie.

## Czego potrzebujesz {#what-you-need}

Jednego z tych narzędzi wiersza poleceń, zainstalowanego na komputerze i zalogowanego:

| Narzędzie | Skąd je wziąć |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com); uruchamia modele na twoim komputerze, offline |

Washi sam znajduje narzędzie. Jeśli nie znajdzie żadnego, asystent o tym powie; zainstaluj któreś i ponownie otwórz Washi. Jeśli jest ich więcej, wybierz w Ustawienia → Asystent albo przez **Wybierz asystenta…** w menu asystenta.

Twój tekst trafia tylko do wybranego narzędzia, na twoim własnym koncie. Z Ollama nie opuszcza komputera.

## Otwieranie {#open-it}

<kbd>cmd-shift-a</kbd>, Widok → Asystent albo przycisk z iskierkami na pasku stanu. Asystent otwiera się obok notatki.

## Pytania {#ask}

Wpisz pytanie o notatkę i naciśnij <kbd>enter</kbd>, na przykład:

- „Jakie otwarte kwestie zostały w tym planie?”
- „Zaproponuj trzy tytuły tego wpisu.”
- „Czy ton drugiego akapitu nie jest zbyt ostry?”

**Zatrzymaj** przerywa odpowiedź. **Wyczyść rozmowę** zaczyna od nowa.

## Działania {#actions}

Zaznacz tekst, aby działanie dotyczyło tylko tego fragmentu; bez zaznaczenia działa na całej notatce.

| Działanie | Co robi |
|---|---|
| Ulepsz | Jaśniejsze, płynniejsze sformułowania przy tym samym sensie |
| Popraw gramatykę | Tylko pisownia, gramatyka i interpunkcja |
| Uprość | Krótsze słowa i zdania |
| Krócej | To samo w mniejszej liczbie słów |
| Dłużej | Więcej szczegółów i przykładów |
| Bardziej formalnie | Ton biznesowy |
| Bardziej przyjaźnie | Cieplejszy, swobodniejszy ton |
| Uporządkuj formatowanie | Spójne nagłówki, listy i odstępy w Markdown |
| Podsumuj | Krótkie podsumowanie |
| Pisz dalej | Kontynuuje od miejsca, w którym kończy się tekst |
| Przetłumacz… | Na wybrany język |
| Na slajdy | Zamienia tekst w [prezentację](/docs/slides/) |

## Wykorzystanie odpowiedzi {#use-the-answer}

Pod każdą odpowiedzią są pasujące do niej przyciski:

- **Zastąp** wstawia wynik działania w miejsce zaznaczenia lub notatki.
- **Wstaw za** dodaje go za tekstem, przy **Pisz dalej**.
- **Otwórz w nowej karcie** umieszcza go w nowej notatce, tak jak **Na slajdy** robi z prezentacją.
- **Wstaw** umieszcza odpowiedź na pytanie w miejscu kursora albo w miejsce zaznaczenia.
- **Kopiuj** ją kopiuje.

Jedno <kbd>cmd-z</kbd> cofa zmiany asystenta. Edycja działa w widoku sformatowanym, nie w trybie źródła.

Jeśli zmienisz tekst, gdy asystent pracuje, Washi go nie zastąpi; skopiuj wtedy odpowiedź.

## Wybór modelu {#choose-a-model}

Ustawienia → Asystent → **Model dla …** przyjmuje nazwę modelu dla każdego narzędzia, na przykład `sonnet` dla Claude Code albo `llama3.2` dla Ollama. Zostaw puste, aby użyć domyślnego modelu narzędzia.
