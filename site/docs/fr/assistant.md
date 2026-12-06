---
title: L'assistant de Washi : votre propre outil d'IA
description: Utilisez Claude Code, Codex, Gemini CLI ou Ollama dans Washi pour améliorer, raccourcir, traduire ou résumer une note. Washi n'a pas de service d'IA à lui.
nav: Assistant IA
h1: L'assistant IA
lead: Posez des questions sur une note, ou laissez un outil d'IA l'améliorer, la raccourcir ou la traduire. Washi utilise un outil que vous avez déjà ; il n'a pas de service d'IA à lui.
---

L'assistant se trouve dans l'app de bureau sur Mac, Windows et Linux.

## Ce qu'il vous faut {#what-you-need}

L'un de ces outils en ligne de commande, installé sur l'ordinateur et connecté à votre compte :

| Outil | Où l'obtenir |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), qui fait tourner les modèles sur votre propre ordinateur, hors ligne |

Washi trouve l'outil tout seul. S'il n'en trouve aucun, l'assistant le signale ; installez-en un et rouvrez Washi. S'il y en a plusieurs, choisissez dans Réglages → Assistant, ou avec **Choisir l’assistant…** dans le menu de l'assistant.

Votre texte n'est envoyé qu'à l'outil choisi, avec votre propre compte. Avec Ollama, il ne quitte pas l'ordinateur.

## L'ouvrir {#open-it}

<kbd>cmd-shift-a</kbd>, Présentation → Assistant, ou le bouton à étincelles de la barre d'état. Il s'ouvre à côté de la note.

## Poser une question {#ask}

Tapez une question sur la note et appuyez sur <kbd>enter</kbd>, par exemple :

- « Quelles sont les questions encore ouvertes dans ce plan ? »
- « Propose trois titres pour cet article. »
- « Le ton du deuxième paragraphe est-il trop dur ? »

**Arrêter** interrompt une réponse. **Effacer la conversation** repart de zéro.

## Actions {#actions}

Sélectionnez du texte pour ne travailler que sur cette partie ; sans sélection, une action porte sur toute la note.

| Action | Effet |
|---|---|
| Améliorer | Une formulation plus claire et plus fluide, avec le même sens |
| Corriger la grammaire | Orthographe, grammaire et ponctuation uniquement |
| Simplifier | Des mots et des phrases plus courts |
| Plus court | Les mêmes idées en moins de mots |
| Plus long | Plus de détails et d'exemples |
| Plus formel | Un ton professionnel |
| Plus amical | Un ton plus chaleureux et décontracté |
| Nettoyer la mise en forme | Des titres, listes et espacements cohérents dans le Markdown |
| Résumer | Un court résumé |
| Continuer l’écriture | Poursuit là où le texte s'arrête |
| Traduire… | Dans la langue que vous choisissez |
| En diapositives | Transforme le texte en [présentation](/docs/slides/) |

## Utiliser la réponse {#use-the-answer}

Sous chaque réponse figurent les boutons qui s'y appliquent :

- **Remplacer** met le résultat d'une action à la place de la sélection ou de la note.
- **Insérer après** l'ajoute après le texte, pour **Continuer l’écriture**.
- **Ouvrir dans un nouvel onglet** le place dans une nouvelle note, comme le fait **En diapositives** avec sa présentation.
- **Insérer** place la réponse à une question au curseur, ou à la place de la sélection.
- **Copier** la copie.

Un seul <kbd>cmd-z</kbd> annule ce que l'assistant a modifié. Les modifications fonctionnent dans la vue mise en forme, pas en mode source.

Si vous avez modifié le texte pendant que l'assistant travaillait, Washi ne le remplace pas ; copiez plutôt la réponse.

## Choisir un modèle {#choose-a-model}

Réglages → Assistant → **Modèle pour …** accepte un nom de modèle pour chaque outil, par exemple `sonnet` pour Claude Code ou `llama3.2` pour Ollama. Laissez vide pour utiliser le modèle par défaut de l'outil.
