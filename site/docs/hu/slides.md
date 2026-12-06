---
title: Diák készítése Markdownból a Washiban
description: Bármely Washi-jegyzet levetíthető: diatörések, elrendezések, témák, képek, hasábok és előadói jegyzetek Marp-szintaxissal, és a diák exportálása PDF-be.
nav: Diák
h1: Diák
lead: Bármely jegyzet levetíthető diavetítésként. Írja meg Markdownban, nyomjon meg egy billentyűt, és már adhat is elő.
---

## Jegyzet vetítése diákként {#play-a-note-as-slides}

Nézet → Diavetítés indítása (<kbd>cmd-alt-p</kbd>). Vetítés közben:

| Billentyűk | Művelet |
|---|---|
| <kbd>right</kbd> vagy <kbd>space</kbd> | Következő dia |
| <kbd>left</kbd> | Előző dia |
| <kbd>n</kbd> | Előadói jegyzetek megjelenítése vagy elrejtése |
| <kbd>escape</kbd> | A vetítés befejezése |

A Fájl → Exportálás → Diák (PDF) PDF-be menti a bemutatót, oldalanként egy diával.

## Hol kezdődnek a diák {#where-slides-start}

- Egy külön sorban álló `---` új diát kezd.
- Ha egy jegyzetben nincs `---`, minden `#` és `##` címsor külön diát kap, így egy szokásos jegyzet úgy, ahogy van, levetíthető.
- A diára ki nem férő szöveg kicsinyítve jelenik meg.

```markdown
# Negyedéves áttekintés

Értékesítés és tervek

---

## Ami jól ment

- Két új piac
- A lemorzsolódás 2%-ra csökkent
```

## Kezdés sablonból {#start-from-a-template}

- A Fájl → **Új bemutató** egy olyan bemutatót nyit meg, amely minden elrendezést bemutat. Írja át a szöveget, és tartsa meg, amire szüksége van.
- A Formátum → **Dia** egy elrendezést szúr be a kurzorhoz: Címdia, Felsorolás, Két oszlop, Kép balra, Kép jobbra, Szakasz vagy Előadói jegyzet.
- Az [asszisztens](/docs/assistant/) **Diákká** művelete a jegyzetből vagy a kijelölésből bemutatót készít.

## Direktívák {#directives}

A diák a [Marp](https://marp.app) szintaxisát használják. Az egész bemutatóra vonatkozó beállítások a jegyzet tetején lévő front matterbe kerülnek:

```markdown
---
theme: gaia
paginate: true
footer: Negyedéves áttekintés
---
```

| Direktíva | Értékek | Mire szolgál |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | A bemutató megjelenése |
| `paginate` | `true`, `false` | Diaszámok |
| `size` | `16:9`, `4:3` | A diák formája |
| `header`, `footer` | bármilyen szöveg | Szöveg minden dián |
| `headingDivider` | `1`–`6` | Új dia minden ilyen vagy magasabb szintű címsornál |
| `backgroundColor`, `color` | CSS-szín | A diák és a szöveg színe |
| `class` | `lead`, `invert`, `columns` | A diák elrendezése |

## Elrendezések {#layouts}

Egy osztály egyetlen dia elrendezését változtatja meg. Írja egy HTML-megjegyzésbe a dián:

```markdown
<!-- _class: lead -->
# Köszönöm!
```

- A `lead` középre igazítja a diát: címekhez és szakaszhatárokhoz ideális.
- Az `invert` felcseréli a világosat és a sötétet.
- A `columns` minden alcímet vagy blokkot külön hasábba tesz.

Az aláhúzásjeles `<!-- _class: … -->` csak erre a diára vonatkozik. Az aláhúzásjel nélküli `<!-- class: … -->` erre és az összes utána következő diára.

## Képek {#pictures}

| Ezt írja | Ezt kapja |
|---|---|
| `![bg](photo.jpg)` | A kép kitölti a diát a szöveg mögött |
| `![bg contain](photo.jpg)` | A teljes kép elfér a dián |
| `![bg left:40%](photo.jpg)` | A kép kitölti a bal 40%-ot, a szöveg jobbra kerül |
| `![bg right](photo.jpg)` | A kép a jobb felén |
| `![bg vertical](a.jpg)` | Több háttér egymás alatt, nem egymás mellett |
| `![w:300](chart.png)` | A kép 300 képpont széles |

## Előadói jegyzetek {#speaker-notes}

Minden más HTML-megjegyzés előadói jegyzet. Nem jelenik meg a dián; vetítés közben az <kbd>n</kbd> billentyűvel olvashatja el.

```markdown
## Árak

- Minden platformon ingyenes

<!-- Emlékeztesd őket, hogy nyílt forráskódú. -->
```

## Alapértékek minden bemutatóhoz {#defaults-for-every-deck}

A Beállítások → Diák lehetőségnél állítható be a téma, a sötét diák, a méret, a betűtípus, a diaszámok, az élőfej és az élőláb azokhoz a bemutatókhoz, amelyek nem adják meg a sajátjukat. Az élőfejben vagy élőlábban a `{title}` helyére a jegyzet neve kerül. Lásd: [Beállítások](/docs/settings/#slides).
