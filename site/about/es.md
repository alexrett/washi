---
title: Sobre Washi: editor de Markdown gratis para todo dispositivo
description: Por qué existe Washi, qué promete, cómo está hecho en Rust con GPUI y qué viene después. Gratis en cinco plataformas, código abierto, sin rastreo.
nav: Acerca de
h1: Sobre Washi
lead: Un editor de Markdown que quería para mí, en todos mis dispositivos, gratis y sin tener que registrarse.
---

## Por qué lo hice {#why}

Usé Typora durante años y en general estaba contento con él. Luego me pregunté si me daba todo lo que necesitaba, y la respuesta fue no, dos veces.

- Quería el mismo editor en el móvil, y Typora no tiene app móvil.
- Una licencia sirve para tres dispositivos. Para añadir uno nuevo hay que renunciar a otro. ¿Y por qué un editor de texto tendría que costar dinero?

Hay otros editores, claro. Obsidian es bueno, pero la sincronización y la publicación son [servicios de pago](/obsidian-alternative/). Parece que a estas alturas todo el mundo ha escrito su propio editor, pero los que probé o eran de pago o les faltaba algo que uso a diario.

Así que escribí Washi. Ahora es el editor en el que escribo todos los días.

## Lo que promete Washi {#promises}

- **Gratis, en todas las plataformas.** Mac, Windows, Linux, iPhone y iPad, y Android. Sin prueba, sin versión de pago, sin claves de licencia. No va a convertirse en un producto comercial.
- **Tus notas son archivos normales.** Cada nota es un archivo `.md` en la carpeta que tú elijas. Cualquier otro editor las abre, hoy y dentro de veinte años.
- **Sin cuenta y sin rastreo.** Sin telemetría, sin analíticas, sin anuncios. La app solo se conecta a la red cuando se lo pides: para sincronizar con Git, mostrar una imagen de la web enlazada en una nota o descargar Pandoc.
- **Sin actualizaciones automáticas.** Las versiones nuevas llegan desde la tienda, Homebrew o GitHub cuando decides instalarlas.
- **Código abierto.** El código está en [GitHub](https://github.com/alexrett/washi). Si no te fías de una compilación, compílala tú mismo.

## Qué sabe hacer {#features}

- Markdown que se ve como el texto terminado mientras escribes: tablas, listas de tareas, código resaltado, notas al pie, enlaces entre notas. Una tecla te lleva al código fuente.
- Fórmulas en LaTeX y diagramas de Mermaid dibujados dentro de la nota.
- Exportación a PDF, Word, HTML, EPUB y LaTeX.
- El corrector ortográfico de tu propio sistema, en tus idiomas.
- Diapositivas sencillas escritas en Markdown, al estilo de [Marp](https://marp.app/).
- Un asistente que usa la herramienta de IA que ya tienes, como Claude Code, Codex, Gemini CLI u Ollama, dentro de la app de escritorio. Washi no tiene un servicio de IA propio.
- Pocas distracciones: casi todo tiene un atajo de teclado, hay modo concentración y modo máquina de escribir, y el tamaño del texto cambia con una tecla.
- Temas claro y oscuro, y temas propios.
- Nada que guardar a mano. Empieza a escribir y la nota ya queda guardada en la app hasta que le des un sitio en el disco, como hace Sublime Text.
- Tres formas de tener tus notas en varios dispositivos:
  - enviar una nota a través de cualquier app de tu dispositivo;
  - guardar la carpeta en iCloud Drive, Dropbox, OneDrive o cualquier otro servicio de sincronización de carpetas;
  - sincronizar con Git. Git viene integrado en las apps de móvil y tableta. En el ordenador, Washi usa el Git que ya tienes, con un asistente dentro de la app.
- En desarrollo: un diseño para el iPhone Duo plegable.

Todo se explica paso a paso en la [guía de uso](/docs/).

## Cómo está hecho {#how}

Washi está escrito en Rust y dibuja su propia interfaz con [GPUI](https://www.gpui.rs/), el framework del editor [Zed](https://zed.dev/). No lleva ninguna página web dentro: arranca rápido y se mantiene ligero.

Un mismo código sirve para las cinco plataformas. GPUI funciona en Mac, Windows y Linux; para iPhone, iPad y Android, Washi lleva sus propias adaptaciones. La interfaz está traducida a 34 idiomas, y este sitio también.

La primera línea se escribió el 29 de noviembre de 2026, y la versión 1.0 salió ese mismo día. En su primera semana Washi tuvo 14 versiones. La mayor parte del código se escribió junto con un asistente de programación con IA: todo desarrollador que se precie tiene que escribir un editor de texto alguna vez, y este es el mío.

Cada versión se compila para las cinco plataformas en las máquinas gratuitas de GitHub. Eso lleva tiempo, así que las versiones saldrán cada dos a cuatro semanas.

## Qué viene después {#next}

- Apps más pequeñas: las compilaciones todavía llevan mucha información de depuración.
- Abrir archivos grandes más rápido.
- Pulir cada plataforma. Pruebo sobre todo en Mac y iPhone; Windows, Linux y Android funcionan, pero necesitan más atención.
- Una sensación general mejor, en los pequeños detalles.
- Más pruebas automáticas en cada plataforma.

## Gracias {#thanks}

Washi no existiría sin el equipo y la comunidad de Zed y su GPUI. También se apoya en [Typst](https://typst.app/) para PDF y diapositivas, RaTeX para fórmulas, merman para Mermaid, cosmic-text para el texto, syntect y tree-sitter para resaltar código, libgit2 para Git en el móvil, [Pandoc](https://pandoc.org/) para EPUB y LaTeX, y muchos otros proyectos de código abierto.

## Participa {#join}

Si esta forma de hacer las cosas va contigo, bienvenido. Usa Washi, [informa de problemas e ideas](https://github.com/alexrett/washi/issues) y envía cambios en [GitHub](https://github.com/alexrett/washi). Escribir debería ser cómodo, en cualquier dispositivo, y gratis.
