---
title: Slajdy z Markdown w Washi
description: Odtwórz dowolną notatkę Washi jako pokaz slajdów: podziały, układy, motywy, obrazy, kolumny i notatki prelegenta w składni Marp oraz eksport slajdów do PDF.
nav: Slajdy
h1: Slajdy
lead: Każdą notatkę można odtworzyć jako pokaz slajdów. Napisz ją w Markdown, naciśnij klawisz i prezentuj.
---

## Odtwarzanie notatki jako slajdów {#play-a-note-as-slides}

Widok → Odtwórz pokaz slajdów (<kbd>cmd-alt-p</kbd>). Podczas pokazu:

| Klawisze | Działanie |
|---|---|
| <kbd>right</kbd> lub <kbd>space</kbd> | Następny slajd |
| <kbd>left</kbd> | Poprzedni slajd |
| <kbd>n</kbd> | Pokaż lub ukryj notatki prelegenta |
| <kbd>escape</kbd> | Zakończ pokaz |

Plik → Eksportuj → Slajdy (PDF)… zapisuje prezentację jako PDF, po jednym slajdzie na stronę.

## Gdzie zaczynają się slajdy {#where-slides-start}

- `---` w osobnym wierszu zaczyna nowy slajd.
- Notatka bez żadnego `---` dostaje osobny slajd dla każdego nagłówka `#` i `##`, więc zwykłą notatkę można pokazać jako slajdy bez zmian.
- Tekst, który nie mieści się na slajdzie, jest pomniejszany.

```markdown
# Podsumowanie IV kwartału

Sprzedaż i plany

---

## Co się udało

- Dwa nowe rynki
- Odpływ klientów spadł do 2%
```

## Start od szablonu {#start-from-a-template}

- Plik → **Nowa prezentacja** otwiera prezentację pokazującą wszystkie układy. Zmień tekst i zostaw to, czego potrzebujesz.
- Format → **Slajd** wstawia jeden układ w miejscu kursora: Slajd tytułowy, Punkty, Dwie kolumny, Obraz po lewej, Obraz po prawej, Sekcja lub Notatka prelegenta.
- Działanie **Na slajdy** [asystenta](/docs/assistant/) zamienia notatkę lub zaznaczenie w prezentację.

## Dyrektywy {#directives}

Slajdy używają składni [Marp](https://marp.app). Ustawienia całej prezentacji umieszcza się we front matter na początku notatki:

```markdown
---
theme: gaia
paginate: true
footer: Podsumowanie IV kwartału
---
```

| Dyrektywa | Wartości | Co robi |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Wygląd prezentacji |
| `paginate` | `true`, `false` | Numery slajdów |
| `size` | `16:9`, `4:3` | Proporcje slajdów |
| `header`, `footer` | dowolny tekst | Tekst na każdym slajdzie |
| `headingDivider` | od `1` do `6` | Nowy slajd przy każdym nagłówku tego lub wyższego poziomu |
| `backgroundColor`, `color` | kolor CSS | Kolory slajdów i tekstu |
| `class` | `lead`, `invert`, `columns` | Układ slajdów |

## Układy {#layouts}

Klasa zmienia układ jednego slajdu. Wpisz ją w komentarzu HTML na slajdzie:

```markdown
<!-- _class: lead -->
# Dziękuję!
```

- `lead` wyśrodkowuje slajd: dobre dla tytułów i podziałów na sekcje.
- `invert` zamienia jasne z ciemnym.
- `columns` umieszcza każdy podtytuł lub blok w osobnej kolumnie.

`<!-- _class: … -->` z podkreśleniem dotyczy tylko tego slajdu. `<!-- class: … -->` bez niego dotyczy tego slajdu i wszystkich następnych.

## Obrazy {#pictures}

| Piszesz | Otrzymujesz |
|---|---|
| `![bg](photo.jpg)` | Obraz wypełnia slajd za tekstem |
| `![bg contain](photo.jpg)` | Cały obraz mieści się na slajdzie |
| `![bg left:40%](photo.jpg)` | Obraz wypełnia lewe 40%, tekst jest po prawej |
| `![bg right](photo.jpg)` | Obraz na prawej połowie |
| `![bg vertical](a.jpg)` | Kilka teł ułożonych od góry do dołu zamiast obok siebie |
| `![w:300](chart.png)` | Obraz o szerokości 300 pikseli |

## Notatki prelegenta {#speaker-notes}

Każdy inny komentarz HTML jest notatką prelegenta. Nie widać jej na slajdzie; naciśnij <kbd>n</kbd> podczas pokazu, aby ją przeczytać.

```markdown
## Cennik

- Darmowy na każdej platformie

<!-- Przypomnij, że to otwarty kod. -->
```

## Ustawienia domyślne prezentacji {#defaults-for-every-deck}

Ustawienia → Slajdy określają motyw, ciemne slajdy, rozmiar, czcionkę, numery slajdów, nagłówek i stopkę dla prezentacji, które nie ustawiają ich same. `{title}` w nagłówku lub stopce zostaje zastąpione nazwą notatki. Zobacz [Ustawienia](/docs/settings/#slides).
