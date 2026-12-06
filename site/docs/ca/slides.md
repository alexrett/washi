---
title: Crea diapositives a partir de Markdown amb el Washi
description: Reprodueix qualsevol nota del Washi com a presentació: salts, dissenys, temes, imatges, columnes i notes de l'orador amb sintaxi Marp, i exporta-la a PDF.
nav: Diapositives
h1: Diapositives
lead: Qualsevol nota es pot reproduir com una presentació. Escriu-la en Markdown, prem una tecla i presenta.
---

## Reprodueix una nota com a diapositives {#play-a-note-as-slides}

Visualització → Reprodueix la presentació (<kbd>cmd-alt-p</kbd>). Durant la presentació:

| Tecles | Acció |
|---|---|
| <kbd>right</kbd> o <kbd>space</kbd> | Diapositiva següent |
| <kbd>left</kbd> | Diapositiva anterior |
| <kbd>n</kbd> | Mostrar o amagar les notes de l'orador |
| <kbd>escape</kbd> | Acabar la presentació |

Arxiu → Exporta → Diapositives (PDF)… desa la presentació com a PDF, una diapositiva per pàgina.

## On comencen les diapositives {#where-slides-start}

- `---` en una línia sola comença una diapositiva nova.
- Una nota sense cap `---` té una diapositiva per cada títol `#` i `##`, de manera que una nota normal es pot reproduir com a diapositives tal com és.
- El text que no cap en una diapositiva es redueix.

```markdown
# Revisió del 4t trimestre

Vendes i plans

---

## Què ha anat bé

- Dos mercats nous
- La taxa de baixes ha baixat al 2%
```

## Comença a partir d'una plantilla {#start-from-a-template}

- Arxiu → **Presentació nova** obre una presentació que mostra tots els dissenys. Canvia el text i queda't amb el que necessitis.
- Format → **Diapositiva** insereix un disseny al cursor: Diapositiva de títol, Llista de punts, Dues columnes, Imatge a l’esquerra, Imatge a la dreta, Secció o Nota de l’orador.
- L'acció **A diapositives** de l'[assistent](/docs/assistant/) converteix una nota o una selecció en una presentació.

## Directives {#directives}

Les diapositives fan servir la sintaxi de [Marp](https://marp.app). La configuració de tota la presentació va a la capçalera de metadades (front matter), a dalt de tot de la nota:

```markdown
---
theme: gaia
paginate: true
footer: Revisió del 4t trimestre
---
```

| Directiva | Valors | Què fa |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | L'aspecte de la presentació |
| `paginate` | `true`, `false` | Números de diapositiva |
| `size` | `16:9`, `4:3` | La forma de les diapositives |
| `header`, `footer` | qualsevol text | Text a cada diapositiva |
| `headingDivider` | de `1` a `6` | Comença una diapositiva a cada títol d'aquest nivell o superior |
| `backgroundColor`, `color` | un color CSS | Els colors de les diapositives i del text |
| `class` | `lead`, `invert`, `columns` | Un disseny per a les diapositives |

## Dissenys {#layouts}

Una classe canvia el disseny d'una diapositiva. Posa-la en un comentari HTML a la diapositiva:

```markdown
<!-- _class: lead -->
# Gràcies!
```

- `lead` centra la diapositiva: va bé per a títols i separadors de secció.
- `invert` intercanvia clar i fosc.
- `columns` posa cada subtítol o bloc en una columna pròpia.

`<!-- _class: … -->` amb guió baix s'aplica només a aquesta diapositiva. `<!-- class: … -->` sense guió baix s'aplica a aquesta diapositiva i a totes les que vénen després.

## Imatges {#pictures}

| Escrius | Obtens |
|---|---|
| `![bg](photo.jpg)` | La imatge omple la diapositiva per darrere del text |
| `![bg contain](photo.jpg)` | La imatge sencera cap a la diapositiva |
| `![bg left:40%](photo.jpg)` | La imatge omple el 40% de l'esquerra i el text queda a la dreta |
| `![bg right](photo.jpg)` | La imatge a la meitat dreta |
| `![bg vertical](a.jpg)` | Diversos fons apilats de dalt a baix en lloc de costat a costat |
| `![w:300](chart.png)` | La imatge amb 300 píxels d'amplada |

## Notes de l'orador {#speaker-notes}

Qualsevol altre comentari HTML és una nota de l'orador. No es mostra a la diapositiva; prem <kbd>n</kbd> durant la presentació per llegir-la.

```markdown
## Preus

- Gratuït a totes les plataformes

<!-- Recorda'ls que és de codi obert. -->
```

## Valors per defecte per a totes les presentacions {#defaults-for-every-deck}

Configuració → Diapositives defineix el tema, les diapositives fosques, la mida, el tipus de lletra, els números de diapositiva, la capçalera i el peu de pàgina per a les presentacions que no defineixen els seus. `{title}` a la capçalera o al peu de pàgina se substitueix pel nom de la nota. Consulta [Configuració](/docs/settings/#slides).
