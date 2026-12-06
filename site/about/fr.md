---
title: À propos de Washi : éditeur Markdown gratuit, partout
description: Pourquoi Washi existe, ce qu'il promet, comment il est fait en Rust avec GPUI et la suite. Gratuit sur cinq plateformes, open source, sans pistage.
nav: À propos
h1: À propos de Washi
lead: Un éditeur Markdown que je voulais pour moi-même, sur tous mes appareils, gratuit et sans inscription.
---

## Pourquoi je l'ai fait {#why}

J'ai utilisé Typora pendant des années et j'en étais plutôt content. Puis je me suis demandé s'il m'apportait tout ce dont j'avais besoin, et la réponse a été non, deux fois.

- Je voulais le même éditeur sur mon téléphone, et Typora n'a pas d'app mobile.
- Une licence fonctionne sur trois appareils. Pour en ajouter un nouveau, il faut renoncer à l'un d'eux. Et pourquoi un éditeur de texte devrait-il coûter de l'argent ?

Il existe d'autres éditeurs, bien sûr. Obsidian en est un bon, mais la synchronisation et la publication y sont des [services payants](/obsidian-alternative/). Tout le monde semble avoir écrit son propre éditeur, mais ceux que j'ai essayés étaient soit payants, soit privés de quelque chose dont je me sers tous les jours.

Alors j'ai écrit Washi. C'est l'éditeur dans lequel j'écris tous les jours désormais.

## Ce que promet Washi {#promises}

- **Gratuit, sur toutes les plateformes.** Mac, Windows, Linux, iPhone et iPad, et Android. Pas d'essai, pas d'offre payante, pas de clé de licence. Ce ne deviendra pas un produit commercial.
- **Vos notes sont de simples fichiers.** Chaque note est un fichier `.md` dans un dossier de votre choix. N'importe quel autre éditeur les ouvre, aujourd'hui comme dans vingt ans.
- **Ni compte, ni pistage.** Pas de télémétrie, pas de statistiques, pas de publicité. L'app ne se connecte au réseau que si vous le lui demandez : pour synchroniser avec Git, afficher une image du web vers laquelle pointe une note, ou télécharger Pandoc.
- **Pas de mises à jour automatiques.** Les nouvelles versions viennent de la boutique, de Homebrew ou de GitHub, quand vous décidez de les installer.
- **Open source.** Le code est sur [GitHub](https://github.com/alexrett/washi). Si vous ne faites pas confiance à une version compilée, compilez-la vous-même.

## Ce qu'il sait faire {#features}

- Du Markdown qui ressemble au texte final pendant que vous tapez : tableaux, listes de tâches, code coloré, notes de bas de page, liens entre notes. Une touche suffit pour passer en mode source.
- Des formules en LaTeX et des diagrammes Mermaid dessinés directement dans la note.
- L'exportation en PDF, Word, HTML, EPUB et LaTeX.
- Le correcteur orthographique de votre système, dans vos langues.
- Des diapositives simples écrites en Markdown, dans le style de [Marp](https://marp.app/).
- Un assistant qui utilise l'outil d'IA que vous avez déjà, comme Claude Code, Codex, Gemini CLI ou Ollama, directement dans l'app de bureau. Washi n'a pas de service d'IA à lui.
- Peu de distractions : presque tout a un raccourci clavier, il y a un mode concentration et un mode machine à écrire, et la taille du texte change d'une touche.
- Des thèmes clair et sombre, et vos propres thèmes.
- Rien à enregistrer à la main. Commencez à taper et la note est déjà conservée dans l'app jusqu'à ce que vous lui donniez une place sur le disque, comme dans Sublime Text.
- Trois façons d'avoir vos notes sur plusieurs appareils :
  - envoyer une note via n'importe quelle app de votre appareil ;
  - placer le dossier dans iCloud Drive, Dropbox, OneDrive ou tout autre service de synchronisation de dossiers ;
  - synchroniser avec Git. Git est intégré aux apps pour téléphone et tablette. Sur ordinateur, Washi utilise le Git que vous avez déjà, avec un assistant dans l'app.
- En cours : une mise en page pour l'iPhone Duo pliable.

Tout est décrit pas à pas dans la [documentation](/docs/).

## Comment il est fait {#how}

Washi est écrit en Rust et dessine sa propre interface avec [GPUI](https://www.gpui.rs/), le framework derrière l'éditeur [Zed](https://zed.dev/). Il n'y a pas de page web à l'intérieur : il démarre vite et reste léger.

Une seule base de code sert les cinq plateformes. GPUI fonctionne sur Mac, Windows et Linux ; pour l'iPhone, l'iPad et Android, Washi embarque ses propres portages. L'interface est traduite en 34 langues, tout comme ce site.

La première ligne a été écrite le 29 novembre 2026, et la version 1.0 est sortie le jour même. Sa première semaine, Washi a connu 14 versions. L'essentiel du code a été écrit avec un assistant de programmation IA : tout développeur qui se respecte doit écrire un éditeur de texte un jour, et voici le mien.

Chaque version est compilée pour les cinq plateformes sur les machines de build gratuites de GitHub. Cela prend du temps, donc les versions sortiront toutes les deux à quatre semaines.

## Et ensuite {#next}

- Des apps plus légères : les versions contiennent encore beaucoup d'informations de débogage.
- Une ouverture plus rapide des gros fichiers.
- Des finitions sur chaque plateforme. Je teste surtout sur Mac et iPhone ; Windows, Linux et Android fonctionnent, mais demandent plus d'attention.
- Un meilleur confort général, dans les petits détails.
- Davantage de tests automatisés sur chaque plateforme.

## Merci {#thanks}

Washi n'existerait pas sans l'équipe et la communauté de Zed et leur GPUI. Il repose aussi sur [Typst](https://typst.app/) pour le PDF et les diapositives, RaTeX pour les formules, merman pour Mermaid, cosmic-text pour le texte, syntect et tree-sitter pour la coloration du code, libgit2 pour Git sur téléphone, [Pandoc](https://pandoc.org/) pour l'EPUB et le LaTeX, et bien d'autres projets open source.

## Rejoignez-nous {#join}

Si cette façon de faire vous parle, bienvenue. Utilisez Washi, [signalez les problèmes et les idées](https://github.com/alexrett/washi/issues) et proposez des modifications sur [GitHub](https://github.com/alexrett/washi). Écrire devrait être agréable, sur n'importe quel appareil, et gratuit.
