---
title: Widoki Washi: tryb źródła, skupienia i maszyny do pisania
description: Jak działają w Washi tryb źródła, tryb skupienia, tryb maszyny do pisania, pasek boczny, powiększenie i pasek stanu oraz jak zrobić własny motyw kolorów.
nav: Widoki i motywy
h1: Widoki i motywy
lead: Sposoby patrzenia na notatkę: sformatowana lub surowa, z całym otoczeniem albo bez niczego, jasna lub ciemna.
---

## Okno {#the-window}

- **Karty** u góry: po jednej na każdą otwartą notatkę.
- **Pasek boczny** po lewej, z trzema kartami: **Pliki** (<kbd>cmd-shift-1</kbd>), **Konspekt** (<kbd>cmd-shift-2</kbd>) i **Szukaj** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> go pokazuje lub ukrywa. Przeciągnij jego krawędź, aby zmienić szerokość.
- **Notatka** pośrodku, w kolumnie o szerokości z ustawienia [Szerokość kolumny](/docs/settings/#text).
- **Pasek stanu** na dole: czy notatka jest zachowana, liczba słów, znaków i zdań, czas czytania oraz przyciski trybu źródła, trybu maszyny do pisania, motywu i asystenta.
- **Asystent** po prawej, gdy jest otwarty (<kbd>cmd-shift-a</kbd>).

## Tryb źródła {#source-mode}

<kbd>cmd-/</kbd> pokazuje notatkę jako surowy Markdown, z widocznymi wszystkimi `#`, `*` i `|`. Naciśnij ponownie, aby wrócić do widoku sformatowanego. Gdy tryb jest włączony, pasek stanu pokazuje **źródło**.

Tryb źródła działa osobno dla każdej karty: inne notatki pozostają sformatowane. Skróty formatowania i menu Format działają tylko w widoku sformatowanym.

Pliki, które nie są w Markdown, na przykład HTML, JSON czy kod źródłowy, zawsze otwierają się w trybie źródła. Washi nigdy nie przepisuje ich na Markdown.

## Tryb maszyny do pisania {#typewriter-mode}

<kbd>f9</kbd> włącza i wyłącza tryb maszyny do pisania. Znajdziesz go też w Widok → Tryb maszyny do pisania i na przycisku na pasku stanu.

W trybie maszyny do pisania:

- wiersz, w którym piszesz, pozostaje na środku okna, jak w maszynie do pisania;
- karty, pasek boczny, pasek stanu i asystent są ukryte, więc zostaje tylko tekst.

> **Aby wszystko przywrócić, naciśnij Esc** (albo ponownie F9). Możesz też kliknąć dyskretny przycisk w prawym górnym rogu okna albo kliknąć stronę prawym przyciskiem i wybrać **Zakończ tryb maszyny do pisania**.

## Tryb skupienia {#focus-mode}

<kbd>f8</kbd> przyciemnia wszystkie akapity poza tym, który piszesz. Naciśnij ponownie, aby przywrócić resztę. Jest też w Widok → Tryb skupienia.

Tryb skupienia i tryb maszyny do pisania działają razem: włącz oba, a zostanie strona z jednym jasnym akapitem pośrodku i niczym więcej.

## Powiększenie {#zoom}

| Działanie | Skrót |
|---|---|
| Powiększ | <kbd>cmd-=</kbd> |
| Pomniejsz | <kbd>cmd--</kbd> |
| Rzeczywisty rozmiar | <kbd>cmd-0</kbd> |

Powiększenie zmienia tylko notatkę: karty i pasek boczny zachowują swój rozmiar. Aby zmienić rozmiar na stałe, ustaw [Wielkość tekstu](/docs/settings/#text).

## Jasny i ciemny {#light-and-dark}

<kbd>cmd-shift-l</kbd> albo przycisk ze słońcem i księżycem na pasku stanu przełącza między motywem jasnym a ciemnym. Aby motyw podążał za systemem albo był zawsze ten sam, wybierz go w Ustawienia → Motyw.

## Własne motywy {#custom-themes}

Motyw to plik JSON w folderze `themes` w [folderze danych](/docs/settings/#data-folder). Washi czyta ten folder w trakcie działania: zapisz w nim plik, a jego motywy pojawią się w Ustawienia → Motyw.

Zacznij od przykładu z kodu źródłowego, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Plik zawiera zestaw motywów:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` to `light` albo `dark`.
- `colors` przyjmuje kolory szesnastkowe; kolor ośmiocyfrowy, taki jak `#C2410C33`, jest częściowo przezroczysty.
- Kolory, których nie podasz, mają wartości domyślne dla danego trybu.
- Plik przykładowy wymienia wszystkie nazwy kolorów, od `title_bar.background` do `primary.background`.

## Pisownia {#spelling}

Błędne słowa mają czerwone kropki. Kliknij jedno prawym przyciskiem, aby zobaczyć propozycje oraz **Naucz się pisowni** i **Ignoruj pisownię**. Aby to wyłączyć, użyj Ustawienia → [Sprawdzaj pisownię](/docs/settings/#typing).
