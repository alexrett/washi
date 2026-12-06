---
title: Exportar Markdown para PDF, Word, HTML e EPUB no Washi
description: Como exportar uma nota do Washi para PDF, Word, HTML, diapositivos, EPUB, LaTeX, OpenDocument ou RTF, imprimi-la, partilhá-la e copiar texto formatado.
nav: Exportar, imprimir, partilhar
h1: Exportar, imprimir e partilhar
lead: Transforme uma nota num PDF, num documento Word, numa página web ou num livro digital, com as imagens, fórmulas e diagramas.
---

## Exportar {#export}

Ficheiro → Exportar e escolha um formato. O Washi pergunta onde guardar o ficheiro.

| Formato | Item do menu | Notas |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Paginado como a nota, com quebras de página. |
| Word | Word (.docx)… | Abre no Word, Pages, Google Docs e LibreOffice. |
| HTML | HTML… | Uma única página web que pode abrir em qualquer navegador ou publicar num site. |
| Diapositivos | Diapositivos (PDF)… | A nota como apresentação, um diapositivo por página. Consulte [Diapositivos](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Um livro digital para o Apple Books, o Kobo e outros leitores. |
| LaTeX | LaTeX (Pandoc)… | Um ficheiro `.tex` para LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Um ficheiro `.odt` para o LibreOffice. |
| RTF | RTF (Pandoc)… | Texto formatado para processadores de texto mais antigos. |

Todas as exportações incluem imagens, fórmulas, diagramas Mermaid, tabelas, notas de rodapé e o índice `[TOC]`. As ligações wiki passam a ligações normais.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument e RTF são gerados pelo [Pandoc](https://pandoc.org), um conversor gratuito. Da primeira vez que escolher um destes formatos, o Washi oferece-se para transferir o Pandoc, com cerca de 40 MB, e guarda-o para mais tarde. Também o pode obter antecipadamente em Definições → Ficheiros → Pandoc.

PDF, Word, HTML e diapositivos não precisam do Pandoc.

## Imprimir {#print}

Ficheiro → Imprimir pagina a nota tal como a exportação para PDF.

- O **macOS** mostra a caixa de diálogo de impressão habitual, onde também pode guardar como PDF.
- O **Windows e o Linux** abrem o PDF no visualizador de PDF do sistema; imprima a partir daí.

## Partilhar {#share}

No Mac, Ficheiro → Partilhar envia a nota pelo menu de partilha do sistema: Mail, Mensagens, AirDrop, Notas e outras apps.

## Copiar e colar {#copy-and-paste}

- Ao copiar texto do Washi, as outras apps recebem texto formatado: o negrito continua a negrito no Mail, no Word ou no Google Docs.
- Ao colar do Word, do Google Docs, do Pages ou de uma página web, obtém Markdown limpo, sem os tipos de letra nem as cores da página.
- <kbd>cmd-shift-v</kbd> cola como texto simples.

## No telemóvel e no tablet {#on-the-phone-and-tablet}

O botão de partilha numa nota oferece **Partilhar ficheiro Markdown**, **Exportar como PDF**, **Exportar como Word** e **Exportar como HTML**.
