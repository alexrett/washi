---
title: Vistas de Washi: modos de código fuente, concentración y más
description: Cómo funcionan en Washi los modos de código fuente, concentración y máquina de escribir, la barra lateral, el zoom y la barra de estado, y cómo crear un tema.
nav: Vistas y temas
h1: Vistas y temas
lead: Formas de ver una nota: con formato o en bruto, con todo alrededor o sin nada, en claro o en oscuro.
---

## La ventana {#the-window}

- **Las pestañas**, arriba: una por cada nota abierta.
- **La barra lateral**, a la izquierda, con tres pestañas: **Archivos** (<kbd>cmd-shift-1</kbd>), **Esquema** (<kbd>cmd-shift-2</kbd>) y **Buscar** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> la muestra u oculta. Arrastra su borde para cambiar su ancho.
- **La nota**, en el centro, en una columna tan ancha como indique el ajuste [Ancho de columna](/docs/settings/#text).
- **La barra de estado**, abajo: si la nota está guardada, sus palabras, caracteres, oraciones y tiempo de lectura, y botones para el modo de código fuente, el modo máquina de escribir, el tema y el asistente.
- **El asistente**, a la derecha, cuando está abierto (<kbd>cmd-shift-a</kbd>).

## Modo de código fuente {#source-mode}

<kbd>cmd-/</kbd> muestra la nota como Markdown en bruto, con todos los `#`, `*` y `|` a la vista. Vuelve a pulsarlo para regresar a la vista con formato. Mientras está activado, la barra de estado indica **código fuente**.

El modo de código fuente es independiente en cada pestaña: las demás notas siguen con formato. Los atajos de formato y el menú Formato solo funcionan en la vista con formato.

Los archivos que no son Markdown, como HTML, JSON o código fuente, siempre se abren en modo de código fuente. Washi nunca los reescribe como Markdown.

## Modo máquina de escribir {#typewriter-mode}

<kbd>f9</kbd> activa y desactiva el modo máquina de escribir. También está en Visualización → Modo máquina de escribir y en un botón de la barra de estado.

En el modo máquina de escribir:

- la línea en la que escribes se queda en el centro de la ventana, como en una máquina de escribir;
- las pestañas, la barra lateral, la barra de estado y el asistente se ocultan, así que solo queda el texto.

> **Para recuperarlo todo, pulsa Esc** (o vuelve a pulsar F9). También puedes hacer clic en el botón discreto de la esquina superior derecha de la ventana, o hacer clic con el botón derecho en la página y elegir **Salir del modo máquina de escribir**.

## Modo concentración {#focus-mode}

<kbd>f8</kbd> atenúa todos los párrafos menos el que estás escribiendo. Vuelve a pulsarlo para recuperar el resto. También está en Visualización → Modo concentración.

El modo concentración y el modo máquina de escribir se pueden combinar: activa los dos y tendrás una página con un único párrafo iluminado en el centro y nada más.

## Zoom {#zoom}

| Acción | Atajo |
|---|---|
| Ampliar | <kbd>cmd-=</kbd> |
| Reducir | <kbd>cmd--</kbd> |
| Tamaño real | <kbd>cmd-0</kbd> |

El zoom solo cambia la nota: las pestañas y la barra lateral mantienen su tamaño. Para un cambio permanente, ajusta el [Tamaño del texto](/docs/settings/#text).

## Claro y oscuro {#light-and-dark}

<kbd>cmd-shift-l</kbd>, o el botón del sol y la luna de la barra de estado, alterna entre el tema claro y el oscuro. Para seguir al sistema, o para usar siempre uno, elige en Ajustes → Tema.

## Temas personalizados {#custom-themes}

Un tema es un archivo JSON en la carpeta `themes` de la [carpeta de datos](/docs/settings/#data-folder). Washi lee la carpeta mientras está abierto: guarda un archivo allí y sus temas aparecerán en Ajustes → Tema.

Parte del ejemplo del código fuente, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Un archivo contiene un conjunto de temas:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` es `light` o `dark`.
- `colors` admite colores hexadecimales; un color de ocho dígitos como `#C2410C33` es parcialmente transparente.
- Los colores que no indiques toman los predeterminados del modo.
- El archivo de ejemplo enumera todos los nombres de color, de `title_bar.background` a `primary.background`.

## Ortografía {#spelling}

Las palabras mal escritas se marcan con puntos rojos. Haz clic con el botón derecho en una para ver sugerencias, **Aprender ortografía** o **Ignorar ortografía**. Para desactivarlo, usa Ajustes → [Revisar ortografía](/docs/settings/#typing).
