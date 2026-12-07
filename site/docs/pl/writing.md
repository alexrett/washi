---
title: Pisanie w Markdown w Washi: składnia z przykładami
description: Co wpisać w Washi, aby uzyskać nagłówki, listy, zadania, tabele, kod, wzory, diagramy, linki, linki wiki, obrazy, przypisy i alerty. Z przykładami.
nav: Pisanie w Markdown
h1: Pisanie w Markdown
lead: Piszesz w Markdown, a Washi od razu go formatuje. Plik zachowuje Markdown, więc odczyta go każda inna aplikacja.
---

## Jak to działa {#how-it-works}

Washi nie ma osobnego podglądu. Gdy wpiszesz `## ` na początku wiersza, wiersz od razu staje się nagłówkiem. Gdy domkniesz `**bold**`, gwiazdki znikają, a słowo jest pogrubione. Jedno <kbd>cmd-z</kbd> przywraca dosłowny tekst, jeśli chodziło ci o gwiazdki.

Możesz też formatować skrótami i z menu Format, bez wpisywania Markdown. Aby zobaczyć i edytować surowy Markdown, naciśnij <kbd>cmd-/</kbd> i przejdź do [trybu źródła](/docs/views/#source-mode).

## Tekst {#text}

| Wpisujesz | Otrzymujesz | Albo naciśnij |
|---|---|---|
| `**bold**` | **pogrubienie** | <kbd>cmd-b</kbd> |
| `*italic*` | *kursywę* | <kbd>cmd-i</kbd> |
| `~~struck~~` | przekreślenie | <kbd>cmd-shift-x</kbd> |
| grawis z każdej strony | `kod` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | wyróżnienie | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (indeks górny) | |
| `H~2~O` | H₂O (indeks dolny, gdy jest włączony w ustawieniach) | |
| `[Washi](https://washi.malikov.tech)` | link | <kbd>cmd-k</kbd> |

Gdy tekst jest zaznaczony, wpisanie `*`, `` ` `` lub `~` otacza zaznaczenie tym znakiem. Nawiasy i cudzysłowy też otaczają zaznaczenie.

<kbd>shift-enter</kbd> zaczyna nowy wiersz w tym samym akapicie.

## Nagłówki {#headings}

Wpisz od jednego do sześciu znaków `#` i spację na początku wiersza:

```markdown
# Nagłówek 1
## Nagłówek 2
### Nagłówek 3
```

Albo naciśnij <kbd>cmd-1</kbd> do <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> zamienia nagłówek z powrotem w zwykły tekst. Nagłówki widać w Konspekcie na pasku bocznym (<kbd>cmd-shift-2</kbd>); kliknij jeden, aby do niego przejść.

## Listy i zadania {#lists-and-tasks}

| Wpisujesz na początku wiersza | Otrzymujesz |
|---|---|
| `- ` albo `* ` albo `+ ` | listę punktowaną |
| `1. ` | listę numerowaną |
| `[ ] ` albo `- [ ] ` | niewykonane zadanie |
| `[x] ` | wykonane zadanie |
| `> ` | cytat |
| `---` i <kbd>enter</kbd> | linię poziomą |

- <kbd>tab</kbd> wcina element listy, <kbd>shift-tab</kbd> cofa wcięcie.
- <kbd>enter</kbd> na pustym elemencie kończy listę.
- Kliknij pole wyboru, aby je zaznaczyć.
- Skróty z menu Format: lista punktowana <kbd>cmd-alt-u</kbd>, lista numerowana <kbd>cmd-alt-o</kbd>, lista zadań <kbd>cmd-alt-x</kbd>, cytat <kbd>cmd-alt-q</kbd>.

## Alerty {#alerts}

Alerty w stylu GitHuba to cytaty z etykietą w pierwszym wierszu:

```markdown
> [!TIP]
> Naciśnij Esc, aby wyjść z trybu maszyny do pisania.
```

Etykiety to `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` i `[!CAUTION]`. Każda ma własny kolor.

## Tabele {#tables}

Wpisz wiersz nagłówka i naciśnij <kbd>enter</kbd>:

```markdown
| Nazwa | Cena |
```

Washi tworzy tabelę z tym nagłówkiem i pustym wierszem. Możesz też wstawić tabelę skrótem <kbd>cmd-alt-t</kbd>. Następnie:

- <kbd>tab</kbd> i <kbd>shift-tab</kbd> przechodzą między komórkami. <kbd>tab</kbd> w ostatniej komórce dodaje wiersz.
- <kbd>cmd-alt-up</kbd> i <kbd>cmd-alt-down</kbd> wstawiają wiersz powyżej lub poniżej.
- <kbd>cmd-alt-left</kbd> i <kbd>cmd-alt-right</kbd> wstawiają kolumnę po lewej lub po prawej.
- <kbd>cmd-alt-backspace</kbd> usuwa wiersz lub kolumnę.
- Uchwyt obok wiersza lub nad kolumną otwiera menu: wstawianie, usuwanie i wyrównanie kolumny.
- <kbd>cmd-enter</kbd> wychodzi z tabeli do wiersza pod nią.

Komórki skopiowane z Excela, Numbers lub Google Sheets wklejają się jako tabela.

## Kod {#code}

Wpisz trzy grawisy i nazwę języka, a potem <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Albo naciśnij <kbd>cmd-alt-c</kbd>. Kod jest kolorowany zgodnie z językiem. Gdy kursor jest w bloku kodu, w jego rogu pojawia się przycisk języka. Numery wierszy można włączyć w [ustawieniach](/docs/settings/#typing).

Aby wyjść z bloku kodu, naciśnij <kbd>enter</kbd> w jego pustym ostatnim wierszu albo strzałkę w dół na końcu notatki.

## Wzory {#math}

Wzory zapisuje się składnią LaTeX, a rysuje je KaTeX:

```markdown
W tekście: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> wstawia blok wzoru. Wzory chemiczne działają z `\ce{…}`, na przykład `$\ce{H2O}$`.

## Diagramy {#diagrams}

Bloki kodu Mermaid są rysowane jako diagramy:

````markdown
```mermaid
graph LR
  Pomysł --> Szkic --> Gotowe
```
````

Działają schematy blokowe, diagramy sekwencji, wykresy Gantta, wykresy kołowe i pozostałe typy Mermaid.

## Linki {#links}

- Zaznacz tekst i naciśnij <kbd>cmd-k</kbd>, aby dodać link. Gdy kursor jest w linku, mały panel pokazuje jego adres; <kbd>cmd-k</kbd> otwiera go do edycji.
- <kbd>cmd|ctrl</kbd>-kliknij link albo umieść w nim kursor i naciśnij <kbd>cmd-enter</kbd>, aby go otworzyć.
- Linki do innych notatek są względne wobec notatki: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` otwiera notatkę przy tym nagłówku. `[Ideas](ideas)` znajduje `ideas.md`.
- `[Up](#top)` przechodzi do nagłówka w tej samej notatce.
- Linki do innych plików otwierają je w ich własnych aplikacjach.

### Linki wiki {#wiki-links}

Wpisz nazwę notatki w podwójnych nawiasach kwadratowych, aby podlinkować ją z dowolnego miejsca w folderze:

```markdown
Zobacz [[Plan]], [[Plan#Step 2]] albo [[Plan|plan]].
```

Wpisanie `[[` pokazuje listę notatek w folderze. Jeśli żadna notatka nie ma takiej nazwy, otwarcie linku ją utworzy. Przy eksporcie linki wiki stają się zwykłymi linkami.

## Obrazy {#pictures}

```markdown
![Kot na klawiaturze](assets/cat.jpg)
```

- Upuść obraz na notatkę: zostanie skopiowany do folderu `assets` obok notatki i podlinkowany.
- Albo wybierz Format → Obraz…, aby go wskazać: trafi w miejsce kursora i tak samo zostanie skopiowany do `assets`.
- Kliknij obraz, aby ustawić jego rozmiar (Oryginalny albo od 25 do 100% szerokości kolumny) i opis.
- Obraz z internetu można zapisać w `assets` przyciskiem **Zachowaj w assets**, aby notatka działała offline.

## Przypisy i spis treści {#footnotes-and-contents}

```markdown
Washi zapisuje zwykłe pliki.[^1]

[^1]: Ściślej mówiąc, pliki Markdown.
```

Wiersz z `[TOC]` pokazuje spis treści zbudowany z nagłówków.

## HTML {#html}

HTML używany w plikach README jest rysowany tak jak na GitHubie: `<p align="center">`, `<img width="200">`, `<details>` i `<summary>`, `<kbd>`, `<b>`, `<br>`, linki i tabele. `<video>`, `<audio>` i `<iframe>` są pokazywane jako karty, które otwierają się po kliknięciu. Kliknij blok HTML, aby edytować jego źródło.

## Pomoc przy pisaniu {#typing-help}

Każdą z tych funkcji można wyłączyć w [ustawieniach](/docs/settings/#typing).

| Funkcja | Przykład |
|---|---|
| Zamykaj nawiasy i cudzysłowy | `(` dodaje `)`; `"` dodaje cudzysłów zamykający |
| Inteligentna interpunkcja | `--` staje się —, `...` staje się …, `"tekst"` staje się „tekst” |
| Kody emoji | `:smile:` staje się 😄; wpisanie `:sm` pokazuje listę |
| Pisownia | błędne słowa mają czerwone kropki; kliknij prawym przyciskiem, aby zobaczyć propozycje |

Inteligentna interpunkcja nigdy nie zmienia tekstu w kodzie.

## Menu prawego przycisku {#right-click-menu}

Kliknij prawym przyciskiem w dowolnym miejscu strony, aby mieć pod ręką polecenia potrzebne przy pisaniu:

- na błędnym słowie najpierw propozycje pisowni, potem **Naucz się pisowni** i **Ignoruj pisownię**;
- Wytnij, Kopiuj, Wklej i Wklej jako zwykły tekst;
- **Format**: pogrubienie, kursywa, przekreślenie, wyróżnienie, kod w tekście i link;
- **Styl akapitu**: zwykły tekst, nagłówki od 1 do 6, cytat i listy;
- **Wstaw**: tabela, obraz, blok kodu, blok wzoru i linia pozioma;
- **Tabela**, wewnątrz tabeli: dodawanie wierszy i kolumn albo usuwanie wiersza lub kolumny pod kursorem.

Kliknięcie prawym przyciskiem nie przesuwa kursora: polecenie działa na zaznaczeniu albo wstawia w miejscu kursora.

## Wklejanie {#pasting}

- Tekst skopiowany z Worda, Google Docs, Pages lub strony internetowej wkleja się jako czysty Markdown.
- <kbd>cmd-shift-v</kbd> wkleja zwykły tekst, bez formatowania.
- Tekst skopiowany z Washi trafia do innych aplikacji sformatowany.
