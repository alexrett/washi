---
title: Exporter du Markdown en PDF, Word, HTML et EPUB avec Washi
description: Exporter une note Washi en PDF, Word, HTML, diapositives, EPUB, LaTeX, OpenDocument ou RTF, l'imprimer, la partager et copier du texte mis en forme.
nav: Exporter, imprimer, partager
h1: Exporter, imprimer et partager
lead: Transformez une note en PDF, en document Word, en page web ou en livre numérique, avec ses images, formules et diagrammes.
---

## Exporter {#export}

Fichier → Exporter, puis choisissez un format. Washi demande où enregistrer le fichier.

| Format | Élément de menu | Remarques |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Mis en page comme la note, avec des sauts de page. |
| Word | Word (.docx)… | S'ouvre dans Word, Pages, Google Docs et LibreOffice. |
| HTML | HTML… | Une page web à ouvrir dans n'importe quel navigateur ou à mettre sur un site. |
| Diapositives | Diapositives (PDF)… | La note en diaporama, une diapositive par page. Voir [Diapositives](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Un livre numérique pour Apple Books, Kobo et d'autres liseuses. |
| LaTeX | LaTeX (Pandoc)… | Un fichier `.tex` pour LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Un fichier `.odt` pour LibreOffice. |
| RTF | RTF (Pandoc)… | Du texte enrichi pour les traitements de texte plus anciens. |

Chaque exportation inclut les images, les formules, les diagrammes Mermaid, les tableaux, les notes de bas de page et la table des matières `[TOC]`. Les liens wiki deviennent des liens ordinaires.

## Pandoc {#pandoc}

Les formats EPUB, LaTeX, OpenDocument et RTF sont produits par [Pandoc](https://pandoc.org), un convertisseur gratuit. La première fois que vous choisissez l'un d'eux, Washi propose de télécharger Pandoc (environ 40 Mo) et le conserve pour plus tard. Vous pouvez aussi l'obtenir à l'avance dans Réglages → Fichiers → Pandoc.

Le PDF, Word, le HTML et les diapositives n'ont pas besoin de Pandoc.

## Imprimer {#print}

Fichier → Imprimer met la note en page comme l'exportation PDF.

- **macOS** affiche la zone de dialogue d'impression habituelle, d'où vous pouvez aussi enregistrer en PDF.
- **Windows et Linux** ouvrent le PDF dans le lecteur PDF du système ; imprimez depuis celui-ci.

## Partager {#share}

Sur Mac, Fichier → Partager envoie la note via le menu de partage du système : Mail, Messages, AirDrop, Notes et d'autres apps.

## Copier et coller {#copy-and-paste}

- Copier du texte depuis Washi donne du texte mis en forme aux autres apps : le gras reste en gras dans Mail, Word ou Google Docs.
- Coller depuis Word, Google Docs, Pages ou une page web donne du Markdown propre, sans les polices ni les couleurs de la page.
- <kbd>cmd-shift-v</kbd> colle en texte brut.

## Sur téléphone et tablette {#on-the-phone-and-tablet}

Le bouton de partage d'une note propose **Partager le fichier Markdown**, **Exporter en PDF**, **Exporter en Word** et **Exporter en HTML**.
