---
title: El asistente de Washi: edita notas con tu propia IA
description: Usa Claude Code, Codex, Gemini CLI u Ollama en Washi para mejorar, acortar, traducir o resumir una nota, o hacer diapositivas. Sin servicio de IA propio.
nav: Asistente
h1: Asistente
lead: Pregunta sobre una nota o deja que una herramienta de IA la mejore, la acorte o la traduzca. Washi usa una herramienta que ya tienes; no tiene servicio de IA propio.
---

El asistente está en la app de escritorio para Mac, Windows y Linux.

## Qué necesitas {#what-you-need}

Una de estas herramientas de línea de comandos, instalada en el ordenador y con la sesión iniciada:

| Herramienta | Dónde conseguirla |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), que ejecuta los modelos en tu propio ordenador, sin conexión |

Washi encuentra la herramienta por sí solo. Si no encuentra ninguna, el asistente te lo dice; instala una y vuelve a abrir Washi. Si hay más de una, elige en Ajustes → Asistente, o con **Elegir asistente…** en el menú del asistente.

Tu texto solo va a la herramienta que elegiste, con tu propia cuenta. Con Ollama, no sale del ordenador.

## Ábrelo {#open-it}

<kbd>cmd-shift-a</kbd>, Visualización → Asistente, o el botón de los destellos de la barra de estado. Se abre junto a la nota.

## Pregunta {#ask}

Escribe una pregunta sobre la nota y pulsa <kbd>enter</kbd>, por ejemplo:

- «¿Qué cuestiones quedan abiertas en este plan?»
- «Escribe tres títulos para esta entrada.»
- «¿El tono del segundo párrafo es demasiado duro?»

**Detener** corta una respuesta antes de que termine. **Borrar conversación** empieza de cero.

## Acciones {#actions}

Selecciona texto para trabajar solo con esa parte; si no hay nada seleccionado, la acción trabaja con toda la nota.

| Acción | Qué hace |
|---|---|
| Mejorar | Una redacción más clara y fluida con el mismo significado |
| Corregir gramática | Solo ortografía, gramática y puntuación |
| Simplificar | Palabras y frases más cortas |
| Más corto | Las mismas ideas en menos palabras |
| Más largo | Más detalles y ejemplos |
| Más formal | Un tono profesional |
| Más cercano | Un tono más cálido e informal |
| Ordenar formato | Títulos, listas y espaciado coherentes en el Markdown |
| Resumir | Un resumen breve |
| Seguir escribiendo | Continúa donde termina el texto |
| Traducir… | Al idioma que elijas |
| A diapositivas | Convierte el texto en una [presentación](/docs/slides/) |

## Usa la respuesta {#use-the-answer}

Debajo de cada respuesta están los botones que le corresponden:

- **Reemplazar** pone el resultado de una acción en lugar de la selección o de la nota.
- **Insertar después** lo añade tras el texto, para **Seguir escribiendo**.
- **Abrir en pestaña nueva** lo pone en una nota nueva, como hace **A diapositivas** con su presentación.
- **Insertar** pone la respuesta a una pregunta en el cursor, o en lugar de la selección.
- **Copiar** la copia.

Un solo <kbd>cmd-z</kbd> deshace lo que ha cambiado el asistente. Las ediciones funcionan en la vista con formato, no en el modo de código fuente.

Si cambiaste el texto mientras el asistente trabajaba, Washi no lo reemplaza; copia la respuesta en su lugar.

## Elige un modelo {#choose-a-model}

Ajustes → Asistente → **Modelo para …** admite un nombre de modelo para cada herramienta, por ejemplo `sonnet` para Claude Code o `llama3.2` para Ollama. Déjalo vacío para usar el predeterminado de la herramienta.
