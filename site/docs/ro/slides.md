---
title: Diapozitive din Markdown în Washi
description: Rulează orice notiță Washi ca prezentare: separatoare, aspecte, teme, imagini, coloane și note pentru prezentator în sintaxa Marp, plus export în PDF.
nav: Diapozitive
h1: Diapozitive
lead: Orice notiță poate fi rulată ca prezentare. Scrie-o în Markdown, apasă o tastă și prezintă.
---

## Rulează o notiță ca prezentare {#play-a-note-as-slides}

Vizualizare → Pornește prezentarea (<kbd>cmd-alt-p</kbd>). În timpul prezentării:

| Taste | Acțiune |
|---|---|
| <kbd>right</kbd> sau <kbd>space</kbd> | Diapozitivul următor |
| <kbd>left</kbd> | Diapozitivul anterior |
| <kbd>n</kbd> | Afișează sau ascunde notele pentru prezentator |
| <kbd>escape</kbd> | Încheie prezentarea |

Fișier → Exportă → Diapozitive (PDF) salvează prezentarea ca PDF, câte un diapozitiv pe pagină.

## Unde începe un diapozitiv {#where-slides-start}

- `---` singur pe un rând începe un diapozitiv nou.
- O notiță fără niciun `---` primește câte un diapozitiv pentru fiecare titlu `#` și `##`, așa că o notiță obișnuită rulează ca prezentare așa cum este.
- Textul care nu încape pe un diapozitiv este micșorat.

```markdown
# Bilanțul trimestrului IV

Vânzări și planuri

---

## Ce a mers bine

- Două piețe noi
- Rata de renunțare a scăzut la 2%
```

## Pornește de la un șablon {#start-from-a-template}

- Fișier → **Prezentare nouă** deschide o prezentare care arată fiecare aspect. Schimbă textul și păstrează ce-ți trebuie.
- Format → **Diapozitiv** inserează un aspect la cursor: Diapozitiv de titlu, Listă cu puncte, Două coloane, Imagine în stânga, Imagine în dreapta, Secțiune sau Notă pentru prezentator.
- Acțiunea **În diapozitive** a [asistentului](/docs/assistant/) transformă o notiță sau o selecție într-o prezentare.

## Directive {#directives}

Diapozitivele folosesc sintaxa [Marp](https://marp.app). Configurările pentru toată prezentarea se pun în front matter, în partea de sus a notiței:

```markdown
---
theme: gaia
paginate: true
footer: Bilanțul trimestrului IV
---
```

| Directivă | Valori | Ce face |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Aspectul prezentării |
| `paginate` | `true`, `false` | Numerele diapozitivelor |
| `size` | `16:9`, `4:3` | Forma diapozitivelor |
| `header`, `footer` | orice text | Text pe fiecare diapozitiv |
| `headingDivider` | `1` până la `6` | Începe un diapozitiv la fiecare titlu de acest nivel sau mai mare |
| `backgroundColor`, `color` | o culoare CSS | Culorile diapozitivelor și ale textului |
| `class` | `lead`, `invert`, `columns` | Un aspect pentru diapozitive |

## Aspecte {#layouts}

O clasă schimbă aspectul unui diapozitiv. Pune-o într-un comentariu HTML pe diapozitiv:

```markdown
<!-- _class: lead -->
# Mulțumesc!
```

- `lead` centrează diapozitivul: bun pentru titluri și separatoare de secțiune.
- `invert` inversează luminosul cu întunecatul.
- `columns` pune fiecare subtitlu sau bloc în propria coloană.

`<!-- _class: … -->` cu linie de subliniere se aplică doar acestui diapozitiv. `<!-- class: … -->` fără ea se aplică acestui diapozitiv și tuturor celor de după el.

## Imagini {#pictures}

| Scrii | Obții |
|---|---|
| `![bg](photo.jpg)` | Imaginea umple diapozitivul, în spatele textului |
| `![bg contain](photo.jpg)` | Imaginea întreagă încape pe diapozitiv |
| `![bg left:40%](photo.jpg)` | Imaginea umple 40% din stânga, textul stă în dreapta |
| `![bg right](photo.jpg)` | Imaginea în jumătatea din dreapta |
| `![bg vertical](a.jpg)` | Mai multe fundaluri așezate de sus în jos în loc de unul lângă altul |
| `![w:300](chart.png)` | Imaginea cu lățimea de 300 de pixeli |

## Note pentru prezentator {#speaker-notes}

Orice alt comentariu HTML este o notă pentru prezentator. Nu apare pe diapozitiv; apasă <kbd>n</kbd> în timpul prezentării ca s-o citești.

```markdown
## Prețuri

- Gratuit pe toate platformele

<!-- Amintește-le că e open source. -->
```

## Valori implicite pentru toate prezentările {#defaults-for-every-deck}

Configurări → Diapozitive stabilește tema, diapozitivele întunecate, dimensiunea, fontul, numerele diapozitivelor, antetul și subsolul pentru prezentările care nu le setează singure. `{title}` din antet sau subsol este înlocuit cu numele notiței. Vezi [Configurări](/docs/settings/#slides).
