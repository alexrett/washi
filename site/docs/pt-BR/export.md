---
title: Exporte Markdown para PDF, Word, HTML e EPUB no Washi
description: Como exportar uma nota do Washi para PDF, Word, HTML, slides, EPUB, LaTeX, OpenDocument ou RTF, imprimir, compartilhar e copiar texto formatado.
nav: Exportar, imprimir
h1: Exportar, imprimir e compartilhar
lead: Transforme uma nota em PDF, documento do Word, página da web ou e-book, com as imagens, fórmulas e diagramas dela.
---

## Exportar {#export}

Arquivo → Exportar e escolha um formato. O Washi pergunta onde salvar o arquivo.

| Formato | Item do menu | Observações |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Diagramado como a nota, com quebras de página. |
| Word | Word (.docx)… | Abre no Word, Pages, Google Docs e LibreOffice. |
| HTML | HTML… | Uma página da web que você pode abrir em qualquer navegador ou publicar em um site. |
| Slides | Slides (PDF)… | A nota como apresentação, um slide por página. Veja [Slides](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Um e-book para o Apple Books, Kobo e outros leitores. |
| LaTeX | LaTeX (Pandoc)… | Um arquivo `.tex` para o LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Um arquivo `.odt` para o LibreOffice. |
| RTF | RTF (Pandoc)… | Texto formatado para processadores de texto mais antigos. |

Toda exportação inclui imagens, fórmulas, diagramas Mermaid, tabelas, notas de rodapé e o sumário `[TOC]`. Os links wiki viram links comuns.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument e RTF são gerados pelo [Pandoc](https://pandoc.org), um conversor gratuito. Na primeira vez que você escolhe um deles, o Washi oferece baixar o Pandoc, cerca de 40 MB, e o guarda para depois. Você também pode baixá-lo antes em Ajustes → Arquivos → Pandoc.

PDF, Word, HTML e slides não precisam do Pandoc.

## Imprimir {#print}

Arquivo → Imprimir diagrama a nota do mesmo jeito que a exportação para PDF.

- O **macOS** mostra a janela de impressão de sempre, onde você também pode salvar como PDF.
- O **Windows e o Linux** abrem o PDF no visualizador de PDF do sistema; imprima por lá.

## Compartilhar {#share}

No Mac, Arquivo → Compartilhar envia a nota pelo menu de compartilhamento do sistema: Mail, Mensagens, AirDrop, Notas e outros apps.

## Copiar e colar {#copy-and-paste}

- Ao copiar texto do Washi, os outros apps recebem texto formatado: o negrito continua negrito no Mail, no Word ou no Google Docs.
- Colar do Word, Google Docs, Pages ou de uma página da web gera Markdown limpo, sem as fontes e cores da página.
- <kbd>cmd-shift-v</kbd> cola como texto simples.

## No celular e no tablet {#on-the-phone-and-tablet}

O botão de compartilhar de uma nota oferece **Compartilhar Arquivo Markdown**, **Exportar como PDF**, **Exportar como Word** e **Exportar como HTML**.
