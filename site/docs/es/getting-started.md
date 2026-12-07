---
title: Primeros pasos con Washi: instalar, abrir, escribir, guardar
description: Instala Washi en Mac, Windows o Linux, abre una carpeta de notas Markdown, escribe tu primera nota y descubre el guardado, las pestañas y la apertura rápida.
nav: Primeros pasos
h1: Primeros pasos
lead: Instala Washi, abre una carpeta de notas y escribe la primera en unos minutos.
---

## Instalación {#install}

| Sistema | Cómo |
|---|---|
| macOS 13 o posterior | Descarga el DMG o ejecuta `brew install --cask alexrett/tap/washi`. Consulta [Washi para Mac](/mac/). |
| Windows 10 o posterior, 64 bits | Instálalo desde [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), ejecuta el instalador o la versión portátil `washi.exe`. Consulta [Washi para Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 o posterior) | Instala el paquete `.deb` o `.rpm`, o descomprime el archivo. Consulta [Washi para Linux](/linux/). |
| iPhone y iPad, iOS 17 o posterior | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 o posterior | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi es gratis en todas las plataformas. No tiene cuenta, ni anuncios, ni rastreo.

## Abre tus notas {#open-your-notes}

Washi trabaja con los archivos que ya tienes en el disco. No hay ninguna biblioteca a la que importarlos.

- **Una carpeta.** Archivo → Abrir carpeta (<kbd>cmd-shift-o</kbd>) muestra la carpeta en la barra lateral. Haz clic en una nota para abrirla.
- **Un solo archivo.** Archivo → Abrir (<kbd>cmd-o</kbd>), o arrastra un archivo a la ventana.
- **Un archivo o una carpeta reciente.** Archivo → Abrir recientes.
- **Desde un terminal en el Mac.** `open -a Washi notes.md folder/` abre los archivos en pestañas y la carpeta en la barra lateral.

Para que Washi abra los archivos `.md` con doble clic, haz clic en **Usar por omisión** en la barra que pregunta «¿Abrir los archivos Markdown con Washi por omisión?», o ve a Ajustes → Archivos → Archivos Markdown. **Ahora no** oculta la barra para siempre; el botón de Ajustes sigue ahí.

## Escribe {#write}

Pulsa <kbd>cmd-n</kbd> para abrir una pestaña nueva y empieza a escribir. El Markdown se convierte en formato mientras escribes:

```markdown
# Lista de la compra

- [ ] Pan
- [x] Leche **fresca**
```

Aquí `# ` se convierte en un título, `- [ ] ` en una casilla y `**fresca**` en texto en negrita. El archivo conserva el Markdown, así que cualquier otro editor puede leerlo. En [Escribir en Markdown](/docs/writing/) tienes todo lo que puedes escribir.

## Guarda {#save}

- <kbd>cmd-s</kbd> guarda. La primera vez, Washi te pide un nombre y una carpeta.
- <kbd>cmd-shift-s</kbd> guarda una copia con otro nombre.
- La barra de estado indica **editado** mientras la nota tiene cambios sin guardar y **guardado** cuando ya está en el disco.

No puedes perder texto sin guardar al salir. Las pestañas sin guardar se conservan y vuelven en el siguiente inicio, incluso después de un fallo.

Al guardar, Washi solo reescribe las partes que has cambiado. Los bloques que no has editado se quedan exactamente como estaban, byte a byte, así que un archivo escrito en otro editor conserva su estilo.

Si una nota cambia en el disco mientras tiene cambios sin guardar en Washi, una barra te pregunta qué versión quieres conservar: **Cargar desde el disco** o **Conservar mi versión**.

## Encuentra una nota {#find-a-note}

- **Apertura rápida** (<kbd>cmd-p</kbd>): escribe parte del nombre de una nota y pulsa <kbd>enter</kbd>.
- **Buscar en la carpeta** (<kbd>cmd-shift-f</kbd>): busca texto en todas las notas de la carpeta de la barra lateral.
- **Buscar en la nota** (<kbd>cmd-f</kbd>): resalta todas las coincidencias mientras escribes.

## Pestañas {#tabs}

- Cada nota se abre en su propia pestaña. <kbd>cmd-w</kbd> la cierra.
- <kbd>ctrl-tab</kbd> y <kbd>ctrl-shift-tab</kbd>, o <kbd>cmd-shift-]</kbd> y <kbd>cmd-shift-[</kbd>, pasan de una pestaña a otra.
- Haz clic con el botón derecho en una pestaña, o usa el menú Ventana, para cerrar las demás pestañas, las de la derecha o la izquierda, o todas.

## Siguientes pasos {#next}

- [Atajos de teclado](/docs/shortcuts/)
- [Ajustes](/docs/settings/)
- [Preguntas y respuestas](/docs/faq/)
