---
title: Exportar Markdown a PDF, Word, HTML y EPUB en Washi
description: Cómo exportar una nota de Washi a PDF, Word, HTML, diapositivas, EPUB, LaTeX, OpenDocument o RTF, imprimirla, compartirla y copiar texto con formato.
nav: Exportar, imprimir, compartir
h1: Exportar, imprimir y compartir
lead: Convierte una nota en un PDF, un documento de Word, una página web o un libro electrónico, con sus imágenes, fórmulas y diagramas.
---

## Exportar {#export}

Archivo → Exportar y elige un formato. Washi te pregunta dónde guardar el archivo.

| Formato | Elemento del menú | Notas |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Maquetado como la nota, con saltos de página. |
| Word | Word (.docx)… | Se abre en Word, Pages, Google Docs y LibreOffice. |
| HTML | HTML… | Una página web que puedes abrir en cualquier navegador o publicar en un sitio. |
| Diapositivas | Diapositivas (PDF)… | La nota como presentación, una diapositiva por página. Consulta [Diapositivas](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Un libro electrónico para Apple Books, Kobo y otros lectores. |
| LaTeX | LaTeX (Pandoc)… | Un archivo `.tex` para LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Un archivo `.odt` para LibreOffice. |
| RTF | RTF (Pandoc)… | Texto enriquecido para procesadores de texto antiguos. |

Todas las exportaciones incluyen las imágenes, las fórmulas, los diagramas Mermaid, las tablas, las notas al pie y el índice de `[TOC]`. Los enlaces wiki se convierten en enlaces normales.

## Pandoc {#pandoc}

Los formatos EPUB, LaTeX, OpenDocument y RTF los genera [Pandoc](https://pandoc.org), un conversor gratuito. La primera vez que eliges uno de ellos, Washi se ofrece a descargar Pandoc, unos 40 MB, y lo guarda para más adelante. También puedes descargarlo de antemano en Ajustes → Archivos → Pandoc.

PDF, Word, HTML y las diapositivas no necesitan Pandoc.

## Imprimir {#print}

Archivo → Imprimir maqueta la nota igual que la exportación a PDF.

- **macOS** muestra el diálogo de impresión habitual, donde también puedes guardar como PDF.
- **Windows y Linux** abren el PDF en el visor de PDF del sistema; imprime desde allí.

## Compartir {#share}

En el Mac, Archivo → Compartir envía la nota con el menú de compartir del sistema: Mail, Mensajes, AirDrop, Notas y otras apps.

## Copiar y pegar {#copy-and-paste}

- Al copiar texto desde Washi, las demás apps reciben texto con formato: la negrita sigue en negrita en Mail, Word o Google Docs.
- Al pegar desde Word, Google Docs, Pages o una página web obtienes Markdown limpio, sin los tipos de letra ni los colores de la página.
- <kbd>cmd-shift-v</kbd> pega como texto sin formato.

## En el móvil y la tableta {#on-the-phone-and-tablet}

El botón de compartir de una nota ofrece **Compartir archivo Markdown**, **Exportar como PDF**, **Exportar como Word** y **Exportar como HTML**.
