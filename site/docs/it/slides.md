---
title: Creare diapositive da Markdown con Washi
description: Presenta qualsiasi nota di Washi: interruzioni, layout, temi, immagini, colonne e note del relatore con la sintassi Marp, ed esporta le diapositive in PDF.
nav: Diapositive
h1: Diapositive
lead: Qualsiasi nota si può presentare come diapositive. Scrivila in Markdown, premi un tasto e presenta.
---

## Presentare una nota come diapositive {#play-a-note-as-slides}

Vista → Avvia presentazione (<kbd>cmd-alt-p</kbd>). Durante la presentazione:

| Tasti | Azione |
|---|---|
| <kbd>right</kbd> o <kbd>space</kbd> | Diapositiva successiva |
| <kbd>left</kbd> | Diapositiva precedente |
| <kbd>n</kbd> | Mostrare o nascondere le note del relatore |
| <kbd>escape</kbd> | Terminare la presentazione |

Archivio → Esporta → Diapositive (PDF) salva la presentazione come PDF, una diapositiva per pagina.

## Dove iniziano le diapositive {#where-slides-start}

- `---` su una riga a sé inizia una nuova diapositiva.
- Una nota senza alcun `---` ha una diapositiva per ogni titolo `#` e `##`, quindi una nota qualsiasi si può presentare così com'è.
- Il testo che non entra in una diapositiva viene rimpicciolito.

```markdown
# Bilancio del quarto trimestre

Vendite e piani

---

## Cosa è andato bene

- Due nuovi mercati
- Abbandoni scesi al 2%
```

## Partire da un modello {#start-from-a-template}

- Archivio → **Nuova presentazione** apre una presentazione che mostra tutti i layout. Cambia il testo e tieni ciò che ti serve.
- Formato → **Diapositiva** inserisce un layout nella posizione del cursore: Diapositiva del titolo, Elenco puntato, Due colonne, Immagine a sinistra, Immagine a destra, Sezione o Nota del relatore.
- L'azione **In diapositive** dell'[assistente](/docs/assistant/) trasforma una nota o una selezione in una presentazione.

## Direttive {#directives}

Le diapositive usano la sintassi di [Marp](https://marp.app). Le impostazioni dell'intera presentazione vanno nel front matter in cima alla nota:

```markdown
---
theme: gaia
paginate: true
footer: Bilancio Q4
---
```

| Direttiva | Valori | Cosa fa |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | L'aspetto della presentazione |
| `paginate` | `true`, `false` | Numeri delle diapositive |
| `size` | `16:9`, `4:3` | La forma delle diapositive |
| `header`, `footer` | qualsiasi testo | Testo su ogni diapositiva |
| `headingDivider` | da `1` a `6` | Inizia una diapositiva a ogni titolo di questo livello o superiore |
| `backgroundColor`, `color` | un colore CSS | I colori delle diapositive e del testo |
| `class` | `lead`, `invert`, `columns` | Un layout per le diapositive |

## Layout {#layouts}

Una classe cambia il layout di una diapositiva. Inseriscila in un commento HTML sulla diapositiva:

```markdown
<!-- _class: lead -->
# Grazie!
```

- `lead` centra la diapositiva: adatto a titoli e cambi di sezione.
- `invert` scambia chiaro e scuro.
- `columns` mette ogni sottotitolo o blocco in una colonna propria.

`<!-- _class: … -->` con il trattino basso vale solo per questa diapositiva. `<!-- class: … -->` senza vale per questa diapositiva e per tutte quelle successive.

## Immagini {#pictures}

| Scrivi | Ottieni |
|---|---|
| `![bg](photo.jpg)` | L'immagine riempie la diapositiva dietro il testo |
| `![bg contain](photo.jpg)` | L'intera immagine entra nella diapositiva |
| `![bg left:40%](photo.jpg)` | L'immagine occupa il 40% a sinistra, il testo sta a destra |
| `![bg right](photo.jpg)` | L'immagine nella metà destra |
| `![bg vertical](a.jpg)` | Più sfondi impilati dall'alto in basso invece che affiancati |
| `![w:300](chart.png)` | L'immagine larga 300 pixel |

## Note del relatore {#speaker-notes}

Qualsiasi altro commento HTML è una nota del relatore. Non compare sulla diapositiva; premi <kbd>n</kbd> durante la presentazione per leggerla.

```markdown
## Prezzi

- Gratis su ogni piattaforma

<!-- Ricorda che è open source. -->
```

## Valori predefiniti per ogni presentazione {#defaults-for-every-deck}

Impostazioni → Diapositive definisce il tema, le diapositive scure, il formato, il font, i numeri delle diapositive, l'intestazione e il piè di pagina per le presentazioni che non li impostano da sé. `{title}` nell'intestazione o nel piè di pagina viene sostituito dal nome della nota. Vedi [Impostazioni](/docs/settings/#slides).
