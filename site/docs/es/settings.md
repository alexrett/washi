---
title: Ajustes de Washi: cada opción explicada con ejemplos
description: Cada ajuste de Washi, su valor inicial y lo que cambia: tema, letra, tamaño, ancho de columna, escritura, comillas, diapositivas, asistente y archivos.
nav: Ajustes
h1: Ajustes
lead: Todas las opciones de los Ajustes de Washi, su valor inicial y lo que cambian.
---

Abre los Ajustes con <kbd>cmd-,</kbd>, o desde el menú Washi en el Mac y el menú ☰ en Windows y Linux. Los cambios se aplican al instante; no hay botón Guardar. Los Ajustes tienen dos páginas: **General**, que se describe aquí, y **Atajos de teclado**, que se describe en [Atajos de teclado](/docs/shortcuts/#change-a-shortcut).

## Aspecto {#appearance}

| Ajuste | Valor predeterminado | Qué hace |
|---|---|---|
| Tema | Sistema | **Sistema** sigue el modo claro u oscuro del ordenador. **Claro** y **Oscuro** fijan uno de los dos. Aquí también aparecen los temas personalizados de la carpeta de temas. |
| Idioma | Sistema | El idioma de los menús y los mensajes. Washi está disponible en 34 idiomas. |

<kbd>cmd-shift-l</kbd> alterna entre claro y oscuro en cualquier momento. Para crear tu propio tema, consulta [Temas personalizados](/docs/views/#custom-themes).

## Texto {#text}

| Ajuste | Valor predeterminado | Qué hace |
|---|---|---|
| Tipo de letra del texto | Sistema | El tipo de letra del texto de la nota. Cualquiera de los instalados en el ordenador. |
| Tipo de letra del código | Monoespaciado del sistema | El tipo de letra de los bloques de código, el código en línea y el modo de código fuente. |
| Tamaño del texto | 16 | El tamaño del texto en puntos con un zoom del 100 %, de 10 a 32. |
| Ancho de columna | 48 | El ancho de la columna de texto en em, de 30 a 120. Un em equivale a unos dos caracteres, así que con 48 caben unos 96 caracteres por línea. |

Ejemplo: con Tamaño del texto 18 y Ancho de columna 40, el texto es más grande y las líneas más cortas, lo que facilita la lectura en una pantalla grande. El zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) cambia el tamaño de la nota de forma temporal, sin tocar estos ajustes.

## Escritura {#typing}

| Ajuste | Valor predeterminado | Qué hace | Ejemplo |
|---|---|---|---|
| Números de línea en los bloques de código | Desactivado | Numera las líneas de todos los bloques de código. | |
| Superíndice ^x^ | Activado | El texto entre acentos circunflejos se muestra elevado. Al exportar se escribe como `<sup>`. | `x^2^` → x² |
| Subíndice ~x~ | Desactivado | El texto entre virgulillas sencillas se muestra rebajado. Viene desactivado porque GitHub interpreta una sola `~` como tachado. | `H~2~O` → H₂O |
| Cerrar paréntesis y comillas | Activado | Al escribir un paréntesis o una comilla de apertura se añade el de cierre. Con texto seleccionado, lo envuelve, y `*`, `` ` `` y `~` le dan formato. | `(` → `()` |
| Puntuación inteligente | Activado | Convierte los signos de máquina de escribir en signos tipográficos. Nunca dentro del código. | `--` → —, `...` → …, `it's` → it’s |
| Comillas | Según el idioma | Las comillas que escribe la puntuación inteligente. | ver más abajo |
| Códigos cortos de emoji | Activado | Convierte un código entre dos puntos en un emoji y muestra una lista mientras escribes. | `:tada:` → 🎉 |
| Revisar ortografía | Activado | Subraya las palabras mal escritas con puntos rojos. Haz clic con el botón derecho en una para ver sugerencias, **Aprender ortografía** o **Ignorar ortografía**. | |

### Comillas {#quotes}

| Opción | Al escribir `"quote"` obtienes |
|---|---|
| Según el idioma | las comillas del idioma de Washi, según la lista de abajo |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Rectas | "quote", sin cambios |

**Según el idioma** sigue el idioma de los menús de Washi (Ajustes → Idioma), no el idioma de la nota. El ruso, el ucraniano, el francés, el español, el italiano, el portugués, el catalán, el griego, el noruego, el árabe, el persa y el vietnamita usan « ». El alemán, el checo, el eslovaco, el polaco, el rumano, el croata, el húngaro, el danés, el búlgaro y el lituano usan „ “. Todos los demás idiomas usan “ ”.

### Diccionarios ortográficos {#spelling-dictionaries}

- **macOS** usa los diccionarios del propio Mac. Las palabras que aprendes se comparten con otras apps del Mac.
- **Windows** usa los correctores ortográficos de Windows, para los idiomas añadidos en la Configuración de Windows.
- **Linux** usa los diccionarios de Hunspell de `/usr/share/hunspell` y carpetas similares. Instala los de tus idiomas, por ejemplo `sudo apt install hunspell-de-de` o `sudo dnf install hunspell-de`.

Cada sistema de escritura se revisa en su propio idioma, así que si una nota mezcla ruso e inglés, se revisan los dos.

## Diapositivas {#slides}

Valores predeterminados para todas las presentaciones. Los ajustes propios de una presentación, en su front matter, tienen prioridad. Consulta [Diapositivas](/docs/slides/).

| Ajuste | Valor predeterminado | Qué hace |
|---|---|---|
| Tema | Clásico | **Clásico**, **Cálido (Gaia)** o **Centrado (Uncover)**: los tres temas de Marp. |
| Diapositivas oscuras | Desactivado | Texto claro sobre diapositivas oscuras. Una diapositiva con la clase `invert` pasa entonces a ser clara. |
| Tamaño | 16:9 | 16:9 o 4:3. |
| Tipo de letra de las diapositivas | Igual que el texto | Un tipo de letra solo para las diapositivas. |
| Números de diapositiva | Activado | Números en la esquina de cada diapositiva. |
| Encabezado | vacío | Texto en la parte superior de cada diapositiva. `{title}` se sustituye por el nombre de la nota. |
| Pie de página | vacío | Texto en la parte inferior de cada diapositiva, con `{title}` igual que en el encabezado. |

Ejemplo: el pie de página `{title} · ACME` en una nota llamada `Q4 review.md` muestra «Q4 review · ACME» en cada diapositiva.

## Asistente {#assistant}

| Ajuste | Valor predeterminado | Qué hace |
|---|---|---|
| Asistente | Automático | Qué herramienta de IA usar: Claude Code, Codex, Gemini CLI u Ollama. **Automático** elige la primera que encuentra en el ordenador. |
| Modelo para … | vacío | El nombre de un modelo para esa herramienta. Si está vacío, se usa el predeterminado de la herramienta. |

Tu texto solo va a la herramienta que elijas. Consulta [Asistente](/docs/assistant/).

## Archivos {#files}

| Ajuste | Qué hace |
|---|---|
| Archivos Markdown | Indica si Washi abre los archivos `.md` con doble clic, con un botón para convertirlo en la app predeterminada. Aparece en los sistemas donde Washi puede comprobarlo. |
| Pandoc | Indica si Pandoc está instalado, con un botón para descargarlo. Pandoc solo hace falta para exportar a EPUB, LaTeX, OpenDocument y RTF. |

## Carpeta de datos {#data-folder}

Los ajustes, los atajos, los temas personalizados y las pestañas sin guardar se guardan en una sola carpeta:

| Sistema | Carpeta |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Dentro hay:

- `settings.json`: los ajustes de esta página.
- `keymap.json`: tus propios atajos. Consulta [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: los temas personalizados.

Para volver a los ajustes predeterminados, sal de Washi y elimina `settings.json`. Si el archivo no se puede leer, Washi arranca con los valores predeterminados y conserva el archivo dañado como `settings.json.bad`.

### settings.json {#settingsjson}

El archivo se puede editar a mano mientras Washi está cerrado. Todas las claves son opcionales:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` o el nombre de un tema personalizado.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` o `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` significa la opción del sistema o Automático.
- `offer_default_app`: `false` oculta la barra que propone abrir los archivos Markdown con Washi.

### Ajustes aparte para pruebas {#separate-settings-for-testing}

Asigna otra carpeta a la variable de entorno `WASHI_SESSION_DIR` para ejecutar Washi con sus propios ajustes y pestañas sin guardar, por ejemplo para probar una compilación nueva sin tocar los tuyos:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
