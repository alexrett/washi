---
title: Affichage dans Washi : modes source, concentration, thèmes
description: Mode source, mode concentration, mode machine à écrire, barre latérale, zoom et barre d'état dans Washi, et comment créer un thème de couleurs.
nav: Affichage et thèmes
h1: Affichage et thèmes
lead: Différentes façons de voir une note : mise en forme ou brute, avec tout ce qui l'entoure ou rien du tout, en clair ou en sombre.
---

## La fenêtre {#the-window}

- **Les onglets** en haut : un par note ouverte.
- **La barre latérale** à gauche, avec trois onglets : **Fichiers** (<kbd>cmd-shift-1</kbd>), **Plan** (<kbd>cmd-shift-2</kbd>) et **Rechercher** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> l'affiche ou la masque. Faites glisser son bord pour changer sa largeur.
- **La note** au centre, dans une colonne aussi large que le réglage [Largeur de colonne](/docs/settings/#text).
- **La barre d'état** en bas : si la note est enregistrée, son nombre de mots, de caractères et de phrases, son temps de lecture, et des boutons pour le mode source, le mode machine à écrire, le thème et l'assistant.
- **L'assistant** à droite, quand il est ouvert (<kbd>cmd-shift-a</kbd>).

## Mode source {#source-mode}

<kbd>cmd-/</kbd> affiche la note en Markdown brut, avec chaque `#`, `*` et `|` visible. Appuyez de nouveau pour revenir à la vue mise en forme. La barre d'état indique **source** tant qu'il est actif.

Le mode source vaut pour un seul onglet : les autres notes restent mises en forme. Les raccourcis de mise en forme et le menu Format ne fonctionnent que dans la vue mise en forme.

Les fichiers qui ne sont pas en Markdown, comme le HTML, le JSON ou le code source, s'ouvrent toujours en mode source. Washi ne les réécrit jamais en Markdown.

## Mode machine à écrire {#typewriter-mode}

<kbd>f9</kbd> active et désactive le mode machine à écrire. Il se trouve aussi dans Présentation → Mode machine à écrire, et sur un bouton de la barre d'état.

En mode machine à écrire :

- la ligne que vous tapez reste au milieu de la fenêtre, comme sur une machine à écrire ;
- les onglets, la barre latérale, la barre d'état et l'assistant sont masqués : il ne reste que le texte.

> **Pour tout retrouver, appuyez sur Échap** (ou de nouveau sur F9). Vous pouvez aussi cliquer sur le bouton discret en haut à droite de la fenêtre, ou faire un clic droit sur la page et choisir **Quitter le mode machine à écrire**.

## Mode concentration {#focus-mode}

<kbd>f8</kbd> estompe tous les paragraphes sauf celui que vous écrivez. Appuyez de nouveau pour faire revenir le reste. Il se trouve aussi dans Présentation → Mode concentration.

Le mode concentration et le mode machine à écrire se combinent : activez les deux pour une page avec un seul paragraphe lumineux au milieu, et rien d'autre.

## Zoom {#zoom}

| Action | Raccourci |
|---|---|
| Zoom avant | <kbd>cmd-=</kbd> |
| Zoom arrière | <kbd>cmd--</kbd> |
| Taille réelle | <kbd>cmd-0</kbd> |

Le zoom ne change que la note : les onglets et la barre latérale gardent leur taille. Pour un changement durable, réglez la [Taille du texte](/docs/settings/#text).

## Clair et sombre {#light-and-dark}

<kbd>cmd-shift-l</kbd>, ou le bouton soleil et lune de la barre d'état, bascule entre le thème clair et le thème sombre. Pour suivre le système, ou toujours utiliser l'un des deux, choisissez dans Réglages → Thème.

## Thèmes personnalisés {#custom-themes}

Un thème est un fichier JSON placé dans le dossier `themes` du [dossier de données](/docs/settings/#data-folder). Washi lit ce dossier pendant qu'il tourne : enregistrez-y un fichier et ses thèmes apparaissent dans Réglages → Thème.

Partez de l'exemple du code source, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Un fichier contient un ensemble de thèmes :

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` vaut `light` ou `dark`.
- `colors` accepte des couleurs hexadécimales ; une couleur à huit chiffres comme `#C2410C33` est partiellement transparente.
- Les couleurs que vous omettez prennent les valeurs par défaut du mode.
- Le fichier d'exemple liste tous les noms de couleurs, de `title_bar.background` à `primary.background`.

## Orthographe {#spelling}

Les mots mal orthographiés sont marqués de points rouges. Clic droit sur l'un d'eux pour des suggestions, **Mémoriser l’orthographe** ou **Ignorer l’orthographe**. Pour désactiver la vérification, utilisez Réglages → [Vérifier l’orthographe](/docs/settings/#typing).
