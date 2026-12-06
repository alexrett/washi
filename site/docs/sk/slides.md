---
title: Prezentácie z Markdownu vo Washi
description: Prehrajte ktorúkoľvek poznámku vo Washi ako prezentáciu: zlomy snímok, rozloženia, motívy, obrázky, stĺpce a poznámky rečníka v syntaxi Marp a export do PDF.
nav: Prezentácie
h1: Prezentácie
lead: Každú poznámku môžete prehrať ako prezentáciu. Napíšte ju v Markdowne, stlačte kláves a prezentujte.
---

## Prehratie poznámky ako prezentácie {#play-a-note-as-slides}

Zobraziť → Prehrať prezentáciu (<kbd>cmd-alt-p</kbd>). Počas prezentácie:

| Klávesy | Akcia |
|---|---|
| <kbd>right</kbd> alebo <kbd>space</kbd> | Ďalšia snímka |
| <kbd>left</kbd> | Predchádzajúca snímka |
| <kbd>n</kbd> | Zobraziť alebo skryť poznámky rečníka |
| <kbd>escape</kbd> | Ukončiť prezentáciu |

Súbor → Exportovať → Snímky (PDF) uloží prezentáciu ako PDF, jedna snímka na stranu.

## Kde začínajú snímky {#where-slides-start}

- `---` na samostatnom riadku začne novú snímku.
- Poznámka bez jediného `---` dostane jednu snímku na každý nadpis `#` a `##`, takže bežnú poznámku prehráte ako prezentáciu bez úprav.
- Text, ktorý sa na snímku nezmestí, sa zmenší.

```markdown
# Hodnotenie Q4

Predaj a plány

---

## Čo sa podarilo

- Dva nové trhy
- Odchod zákazníkov klesol na 2 %
```

## Začnite zo šablóny {#start-from-a-template}

- Súbor → **Nová prezentácia** otvorí prezentáciu, ktorá ukazuje všetky rozloženia. Zmeňte text a ponechajte, čo potrebujete.
- Formát → **Snímka** vloží na miesto kurzora jedno rozloženie: Titulná snímka, Odrážky, Dva stĺpce, Obrázok vľavo, Obrázok vpravo, Oddiel alebo Poznámka rečníka.
- Akcia **Do snímok** v [asistentovi](/docs/assistant/) urobí z poznámky alebo výberu prezentáciu.

## Direktívy {#directives}

Snímky používajú syntax [Marp](https://marp.app). Nastavenia celej prezentácie patria do úvodnej hlavičky (front matter) na začiatku poznámky:

```markdown
---
theme: gaia
paginate: true
footer: Hodnotenie Q4
---
```

| Direktíva | Hodnoty | Čo robí |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Vzhľad prezentácie |
| `paginate` | `true`, `false` | Čísla snímok |
| `size` | `16:9`, `4:3` | Tvar snímok |
| `header`, `footer` | ľubovoľný text | Text na každej snímke |
| `headingDivider` | `1` až `6` | Nová snímka pri každom nadpise tejto alebo vyššej úrovne |
| `backgroundColor`, `color` | farba CSS | Farby snímok a textu |
| `class` | `lead`, `invert`, `columns` | Rozloženie snímok |

## Rozloženia {#layouts}

Trieda mení rozloženie jednej snímky. Zapíšte ju do komentára HTML na snímke:

```markdown
<!-- _class: lead -->
# Ďakujem!
```

- `lead` vycentruje snímku: hodí sa na titulky a oddiely.
- `invert` vymení svetlú a tmavú.
- `columns` umiestni každý podnadpis alebo blok do vlastného stĺpca.

`<!-- _class: … -->` s podčiarkovníkom platí len pre túto snímku. `<!-- class: … -->` bez neho platí pre túto a všetky nasledujúce snímky.

## Obrázky {#pictures}

| Napíšete | Dostanete |
|---|---|
| `![bg](photo.jpg)` | Obrázok vyplní snímku za textom |
| `![bg contain](photo.jpg)` | Celý obrázok sa zmestí na snímku |
| `![bg left:40%](photo.jpg)` | Obrázok vyplní ľavých 40 %, text je vpravo |
| `![bg right](photo.jpg)` | Obrázok na pravej polovici |
| `![bg vertical](a.jpg)` | Viac pozadí nad sebou zhora nadol namiesto vedľa seba |
| `![w:300](chart.png)` | Obrázok široký 300 pixelov |

## Poznámky rečníka {#speaker-notes}

Každý iný komentár HTML je poznámka rečníka. Na snímke sa nezobrazí; prečítate si ju počas prezentácie po stlačení <kbd>n</kbd>.

```markdown
## Ceny

- Zadarmo na každej platforme

<!-- Pripomenúť, že je to open source. -->
```

## Predvolené hodnoty pre každú prezentáciu {#defaults-for-every-deck}

Nastavenia → Snímky určujú motív, tmavé snímky, veľkosť, písmo, čísla snímok, hlavičku a pätu pre prezentácie, ktoré si ich nenastavujú samy. `{title}` v hlavičke alebo päte sa nahradí názvom poznámky. Pozrite [Nastavenia](/docs/settings/#slides).
