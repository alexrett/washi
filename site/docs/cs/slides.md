---
title: Prezentace z Markdownu ve Washi
description: Přehrajte libovolnou poznámku Washi jako prezentaci: předěly snímků, rozvržení, motivy, obrázky, sloupce a poznámky řečníka v syntaxi Marp a export do PDF.
nav: Prezentace
h1: Prezentace
lead: Každou poznámku můžete přehrát jako prezentaci. Napište ji v Markdownu, stiskněte klávesu a prezentujte.
---

## Přehrání poznámky jako prezentace {#play-a-note-as-slides}

Zobrazení → Přehrát prezentaci (<kbd>cmd-alt-p</kbd>). Během prezentace:

| Klávesy | Akce |
|---|---|
| <kbd>right</kbd> nebo <kbd>space</kbd> | Další snímek |
| <kbd>left</kbd> | Předchozí snímek |
| <kbd>n</kbd> | Zobrazit nebo skrýt poznámky řečníka |
| <kbd>escape</kbd> | Ukončit prezentaci |

Soubor → Exportovat → Snímky (PDF) uloží prezentaci jako PDF, jeden snímek na stránku.

## Kde začínají snímky {#where-slides-start}

- `---` na samostatném řádku začne nový snímek.
- Poznámka bez jediného `---` dostane jeden snímek na každý nadpis `#` a `##`, takže se běžná poznámka přehraje jako prezentace tak, jak je.
- Text, který se na snímek nevejde, se zmenší.

```markdown
# Shrnutí Q4

Prodeje a plány

---

## Co se povedlo

- Dva nové trhy
- Odliv zákazníků klesl na 2 %
```

## Začněte od šablony {#start-from-a-template}

- Soubor → **Nová prezentace** otevře prezentaci, která ukazuje všechna rozvržení. Změňte text a ponechte, co potřebujete.
- Formát → **Snímek** vloží na místo kurzoru jedno rozvržení: Titulní snímek, Odrážky, Dva sloupce, Obrázek vlevo, Obrázek vpravo, Oddíl nebo Poznámka řečníka.
- Akce **Do snímků** v [asistentovi](/docs/assistant/) udělá z poznámky nebo výběru prezentaci.

## Direktivy {#directives}

Snímky používají syntaxi [Marp](https://marp.app). Nastavení pro celou prezentaci patří do úvodního bloku (front matter) na začátku poznámky:

```markdown
---
theme: gaia
paginate: true
footer: Shrnutí Q4
---
```

| Direktiva | Hodnoty | Co dělá |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Vzhled prezentace |
| `paginate` | `true`, `false` | Čísla snímků |
| `size` | `16:9`, `4:3` | Tvar snímků |
| `header`, `footer` | libovolný text | Text na každém snímku |
| `headingDivider` | `1` až `6` | Začne snímek u každého nadpisu této nebo vyšší úrovně |
| `backgroundColor`, `color` | barva CSS | Barvy snímků a textu |
| `class` | `lead`, `invert`, `columns` | Rozvržení snímků |

## Rozvržení {#layouts}

Třída mění rozvržení jednoho snímku. Zapište ji do komentáře HTML na snímku:

```markdown
<!-- _class: lead -->
# Děkuji!
```

- `lead` snímek vycentruje: hodí se pro titulní snímky a oddíly.
- `invert` prohodí světlou a tmavou.
- `columns` dá každý podnadpis nebo blok do vlastního sloupce.

`<!-- _class: … -->` s podtržítkem platí jen pro tento snímek. `<!-- class: … -->` bez něj platí pro tento snímek a všechny následující.

## Obrázky {#pictures}

| Napíšete | Dostanete |
|---|---|
| `![bg](photo.jpg)` | Obrázek vyplní snímek za textem |
| `![bg contain](photo.jpg)` | Celý obrázek se vejde na snímek |
| `![bg left:40%](photo.jpg)` | Obrázek vyplní levých 40 %, text je vpravo |
| `![bg right](photo.jpg)` | Obrázek na pravé polovině |
| `![bg vertical](a.jpg)` | Více pozadí nad sebou místo vedle sebe |
| `![w:300](chart.png)` | Obrázek široký 300 pixelů |

## Poznámky řečníka {#speaker-notes}

Každý jiný komentář HTML je poznámka řečníka. Na snímku se nezobrazí; během prezentace si ji přečtete po stisknutí <kbd>n</kbd>.

```markdown
## Ceny

- Zdarma na všech platformách

<!-- Připomenout, že je to open source. -->
```

## Výchozí hodnoty pro každou prezentaci {#defaults-for-every-deck}

Nastavení → Snímky určuje motiv, tmavé snímky, velikost, písmo, čísla snímků, záhlaví a zápatí pro prezentace, které si je nenastavují samy. `{title}` v záhlaví nebo zápatí se nahradí názvem poznámky. Viz [Nastavení](/docs/settings/#slides).
