---
title: Exporta Markdown a PDF, Word, HTML i EPUB amb el Washi
description: Com exportar una nota del Washi a PDF, Word, HTML, diapositives, EPUB, LaTeX, OpenDocument o RTF, imprimir-la, compartir-la i copiar-ne text amb format.
nav: Exportar, imprimir, compartir
h1: Exportar, imprimir i compartir
lead: Converteix una nota en un PDF, un document de Word, una pàgina web o un llibre electrònic, amb les imatges, les fórmules i els diagrames.
---

## Exportar {#export}

Arxiu → Exporta i tria un format. El Washi et demana on vols desar el fitxer.

| Format | Element del menú | Notes |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Compost com la nota, amb salts de pàgina. |
| Word | Word (.docx)… | S'obre amb Word, Pages, Google Docs i LibreOffice. |
| HTML | HTML… | Una sola pàgina web que pots obrir en qualsevol navegador o publicar en un lloc web. |
| Diapositives | Diapositives (PDF)… | La nota com a presentació, una diapositiva per pàgina. Consulta [Diapositives](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Un llibre electrònic per a Apple Books, Kobo i altres lectors. |
| LaTeX | LaTeX (Pandoc)… | Un fitxer `.tex` per a LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Un fitxer `.odt` per a LibreOffice. |
| RTF | RTF (Pandoc)… | Text enriquit per a processadors de text antics. |

Totes les exportacions inclouen imatges, fórmules, diagrames Mermaid, taules, notes al peu i l'índex `[TOC]`. Els enllaços wiki es converteixen en enllaços normals.

## Pandoc {#pandoc}

Els formats EPUB, LaTeX, OpenDocument i RTF els genera [Pandoc](https://pandoc.org), un convertidor gratuït. La primera vegada que en tries un, el Washi s'ofereix a baixar Pandoc, d'uns 40 MB, i el conserva per a més endavant. També el pots obtenir per avançat a Configuració → Arxius → Pandoc.

PDF, Word, HTML i les diapositives no necessiten Pandoc.

## Imprimir {#print}

Arxiu → Imprimeix… compon la nota igual que l'exportació a PDF.

- **macOS** mostra el diàleg d'impressió habitual, on també pots desar com a PDF.
- **Windows i Linux** obren el PDF al visualitzador de PDF del sistema; imprimeix des d'allà.

## Compartir {#share}

Al Mac, Arxiu → Comparteix… envia la nota amb el menú de compartir del sistema: Mail, Missatges, AirDrop, Notes i altres apps.

## Copiar i enganxar {#copy-and-paste}

- En copiar text des del Washi, les altres apps reben text amb format: la negreta continua en negreta a Mail, Word o Google Docs.
- En enganxar des de Word, Google Docs, Pages o una pàgina web, s'obté Markdown net, sense els tipus de lletra ni els colors de la pàgina.
- <kbd>cmd-shift-v</kbd> enganxa com a text sense format.

## Al telèfon i la tauleta {#on-the-phone-and-tablet}

El botó de compartir d'una nota ofereix **Comparteix el fitxer Markdown**, **Exporta com a PDF**, **Exporta com a Word** i **Exporta com a HTML**.
