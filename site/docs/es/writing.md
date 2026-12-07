---
title: Escribir en Markdown con Washi: sintaxis con ejemplos
description: Qué escribir en Washi para títulos, listas, tareas, tablas, código, fórmulas, diagramas, enlaces, enlaces wiki, imágenes, notas al pie y avisos, con ejemplos.
nav: Escribir en Markdown
h1: Escribir en Markdown
lead: Escribe en Markdown y Washi le da formato sobre la marcha. El archivo conserva el Markdown, así que cualquier otra app puede leerlo.
---

## Cómo funciona {#how-it-works}

Washi no tiene una vista previa aparte. Cuando escribes `## ` al principio de una línea, la línea se convierte en un título al momento. Cuando cierras `**negrita**`, los asteriscos desaparecen y la palabra pasa a negrita. Un solo <kbd>cmd-z</kbd> recupera el texto literal si querías los asteriscos.

También puedes dar formato con atajos y con el menú Formato, sin escribir nada de Markdown. Para ver y editar el Markdown en bruto, pulsa <kbd>cmd-/</kbd> y pasarás al [modo de código fuente](/docs/views/#source-mode).

## Texto {#text}

| Escribes | Obtienes | O pulsas |
|---|---|---|
| `**negrita**` | **negrita** | <kbd>cmd-b</kbd> |
| `*cursiva*` | *cursiva* | <kbd>cmd-i</kbd> |
| `~~tachado~~` | tachado | <kbd>cmd-shift-x</kbd> |
| un acento grave a cada lado | `código` | <kbd>cmd-e</kbd> |
| `<mark>marcado</mark>` | resaltado | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (superíndice) | |
| `H~2~O` | H₂O (subíndice, si lo activas en Ajustes) | |
| `[Washi](https://washi.malikov.tech)` | un enlace | <kbd>cmd-k</kbd> |

Con texto seleccionado, al escribir `*`, `` ` `` o `~` la selección queda envuelta en esa marca. Los paréntesis y las comillas también envuelven la selección.

<kbd>shift-enter</kbd> empieza una línea nueva dentro del mismo párrafo.

## Títulos {#headings}

Escribe de uno a seis `#` y un espacio al principio de una línea:

```markdown
# Título 1
## Título 2
### Título 3
```

O pulsa de <kbd>cmd-1</kbd> a <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> vuelve a convertir un título en texto normal. Los títulos aparecen en el Esquema de la barra lateral (<kbd>cmd-shift-2</kbd>); haz clic en uno para ir a él.

## Listas y tareas {#lists-and-tasks}

| Escribes al principio de una línea | Obtienes |
|---|---|
| `- ` o `* ` o `+ ` | una lista con viñetas |
| `1. ` | una lista numerada |
| `[ ] ` o `- [ ] ` | una tarea sin marcar |
| `[x] ` | una tarea marcada |
| `> ` | una cita |
| `---` y <kbd>enter</kbd> | una línea horizontal |

- <kbd>tab</kbd> aumenta la sangría de un elemento de la lista y <kbd>shift-tab</kbd> la reduce.
- <kbd>enter</kbd> en un elemento vacío termina la lista.
- Haz clic en una casilla para marcarla.
- Atajos del menú Formato: lista con viñetas <kbd>cmd-alt-u</kbd>, lista numerada <kbd>cmd-alt-o</kbd>, lista de tareas <kbd>cmd-alt-x</kbd>, cita <kbd>cmd-alt-q</kbd>.

## Avisos {#alerts}

Los avisos al estilo de GitHub son citas con una etiqueta en la primera línea:

```markdown
> [!TIP]
> Pulsa Esc para salir del modo máquina de escribir.
```

Las etiquetas son `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` y `[!CAUTION]`. Cada una se muestra con su propio color.

## Tablas {#tables}

Escribe una fila de encabezado y pulsa <kbd>enter</kbd>:

```markdown
| Nombre | Precio |
```

Washi crea una tabla con ese encabezado y una fila vacía. También puedes insertar una con <kbd>cmd-alt-t</kbd>. Después:

- <kbd>tab</kbd> y <kbd>shift-tab</kbd> pasan de una celda a otra. <kbd>tab</kbd> en la última celda añade una fila.
- <kbd>cmd-alt-up</kbd> y <kbd>cmd-alt-down</kbd> insertan una fila encima o debajo.
- <kbd>cmd-alt-left</kbd> y <kbd>cmd-alt-right</kbd> insertan una columna a la izquierda o a la derecha.
- <kbd>cmd-alt-backspace</kbd> elimina la fila o la columna.
- El tirador que hay junto a una fila o encima de una columna abre un menú: insertar, eliminar y alineación de la columna.
- <kbd>cmd-enter</kbd> sale de la tabla a la línea siguiente.

Las celdas copiadas de Excel, Numbers o Google Sheets se pegan como una tabla.

## Código {#code}

Escribe tres acentos graves y el lenguaje, y luego pulsa <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

O pulsa <kbd>cmd-alt-c</kbd>. El código se colorea según su lenguaje. Con el cursor en un bloque de código, aparece un botón de lenguaje en su esquina. Los números de línea se pueden activar en [Ajustes](/docs/settings/#typing).

Para salir de un bloque de código, pulsa <kbd>enter</kbd> en su última línea vacía, o la flecha abajo al final de una nota.

## Fórmulas {#math}

Las fórmulas usan la sintaxis de LaTeX y se dibujan con KaTeX:

```markdown
En línea: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> inserta un bloque matemático. La química funciona con `\ce{…}`, por ejemplo `$\ce{H2O}$`.

## Diagramas {#diagrams}

Los bloques de código Mermaid se dibujan como diagramas:

````markdown
```mermaid
graph LR
  Idea --> Borrador --> Hecho
```
````

Funcionan los diagramas de flujo, de secuencia, de Gantt, de sectores y los demás tipos de Mermaid.

## Enlaces {#links}

- Selecciona texto y pulsa <kbd>cmd-k</kbd> para añadir un enlace. Con el cursor en un enlace, un pequeño panel muestra su dirección; <kbd>cmd-k</kbd> lo abre para editarlo.
- Haz <kbd>cmd|ctrl</kbd>-clic en un enlace, o coloca el cursor en él y pulsa <kbd>cmd-enter</kbd>, para abrirlo.
- Los enlaces a otras notas son relativos a la nota: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` abre la nota en ese título. `[Ideas](ideas)` encuentra `ideas.md`.
- `[Up](#top)` salta a un título de la misma nota.
- Los enlaces a otros archivos los abren en sus propias apps.

### Enlaces wiki {#wiki-links}

Escribe el nombre de una nota entre dobles corchetes para enlazarla desde cualquier parte de la carpeta:

```markdown
Consulta [[Plan]], [[Plan#Paso 2]] o [[Plan|el plan]].
```

Al escribir `[[` aparece la lista de notas de la carpeta. Si ninguna nota tiene ese nombre, al seguir el enlace se crea. Al exportar, los enlaces wiki se convierten en enlaces normales.

## Imágenes {#pictures}

```markdown
![Un gato sobre el teclado](assets/cat.jpg)
```

- Suelta una imagen sobre una nota: se copia en una carpeta `assets` junto a la nota y se enlaza.
- O elige Formato → Imagen… para escoger una: se inserta en la posición del cursor y se copia en `assets` del mismo modo.
- Haz clic en una imagen para elegir su tamaño (Original, o del 25 al 100 % de la columna) y su descripción.
- Una imagen de internet se puede guardar en `assets` con **Guardar en assets**, para que la nota funcione sin conexión.

## Notas al pie e índice {#footnotes-and-contents}

```markdown
Washi guarda archivos normales.[^1]

[^1]: En Markdown, para ser exactos.
```

Una línea con `[TOC]` muestra un índice creado a partir de los títulos.

## HTML {#html}

El HTML que usan los archivos README se muestra como en GitHub: `<p align="center">`, `<img width="200">`, `<details>` y `<summary>`, `<kbd>`, `<b>`, `<br>`, enlaces y tablas. `<video>`, `<audio>` e `<iframe>` aparecen como tarjetas que se abren al hacer clic. Haz clic en un bloque HTML para editar su código.

## Ayuda al escribir {#typing-help}

Cada una de estas funciones se puede desactivar en [Ajustes](/docs/settings/#typing).

| Función | Ejemplo |
|---|---|
| Cerrar paréntesis y comillas | `(` añade `)`; `"` añade la comilla de cierre |
| Puntuación inteligente | `--` se convierte en —, `...` en …, `"text"` en «text» |
| Códigos cortos de emoji | `:smile:` se convierte en 😄; al escribir `:sm` aparece una lista |
| Ortografía | las palabras mal escritas se marcan con puntos rojos; haz clic con el botón derecho para ver sugerencias |

La puntuación inteligente nunca cambia el texto dentro del código.

## Menú contextual {#right-click-menu}

Haz clic con el botón derecho en cualquier parte de la página para tener a mano los comandos que necesitas al escribir:

- en una palabra mal escrita, primero las sugerencias ortográficas y luego **Aprender ortografía** e **Ignorar ortografía**;
- Cortar, Copiar, Pegar y Pegar como texto sin formato;
- **Formato**: negrita, cursiva, tachado, resaltado, código en línea y enlace;
- **Estilo de párrafo**: texto normal, títulos del 1 al 6, cita y listas;
- **Insertar**: tabla, imagen, bloque de código, bloque matemático y línea horizontal;
- **Tabla**, dentro de una tabla: añadir filas y columnas, o eliminar la fila o la columna donde está el cursor.

Un clic con el botón derecho no mueve el cursor: el comando actúa sobre la selección o inserta en la posición del cursor.

## Pegar {#pasting}

- El texto copiado de Word, Google Docs, Pages o una página web se pega como Markdown limpio.
- <kbd>cmd-shift-v</kbd> pega como texto sin formato.
- Al copiar desde Washi, las demás apps reciben texto con formato.
