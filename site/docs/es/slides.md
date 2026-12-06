---
title: Crea diapositivas a partir de Markdown en Washi
description: Presenta cualquier nota de Washi como diapositivas: saltos, diseños, temas, imágenes, columnas y notas del orador con la sintaxis de Marp, y exportación a PDF.
nav: Diapositivas
h1: Diapositivas
lead: Cualquier nota se puede reproducir como presentación. Escríbela en Markdown, pulsa una tecla y presenta.
---

## Reproducir una nota como diapositivas {#play-a-note-as-slides}

Visualización → Reproducir presentación (<kbd>cmd-alt-p</kbd>). Durante la presentación:

| Teclas | Acción |
|---|---|
| <kbd>right</kbd> o <kbd>space</kbd> | Diapositiva siguiente |
| <kbd>left</kbd> | Diapositiva anterior |
| <kbd>n</kbd> | Mostrar u ocultar las notas del orador |
| <kbd>escape</kbd> | Terminar la presentación |

Archivo → Exportar → Diapositivas (PDF) guarda la presentación como PDF, con una diapositiva por página.

## Dónde empieza cada diapositiva {#where-slides-start}

- `---` en una línea propia empieza una diapositiva nueva.
- Una nota sin ningún `---` tiene una diapositiva por cada título `#` y `##`, así que una nota normal se puede presentar tal cual.
- El texto que no cabe en una diapositiva se reduce.

```markdown
# Revisión del T4

Ventas y planes

---

## Lo que salió bien

- Dos mercados nuevos
- La tasa de bajas, reducida al 2 %
```

## Empezar con una plantilla {#start-from-a-template}

- Archivo → **Nueva presentación** abre una presentación que muestra todos los diseños. Cambia el texto y quédate con lo que necesites.
- Formato → **Diapositiva** inserta un diseño en el cursor: Diapositiva de título, Viñetas, Dos columnas, Imagen a la izquierda, Imagen a la derecha, Sección o Nota del orador.
- La acción **A diapositivas** del [asistente](/docs/assistant/) convierte una nota o una selección en una presentación.

## Directivas {#directives}

Las diapositivas usan la sintaxis de [Marp](https://marp.app). Los ajustes de toda la presentación van en el front matter, al principio de la nota:

```markdown
---
theme: gaia
paginate: true
footer: Revisión del T4
---
```

| Directiva | Valores | Qué hace |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | El aspecto de la presentación |
| `paginate` | `true`, `false` | Números de diapositiva |
| `size` | `16:9`, `4:3` | La forma de las diapositivas |
| `header`, `footer` | cualquier texto | Texto en cada diapositiva |
| `headingDivider` | de `1` a `6` | Empieza una diapositiva en cada título de este nivel o superior |
| `backgroundColor`, `color` | un color CSS | Colores de las diapositivas y del texto |
| `class` | `lead`, `invert`, `columns` | Un diseño para las diapositivas |

## Diseños {#layouts}

Una clase cambia el diseño de una diapositiva. Ponla en un comentario HTML dentro de la diapositiva:

```markdown
<!-- _class: lead -->
# ¡Gracias!
```

- `lead` centra la diapositiva: va bien para títulos y separadores de sección.
- `invert` intercambia claro y oscuro.
- `columns` coloca cada subtítulo o bloque en su propia columna.

`<!-- _class: … -->` con guion bajo se aplica solo a esa diapositiva. `<!-- class: … -->` sin él se aplica a esa diapositiva y a todas las siguientes.

## Imágenes {#pictures}

| Escribes | Obtienes |
|---|---|
| `![bg](photo.jpg)` | La imagen llena la diapositiva, detrás del texto |
| `![bg contain](photo.jpg)` | La imagen entera cabe en la diapositiva |
| `![bg left:40%](photo.jpg)` | La imagen ocupa el 40 % izquierdo y el texto queda a la derecha |
| `![bg right](photo.jpg)` | La imagen en la mitad derecha |
| `![bg vertical](a.jpg)` | Varios fondos apilados de arriba abajo en lugar de uno junto a otro |
| `![w:300](chart.png)` | La imagen con 300 píxeles de ancho |

## Notas del orador {#speaker-notes}

Cualquier otro comentario HTML es una nota del orador. No se muestra en la diapositiva; pulsa <kbd>n</kbd> durante la presentación para leerla.

```markdown
## Precios

- Gratis en todas las plataformas

<!-- Recordarles que es de código abierto. -->
```

## Valores predeterminados para todas las presentaciones {#defaults-for-every-deck}

Ajustes → Diapositivas fija el tema, las diapositivas oscuras, el tamaño, el tipo de letra, los números de diapositiva, el encabezado y el pie de página de las presentaciones que no definen los suyos. `{title}` en el encabezado o el pie de página se sustituye por el nombre de la nota. Consulta [Ajustes](/docs/settings/#slides).
