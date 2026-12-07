---
title: Pisanje Markdowna u Washiju: sintaksa s primjerima
description: Što upisati u Washiju za naslove, popise, zadatke, tablice, kod, formule, dijagrame, poveznice, wiki poveznice, slike, fusnote i upozorenja, uz primjere.
nav: Pisanje u Markdownu
h1: Pisanje u Markdownu
lead: Upisujte Markdown, a Washi ga oblikuje usput. Datoteka zadržava Markdown, pa je može pročitati svaka druga aplikacija.
---

## Kako radi {#how-it-works}

Washi nema zaseban pregled. Kad na početku retka upišete `## `, redak odmah postaje naslov. Kad zatvorite `**podebljano**`, zvjezdice nestaju i riječ postaje podebljana. Jedan <kbd>cmd-z</kbd> vraća doslovni tekst ako ste ipak htjeli zvjezdice.

Možete oblikovati i prečacima i izbornikom Format, bez upisivanja Markdowna. Da biste vidjeli i uređivali sirovi Markdown, pritisnite <kbd>cmd-/</kbd> za [način izvornog koda](/docs/views/#source-mode).

## Tekst {#text}

| Upišete | Dobijete | Ili pritisnite |
|---|---|---|
| `**bold**` | **podebljano** | <kbd>cmd-b</kbd> |
| `*italic*` | *kurziv* | <kbd>cmd-i</kbd> |
| `~~struck~~` | precrtano | <kbd>cmd-shift-x</kbd> |
| obrnuti apostrof sa svake strane | `kod` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | istaknuto | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (gornji indeks) | |
| `H~2~O` | H₂O (donji indeks, kad je uključen u Postavkama) | |
| `[Washi](https://washi.malikov.tech)` | poveznica | <kbd>cmd-k</kbd> |

Kad je tekst odabran, upisivanje `*`, `` ` `` ili `~` omata odabir tom oznakom. Zagrade i navodnici također omataju odabir.

<kbd>shift-enter</kbd> započinje novi redak unutar istog odlomka.

## Naslovi {#headings}

Na početku retka upišite od jednog do šest znakova `#` i razmak:

```markdown
# Naslov 1
## Naslov 2
### Naslov 3
```

Ili pritisnite <kbd>cmd-1</kbd> do <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> vraća naslov u običan tekst. Naslovi se pojavljuju u Strukturi rubnog stupca (<kbd>cmd-shift-2</kbd>); kliknite naslov da skočite na njega.

## Popisi i zadaci {#lists-and-tasks}

| Upišete na početku retka | Dobijete |
|---|---|
| `- ` ili `* ` ili `+ ` | popis s oznakama |
| `1. ` | numerirani popis |
| `[ ] ` ili `- [ ] ` | neoznačen zadatak |
| `[x] ` | označen zadatak |
| `> ` | citat |
| `---` i <kbd>enter</kbd> | vodoravnu crtu |

- <kbd>tab</kbd> uvlači stavku popisa, <kbd>shift-tab</kbd> je vraća natrag.
- <kbd>enter</kbd> na praznoj stavci završava popis.
- Kliknite potvrdni okvir da ga označite.
- Prečaci izbornika Format: popis s oznakama <kbd>cmd-alt-u</kbd>, numerirani popis <kbd>cmd-alt-o</kbd>, popis zadataka <kbd>cmd-alt-x</kbd>, citat <kbd>cmd-alt-q</kbd>.

## Upozorenja {#alerts}

Upozorenja u stilu GitHuba su citati s oznakom u prvom retku:

```markdown
> [!TIP]
> Pritisnite Esc da izađete iz načina pisaćeg stroja.
```

Oznake su `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` i `[!CAUTION]`. Svaka se prikazuje u svojoj boji.

## Tablice {#tables}

Upišite redak zaglavlja i pritisnite <kbd>enter</kbd>:

```markdown
| Naziv | Cijena |
```

Washi izrađuje tablicu s tim zaglavljem i jednim praznim retkom. Ili je umetnite pomoću <kbd>cmd-alt-t</kbd>. Zatim:

- <kbd>tab</kbd> i <kbd>shift-tab</kbd> prelaze između ćelija. <kbd>tab</kbd> u posljednjoj ćeliji dodaje redak.
- <kbd>cmd-alt-up</kbd> i <kbd>cmd-alt-down</kbd> umeću redak iznad ili ispod.
- <kbd>cmd-alt-left</kbd> i <kbd>cmd-alt-right</kbd> umeću stupac lijevo ili desno.
- <kbd>cmd-alt-backspace</kbd> briše redak ili stupac.
- Ručica pokraj retka ili iznad stupca otvara izbornik: umetanje, brisanje i poravnanje stupca.
- <kbd>cmd-enter</kbd> izlazi iz tablice u redak ispod nje.

Ćelije kopirane iz Excela, Numbersa ili Google Sheetsa lijepe se kao tablica.

## Kod {#code}

Upišite tri obrnuta apostrofa i jezik, zatim <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Ili pritisnite <kbd>cmd-alt-c</kbd>. Kod se boji prema svom jeziku. Kad je kursor u bloku koda, u njegovu kutu pojavljuje se gumb za jezik. Brojevi redaka mogu se uključiti u [Postavkama](/docs/settings/#typing).

Da biste izašli iz bloka koda, pritisnite <kbd>enter</kbd> u njegovu praznom posljednjem retku ili strelicu dolje na kraju bilješke.

## Formule {#math}

Formule koriste sintaksu LaTeX-a, a iscrtava ih KaTeX:

```markdown
U retku: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> umeće blok formule. Kemija radi pomoću `\ce{…}`, na primjer `$\ce{H2O}$`.

## Dijagrami {#diagrams}

Blokovi koda Mermaid iscrtavaju se kao dijagrami:

````markdown
```mermaid
graph LR
  Ideja --> Nacrt --> Gotovo
```
````

Rade dijagrami toka, dijagrami slijeda, Ganttovi grafikoni, kružni grafikoni i ostale vrste Mermaida.

## Poveznice {#links}

- Odaberite tekst i pritisnite <kbd>cmd-k</kbd> da dodate poveznicu. Kad je kursor u poveznici, mala ploča prikazuje njezinu adresu; <kbd>cmd-k</kbd> otvara je za uređivanje.
- <kbd>cmd|ctrl</kbd>-kliknite poveznicu ili postavite kursor u nju i pritisnite <kbd>cmd-enter</kbd> da je slijedite.
- Poveznice na druge bilješke relativne su u odnosu na bilješku: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` otvara bilješku na tom naslovu. `[Ideas](ideas)` pronalazi `ideas.md`.
- `[Up](#top)` skače na naslov u istoj bilješci.
- Poveznice na druge datoteke otvaraju ih u njihovim aplikacijama.

### Wiki poveznice {#wiki-links}

Napišite naziv bilješke u dvostrukim uglatim zagradama da biste je povezali bilo gdje u mapi:

```markdown
Pogledajte [[Plan]], [[Plan#Step 2]] ili [[Plan|plan]].
```

Upisivanje `[[` prikazuje popis bilježaka u mapi. Ako nijedna bilješka nema taj naziv, praćenje poveznice stvara je. Pri izvozu wiki poveznice postaju obične poveznice.

## Slike {#pictures}

```markdown
![Mačka na tipkovnici](assets/cat.jpg)
```

- Ispustite sliku na bilješku: kopira se u mapu `assets` pokraj bilješke i povezuje.
- Ili odaberite Format → Slika… da je izaberete: umeće se na mjestu kursora i na isti se način kopira u `assets`.
- Kliknite sliku da postavite njezinu veličinu (Izvorno ili od 25 do 100 % stupca) i opis.
- Slika s weba može se spremiti u `assets` pomoću **Spremi u assets**, kako bi bilješka radila i izvan mreže.

## Fusnote i sadržaj {#footnotes-and-contents}

```markdown
Washi sprema obične datoteke.[^1]

[^1]: Točnije, Markdown.
```

Redak s `[TOC]` prikazuje sadržaj izrađen od naslova.

## HTML {#html}

HTML kakav koriste README datoteke prikazuje se kao na GitHubu: `<p align="center">`, `<img width="200">`, `<details>` i `<summary>`, `<kbd>`, `<b>`, `<br>`, poveznice i tablice. `<video>`, `<audio>` i `<iframe>` prikazuju se kao kartice koje se otvaraju klikom. Kliknite HTML blok da uredite njegov izvorni kod.

## Pomoć pri tipkanju {#typing-help}

Svaka od ovih značajki može se isključiti u [Postavkama](/docs/settings/#typing).

| Značajka | Primjer |
|---|---|
| Zatvaranje zagrada i navodnika | `(` dodaje `)`; `"` dodaje zatvarajući navodnik |
| Pametna interpunkcija | `--` postaje —, `...` postaje …, `"text"` postaje „text“ |
| Kratki kodovi emojija | `:smile:` postaje 😄; upisivanjem `:sm` prikazuje se popis |
| Pravopis | pogrešno napisane riječi dobivaju crvene točkice; desni klik za prijedloge |

Pametna interpunkcija nikad ne mijenja tekst unutar koda.

## Izbornik desnog klika {#right-click-menu}

Desnim klikom bilo gdje na stranici dobivate naredbe koje trebate dok pišete:

- na pogrešno napisanoj riječi najprije prijedlozi pravopisa, zatim **Nauči pravopis** i **Zanemari pravopis**;
- Izreži, Kopiraj, Zalijepi i Zalijepi kao običan tekst;
- **Format**: podebljano, kurziv, precrtano, isticanje, kod u retku i poveznica;
- **Stil odlomka**: običan tekst, naslovi od 1 do 6, citat i popisi;
- **Umetni**: tablica, slika, blok koda, blok formule i vodoravna crta;
- **Tablica**, unutar tablice: dodavanje redaka i stupaca ili brisanje retka ili stupca u kojem je kursor.

Desni klik ne pomiče kursor: naredba djeluje na odabir ili umeće na mjestu kursora.

## Lijepljenje {#pasting}

- Tekst kopiran iz Worda, Google Docsa, Pagesa ili s web-stranice lijepi se kao čist Markdown.
- <kbd>cmd-shift-v</kbd> lijepi kao običan tekst, bez oblikovanja.
- Kopiranje iz Washija daje drugim aplikacijama oblikovani tekst.
