---
title: Izrada slajdova iz Markdowna u Washiju
description: Prikažite bilješku iz Washija kao prezentaciju: prijelomi slajdova, rasporedi, teme, slike, stupci i bilješke govornika u sintaksi Marpa te izvoz u PDF.
nav: Slajdovi
h1: Slajdovi
lead: Svaka se bilješka može prikazati kao prezentacija. Napišite je u Markdownu, pritisnite tipku i predstavljajte.
---

## Prikaz bilješke kao slajdova {#play-a-note-as-slides}

Prikaz → Pokreni prezentaciju (<kbd>cmd-alt-p</kbd>). Tijekom prezentacije:

| Tipke | Radnja |
|---|---|
| <kbd>right</kbd> ili <kbd>space</kbd> | Sljedeći slajd |
| <kbd>left</kbd> | Prethodni slajd |
| <kbd>n</kbd> | Prikaz ili skrivanje bilježaka govornika |
| <kbd>escape</kbd> | Završetak prezentacije |

Datoteka → Eksportiraj → Slajdovi (PDF) sprema prezentaciju kao PDF, jedan slajd po stranici.

## Gdje počinju slajdovi {#where-slides-start}

- `---` u zasebnom retku započinje novi slajd.
- Bilješka bez ijednog `---` dobiva po jedan slajd za svaki naslov `#` i `##`, pa se obična bilješka može prikazati kao slajdovi takva kakva jest.
- Tekst koji ne stane na slajd smanjuje se.

```markdown
# Pregled Q4

Prodaja i planovi

---

## Što je dobro prošlo

- Dva nova tržišta
- Odljev korisnika pao na 2 %
```

## Početak od predloška {#start-from-a-template}

- Datoteka → **Nova prezentacija** otvara prezentaciju koja prikazuje sve rasporede. Promijenite tekst i zadržite ono što vam treba.
- Format → **Slajd** umeće jedan raspored na mjestu kursora: Naslovni slajd, Natuknice, Dva stupca, Slika lijevo, Slika desno, Odjeljak ili Bilješka govornika.
- Radnja **U slajdove** [asistenta](/docs/assistant/) pretvara bilješku ili odabir u prezentaciju.

## Direktive {#directives}

Slajdovi koriste sintaksu [Marpa](https://marp.app). Postavke za cijelu prezentaciju idu u uvodno zaglavlje (front matter) na vrhu bilješke:

```markdown
---
theme: gaia
paginate: true
footer: Pregled Q4
---
```

| Direktiva | Vrijednosti | Što radi |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Izgled prezentacije |
| `paginate` | `true`, `false` | Brojevi slajdova |
| `size` | `16:9`, `4:3` | Oblik slajdova |
| `header`, `footer` | bilo koji tekst | Tekst na svakom slajdu |
| `headingDivider` | `1` do `6` | Novi slajd na svakom naslovu te ili više razine |
| `backgroundColor`, `color` | CSS boja | Boje slajdova i teksta |
| `class` | `lead`, `invert`, `columns` | Raspored slajdova |

## Rasporedi {#layouts}

Klasa mijenja raspored jednog slajda. Stavite je u HTML komentar na slajdu:

```markdown
<!-- _class: lead -->
# Hvala!
```

- `lead` centrira slajd: dobro za naslove i odjeljke.
- `invert` zamjenjuje svijetlo i tamno.
- `columns` stavlja svaki podnaslov ili blok u vlastiti stupac.

`<!-- _class: … -->` s podvlakom vrijedi samo za taj slajd. `<!-- class: … -->` bez nje vrijedi za taj slajd i sve slajdove iza njega.

## Slike {#pictures}

| Napišete | Dobijete |
|---|---|
| `![bg](photo.jpg)` | Slika ispunjava slajd iza teksta |
| `![bg contain](photo.jpg)` | Cijela slika stane na slajd |
| `![bg left:40%](photo.jpg)` | Slika ispunjava lijevih 40 %, a tekst stoji desno |
| `![bg right](photo.jpg)` | Slika na desnoj polovici |
| `![bg vertical](a.jpg)` | Više pozadina složenih odozgo prema dolje umjesto jedne pokraj druge |
| `![w:300](chart.png)` | Slika široka 300 piksela |

## Bilješke govornika {#speaker-notes}

Svaki drugi HTML komentar je bilješka govornika. Ne prikazuje se na slajdu; tijekom prezentacije pritisnite <kbd>n</kbd> da je pročitate.

```markdown
## Cijene

- Besplatno na svim platformama

<!-- Podsjeti ih da je otvorenog koda. -->
```

## Zadane postavke za svaku prezentaciju {#defaults-for-every-deck}

Postavke → Slajdovi određuju temu, tamne slajdove, veličinu, font, brojeve slajdova, zaglavlje i podnožje za prezentacije koje ih ne postavljaju same. `{title}` u zaglavlju ili podnožju zamjenjuje se nazivom bilješke. Pogledajte [Postavke](/docs/settings/#slides).
