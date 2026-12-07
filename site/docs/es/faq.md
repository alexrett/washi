---
title: Preguntas y respuestas sobre Washi: soluciones rápidas
description: Respuestas rápidas sobre Washi: salir del modo máquina de escribir o concentración, recuperar la barra lateral, ver el Markdown, sincronizar y más.
nav: Preguntas y respuestas
h1: Preguntas y respuestas
lead: Respuestas breves a lo que más se pregunta. Los atajos se muestran para tu sistema.
faq: true
---

## Algo ha desaparecido {#something-disappeared}

### Han desaparecido las pestañas, la barra lateral y la barra de estado. ¿Cómo las recupero? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Estás en el modo máquina de escribir. Pulsa <kbd>escape</kbd> o <kbd>f9</kbd> para salir, o haz clic en el botón discreto de la esquina superior derecha de la ventana. Consulta [Modo máquina de escribir](/docs/views/#typewriter-mode).

### Todo está atenuado menos un párrafo. ¿Cómo lo quito? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Es el modo concentración. Pulsa <kbd>f8</kbd> o elige Visualización → Modo concentración.

### Ha desaparecido la barra lateral. ¿Cómo la vuelvo a mostrar? {#the-sidebar-is-gone-how-do-i-show-it-again}

Pulsa <kbd>cmd-\</kbd> o elige Visualización → Mostrar u ocultar barra lateral. Si también han desaparecido las pestañas, pulsa antes <kbd>escape</kbd>.

### Veo `#`, `**` y `|` en lugar del formato. ¿Cómo vuelvo atrás? {#i-see-and-instead-of-formatting-how-do-i-go-back}

La nota está en modo de código fuente. Pulsa <kbd>cmd-/</kbd> para volver a verla con formato. Los archivos que no son Markdown, como `.txt`, `.json` o `.html`, siempre se abren como código fuente.

### De repente el texto se ve enorme o diminuto. {#the-text-suddenly-got-very-big-or-very-small}

Pulsa <kbd>cmd-0</kbd> para volver al tamaño real. Para cambiar el tamaño de forma permanente, usa Ajustes → Tamaño del texto.

### El panel del asistente estorba. {#the-assistant-panel-is-in-the-way}

Pulsa <kbd>cmd-shift-a</kbd> para ocultarlo.

## Escritura {#writing}

### He escrito `**` o `#` y quiero que se quede como texto, sin formato. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Pulsa <kbd>cmd-z</kbd> justo después de que se convierta en formato: deshacer una vez recupera exactamente lo que escribiste.

### ¿Cómo salgo de un bloque de código? {#how-do-i-get-out-of-a-code-block}

Pulsa <kbd>enter</kbd> en la última línea vacía del bloque, o la flecha abajo al final de la nota.

### ¿Cómo salgo de una tabla? {#how-do-i-get-out-of-a-table}

Pulsa <kbd>cmd-enter</kbd>. El cursor pasa a la línea que hay después de la tabla.

### ¿Cómo termino una lista? {#how-do-i-end-a-list}

Pulsa <kbd>enter</kbd> en un elemento vacío.

### ¿Cómo hago un salto de línea sin empezar un párrafo nuevo? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Pulsa <kbd>shift-enter</kbd>.

### ¿Cómo vuelvo a convertir un título en texto normal? {#how-do-i-turn-a-heading-back-into-normal-text}

Pulsa <kbd>cmd-alt-0</kbd> o elige Formato → Párrafo.

### Los guiones y las comillas cambian mientras escribo. ¿Cómo lo evito? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Desactiva Ajustes → **Puntuación inteligente**. Para mantenerla pero cambiar el tipo de comillas, usa Ajustes → **Comillas**. Justo después de un cambio, <kbd>cmd-z</kbd> lo deshace en ese punto concreto.

### Al escribir un paréntesis se añade otro. ¿Cómo lo evito? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Desactiva Ajustes → **Cerrar paréntesis y comillas**.

### `H~2~O` aparece tachado o como texto normal. ¿Cómo consigo el subíndice? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Activa Ajustes → **Subíndice ~x~**. Viene desactivado porque GitHub interpreta una sola `~` como tachado.

### ¿Cómo pego sin formato? {#how-do-i-paste-without-formatting}

Pulsa <kbd>cmd-shift-v</kbd>.

### Hay palabras subrayadas en rojo. ¿Cómo desactivo la revisión ortográfica? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Desactiva Ajustes → **Revisar ortografía**. Para aceptar una palabra concreta, haz clic con el botón derecho en ella y elige **Aprender ortografía**.

### La revisión ortográfica no funciona en Linux. {#spell-checking-doesnt-work-on-linux}

Washi usa los diccionarios de Hunspell del sistema. Instala los de tus idiomas, por ejemplo `sudo apt install hunspell-en-us hunspell-ru`, y reinicia Washi.

## Archivos {#files}

### ¿Dónde se guardan mis notas? {#where-are-my-notes-saved}

Donde tú las guardes: Washi trabaja con archivos `.md` normales en tus propias carpetas. Una nota nueva te pide un lugar la primera vez que pulsas <kbd>cmd-s</kbd>. Las notas nunca se guardan en una base de datos oculta.

### He salido sin guardar. ¿He perdido el texto? {#i-quit-without-saving-is-my-text-lost}

No. Las pestañas sin guardar se conservan y vuelven la próxima vez que abres Washi, incluso después de un fallo.

### Una nota ha cambiado en el disco mientras la tenía abierta. ¿Y ahora qué? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Si no tienes cambios sin guardar, Washi carga la nueva versión por sí solo. Si los tienes, una barra te pide que elijas: **Cargar desde el disco** se queda con el archivo del disco y **Conservar mi versión** mantiene tus cambios.

### ¿Cómo hago que Washi abra los archivos Markdown con doble clic? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Haz clic en **Usar por omisión** en la barra que lo propone, o ve a Ajustes → Archivos → Archivos Markdown.

### ¿Adónde van las imágenes que suelto en una nota? {#where-do-pictures-go-when-i-drop-them-into-a-note}

A una carpeta `assets` junto a la nota, con un enlace en la nota. La nota y sus imágenes se quedan juntas.

### ¿Cómo encuentro una nota si no recuerdo dónde está? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Abre su carpeta en la barra lateral y pulsa <kbd>cmd-p</kbd> para buscarla por su nombre, o <kbd>cmd-shift-f</kbd> para buscar en el texto de todas las notas.

### ¿Dónde se guardan los ajustes y los atajos? {#where-are-the-settings-and-shortcuts-stored}

En la carpeta de datos: `~/Library/Application Support/dev.malikov.washi` en el Mac, `%APPDATA%\dev.malikov.washi` en Windows y `~/.local/share/dev.malikov.washi` en Linux. Consulta [Carpeta de datos](/docs/settings/#data-folder).

### ¿Cómo restablezco todos los ajustes? {#how-do-i-reset-all-settings}

Sal de Washi, elimina `settings.json` de la carpeta de datos y vuelve a abrir Washi. Para restablecer solo los atajos, usa **Restablecer todo** en la página Atajos de teclado de los Ajustes.

## Atajos de teclado {#shortcuts}

### ¿Cómo cambio un atajo? {#how-do-i-change-a-shortcut}

En Ajustes → Atajos de teclado, busca el comando, haz clic en **Cambiar** y pulsa las teclas nuevas. Consulta [Cambiar un atajo](/docs/shortcuts/#change-a-shortcut).

### Un atajo no funciona. {#a-shortcut-doesnt-work}

Puede que otra app lo capture antes, o que un comando de Washi use las mismas teclas: Ajustes → Atajos de teclado muestra «También lo usa» junto a esas teclas. Los atajos de formato no funcionan en el modo de código fuente; pulsa <kbd>cmd-/</kbd> para salir de él.

### F8 y F9 no funcionan en mi teclado. {#f8-and-f9-dont-work-on-my-keyboard}

En muchos portátiles, las teclas F controlan el brillo y el volumen. Mantén pulsada Fn mientras las pulsas, o asigna otras teclas a los comandos en Ajustes → Atajos de teclado: Modo máquina de escribir y Modo concentración. Para salir del modo máquina de escribir, también sirve <kbd>escape</kbd>.

## Sincronización y Git {#sync-and-git}

### ¿Cómo uso las mismas notas en el ordenador y en el móvil? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Guárdalas en un repositorio Git y usa la [sincronización con Git](/docs/git/), o, entre dispositivos de Apple, guárdalas en iCloud Drive.

### «Git no está instalado». ¿Qué hago? {#git-isnt-installed-what-do-i-do}

Instala Git: en el Mac, ejecuta `xcode-select --install` en Terminal; en Windows, instala Git for Windows; en Linux, instala el paquete `git`.

### «Git no ha podido iniciar sesión en el remoto». ¿Qué hago? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git todavía no tiene acceso al repositorio en este ordenador. Inicia sesión una vez en un terminal, por ejemplo con `gh auth login` y `gh auth setup-git`, o configura una clave SSH. Consulta [Iniciar sesión](/docs/git/#signing-in).

### El Pull se ha detenido por conflictos. {#pull-stopped-with-conflicts}

Abre las notas marcadas con `!`, quédate con el texto que quieras entre las líneas `<<<<<<<` y `>>>>>>>`, borra las líneas de marca, guarda y pulsa **Continuar**. **Abortar** cancela el pull.

### Mi móvil ha creado un archivo llamado «(conflict …)». {#my-phone-made-a-file-called-conflict}

La nota cambió en dos dispositivos antes de que se sincronizaran. Tu versión se ha quedado en su sitio y la otra se ha guardado al lado. Compáralas, quédate con lo que quieras y borra la copia.

## Exportación y diapositivas {#export-and-slides}

### Al exportar a EPUB me pide descargar algo. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument y RTF necesitan Pandoc, un conversor gratuito de unos 40 MB. Washi lo descarga una vez y lo conserva. PDF, Word y HTML no lo necesitan.

### ¿Cómo imprimo? {#how-do-i-print}

Archivo → Imprimir. En Windows y Linux la nota se abre como PDF en el visor del sistema, y se imprime desde allí.

### ¿Cómo convierto una nota en diapositivas? {#how-do-i-turn-a-note-into-slides}

Visualización → Reproducir presentación (<kbd>cmd-alt-p</kbd>). Las líneas con `---` separan las diapositivas; si no hay ninguna, cada título `#` y `##` empieza una. Consulta [Diapositivas](/docs/slides/).

### ¿Cómo veo mis notas del orador durante una presentación? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Pulsa <kbd>n</kbd>. Las notas del orador son comentarios HTML en una diapositiva: `<!-- like this -->`.

## Asistente {#assistant}

### El asistente dice que no se ha encontrado ningún asistente. {#the-assistant-says-no-assistant-was-found}

Instala Claude Code, Codex, Gemini CLI u Ollama, inicia sesión en él y vuelve a abrir Washi. Consulta [Asistente](/docs/assistant/).

### ¿Washi envía mis notas a algún sitio? {#does-washi-send-my-notes-anywhere}

Solo si usas el asistente, y entonces solo a la herramienta de IA que elegiste, con tu propia cuenta. Con Ollama, nada sale del ordenador. Washi en sí no tiene servidores, ni cuentas, ni rastreo.

### El botón Reemplazar del asistente no funciona. {#the-assistants-replace-button-doesnt-work}

El texto cambió mientras el asistente trabajaba, o la nota está en modo de código fuente. Pulsa <kbd>cmd-/</kbd> para salir del modo de código fuente, o copia la respuesta y pégala tú.
