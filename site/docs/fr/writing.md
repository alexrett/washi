---
title: Écrire en Markdown dans Washi : la syntaxe par l'exemple
description: Quoi taper dans Washi pour les titres, listes, tâches, tableaux, code, formules, diagrammes, liens, liens wiki, images, notes de bas de page et alertes.
nav: Écrire en Markdown
h1: Écrire en Markdown
lead: Tapez du Markdown, Washi le met en forme au fur et à mesure. Le fichier garde le Markdown, donc toutes les autres apps peuvent le lire.
---

## Comment ça marche {#how-it-works}

Washi n'a pas d'aperçu séparé. Quand vous tapez `## ` en début de ligne, la ligne devient aussitôt un titre. Quand vous fermez `**bold**`, les astérisques disparaissent et le mot passe en gras. Un seul <kbd>cmd-z</kbd> rétablit le texte brut si vous vouliez garder les astérisques.

Vous pouvez aussi mettre en forme avec les raccourcis et le menu Format, sans taper de Markdown. Pour voir et modifier le Markdown brut, appuyez sur <kbd>cmd-/</kbd> pour passer en [mode source](/docs/views/#source-mode).

## Texte {#text}

| Vous tapez | Vous obtenez | Ou appuyez sur |
|---|---|---|
| `**bold**` | **gras** | <kbd>cmd-b</kbd> |
| `*italic*` | *italique* | <kbd>cmd-i</kbd> |
| `~~struck~~` | barré | <kbd>cmd-shift-x</kbd> |
| un accent grave de chaque côté | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | surligné | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (exposant) | |
| `H~2~O` | H₂O (indice, s'il est activé dans les réglages) | |
| `[Washi](https://washi.malikov.tech)` | un lien | <kbd>cmd-k</kbd> |

Si du texte est sélectionné, taper `*`, `` ` `` ou `~` entoure la sélection de ce signe. Les parenthèses et les guillemets entourent aussi la sélection.

<kbd>shift-enter</kbd> commence une nouvelle ligne dans le même paragraphe.

## Titres {#headings}

Tapez un à six `#` suivis d'une espace en début de ligne :

```markdown
# Titre 1
## Titre 2
### Titre 3
```

Ou appuyez sur <kbd>cmd-1</kbd> à <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> retransforme un titre en texte normal. Les titres apparaissent dans le Plan de la barre latérale (<kbd>cmd-shift-2</kbd>) ; cliquez sur l'un d'eux pour y aller.

## Listes et tâches {#lists-and-tasks}

| Vous tapez en début de ligne | Vous obtenez |
|---|---|
| `- ` ou `* ` ou `+ ` | une liste à puces |
| `1. ` | une liste numérotée |
| `[ ] ` ou `- [ ] ` | une tâche non cochée |
| `[x] ` | une tâche cochée |
| `> ` | une citation |
| `---` puis <kbd>enter</kbd> | une ligne horizontale |

- <kbd>tab</kbd> indente un élément de liste, <kbd>shift-tab</kbd> le désindente.
- <kbd>enter</kbd> sur un élément vide termine la liste.
- Cliquez sur une case pour la cocher.
- Raccourcis du menu Format : liste à puces <kbd>cmd-alt-u</kbd>, liste numérotée <kbd>cmd-alt-o</kbd>, liste de tâches <kbd>cmd-alt-x</kbd>, citation <kbd>cmd-alt-q</kbd>.

## Alertes {#alerts}

Les alertes à la GitHub sont des citations avec une étiquette sur la première ligne :

```markdown
> [!TIP]
> Appuyez sur Échap pour quitter le mode machine à écrire.
```

Les étiquettes sont `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` et `[!CAUTION]`. Chacune s'affiche dans sa propre couleur.

## Tableaux {#tables}

Tapez une ligne d'en-tête et appuyez sur <kbd>enter</kbd> :

```markdown
| Nom | Prix |
```

Washi crée un tableau avec cet en-tête et une ligne vide. Vous pouvez aussi en insérer un avec <kbd>cmd-alt-t</kbd>. Ensuite :

- <kbd>tab</kbd> et <kbd>shift-tab</kbd> passent d'une cellule à l'autre. <kbd>tab</kbd> dans la dernière cellule ajoute une ligne.
- <kbd>cmd-alt-up</kbd> et <kbd>cmd-alt-down</kbd> insèrent une ligne au-dessus ou en dessous.
- <kbd>cmd-alt-left</kbd> et <kbd>cmd-alt-right</kbd> insèrent une colonne à gauche ou à droite.
- <kbd>cmd-alt-backspace</kbd> supprime la ligne ou la colonne.
- La poignée à côté d'une ligne ou au-dessus d'une colonne ouvre un menu : insérer, supprimer et alignement de la colonne.
- <kbd>cmd-enter</kbd> quitte le tableau pour la ligne qui le suit.

Les cellules copiées depuis Excel, Numbers ou Google Sheets se collent sous forme de tableau.

## Code {#code}

Tapez trois accents graves et le langage, puis <kbd>enter</kbd> :

````markdown
```python
print("hello")
```
````

Ou appuyez sur <kbd>cmd-alt-c</kbd>. Le code est coloré selon son langage. Quand le curseur est dans un bloc de code, un bouton de langage apparaît dans son coin. Les numéros de ligne s'activent dans les [Réglages](/docs/settings/#typing).

Pour sortir d'un bloc de code, appuyez sur <kbd>enter</kbd> sur sa dernière ligne vide, ou sur la flèche vers le bas à la fin d'une note.

## Formules {#math}

Les formules utilisent la syntaxe LaTeX et sont dessinées par KaTeX :

```markdown
En ligne : $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> insère un bloc mathématique. La chimie fonctionne avec `\ce{…}`, par exemple `$\ce{H2O}$`.

## Diagrammes {#diagrams}

Les blocs de code Mermaid s'affichent sous forme de diagrammes :

````markdown
```mermaid
graph LR
  Idea --> Draft --> Done
```
````

Organigrammes, diagrammes de séquence, diagrammes de Gantt, camemberts et les autres types Mermaid fonctionnent.

## Liens {#links}

- Sélectionnez du texte et appuyez sur <kbd>cmd-k</kbd> pour ajouter un lien. Quand le curseur est dans un lien, un petit panneau affiche son adresse ; <kbd>cmd-k</kbd> l'ouvre pour le modifier.
- <kbd>cmd|ctrl</kbd>-clic sur un lien, ou placez le curseur dedans et appuyez sur <kbd>cmd-enter</kbd>, pour le suivre.
- Les liens vers d'autres notes sont relatifs à la note : `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` ouvre la note à ce titre. `[Ideas](ideas)` trouve `ideas.md`.
- `[Up](#top)` saute à un titre de la même note.
- Les liens vers d'autres fichiers les ouvrent dans leurs propres apps.

### Liens wiki {#wiki-links}

Écrivez le nom d'une note entre doubles crochets pour la lier depuis n'importe où dans le dossier :

```markdown
Voir [[Plan]], [[Plan#Étape 2]] ou [[Plan|le plan]].
```

Taper `[[` affiche la liste des notes du dossier. Si aucune note ne porte ce nom, suivre le lien la crée. À l'exportation, les liens wiki deviennent des liens ordinaires.

## Images {#pictures}

```markdown
![Un chat sur le clavier](assets/cat.jpg)
```

- Déposez une image sur une note : elle est copiée dans un dossier `assets` à côté de la note, et liée.
- Ou passez par Format → Image… pour en sélectionner une : elle s'insère à l'emplacement du curseur et est copiée dans `assets` de la même façon.
- Cliquez sur une image pour régler sa taille (Originale, ou de 25 à 100 % de la colonne) et sa description.
- Une image venue du web peut être enregistrée dans `assets` avec **Enregistrer dans assets**, pour que la note fonctionne hors ligne.

## Notes de bas de page et sommaire {#footnotes-and-contents}

```markdown
Washi enregistre de simples fichiers.[^1]

[^1]: Du Markdown, pour être exact.
```

Une ligne contenant `[TOC]` affiche une table des matières construite à partir des titres.

## HTML {#html}

Le HTML utilisé dans les fichiers README s'affiche comme sur GitHub : `<p align="center">`, `<img width="200">`, `<details>` et `<summary>`, `<kbd>`, `<b>`, `<br>`, liens et tableaux. `<video>`, `<audio>` et `<iframe>` s'affichent sous forme de cartes qui s'ouvrent d'un clic. Cliquez sur un bloc HTML pour modifier sa source.

## Aide à la saisie {#typing-help}

Chacune de ces aides peut être désactivée dans les [Réglages](/docs/settings/#typing).

| Fonction | Exemple |
|---|---|
| Fermer les parenthèses et les guillemets | `(` ajoute `)` ; `"` ajoute le guillemet fermant |
| Ponctuation intelligente | `--` devient —, `...` devient …, `"text"` devient “text” |
| Codes courts d’emoji | `:smile:` devient 😄 ; taper `:sm` propose une liste |
| Orthographe | les mots mal orthographiés sont marqués de points rouges ; clic droit pour des suggestions |

La ponctuation intelligente ne modifie jamais le texte dans le code.

## Menu contextuel {#right-click-menu}

Faites un clic droit n'importe où dans la page pour accéder aux commandes utiles pendant l'écriture :

- sur un mot mal orthographié, d'abord les suggestions d'orthographe, puis **Mémoriser l’orthographe** et **Ignorer l’orthographe** ;
- Couper, Copier, Coller et Coller comme texte brut ;
- **Format** : gras, italique, barré, surligné, code en ligne et lien ;
- **Style de paragraphe** : texte normal, titres 1 à 6, citation et listes ;
- **Insérer** : tableau, image, bloc de code, bloc mathématique et ligne horizontale ;
- **Tableau**, dans un tableau : ajouter des lignes et des colonnes, ou supprimer la ligne ou la colonne où se trouve le curseur.

Un clic droit ne déplace pas le curseur : la commande s'applique à la sélection, ou insère à l'emplacement du curseur.

## Coller {#pasting}

- Le texte copié depuis Word, Google Docs, Pages ou une page web se colle en Markdown propre.
- <kbd>cmd-shift-v</kbd> colle en texte brut, sans mise en forme.
- Copier depuis Washi donne du texte mis en forme aux autres apps.
