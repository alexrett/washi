---
title: Créer des diapositives en Markdown avec Washi
description: Présentez une note Washi en diaporama : sauts de diapositive, mises en page, thèmes, images, colonnes et notes de l'orateur en syntaxe Marp, export PDF.
nav: Diapositives
h1: Diapositives
lead: N'importe quelle note peut être présentée en diaporama. Écrivez-la en Markdown, appuyez sur une touche, et présentez.
---

## Présenter une note en diapositives {#play-a-note-as-slides}

Présentation → Lancer le diaporama (<kbd>cmd-alt-p</kbd>). Pendant le diaporama :

| Touches | Action |
|---|---|
| <kbd>right</kbd> ou <kbd>space</kbd> | Diapositive suivante |
| <kbd>left</kbd> | Diapositive précédente |
| <kbd>n</kbd> | Afficher ou masquer les notes de l'orateur |
| <kbd>escape</kbd> | Terminer le diaporama |

Fichier → Exporter → Diapositives (PDF) enregistre la présentation en PDF, une diapositive par page.

## Où commencent les diapositives {#where-slides-start}

- `---` seul sur une ligne commence une nouvelle diapositive.
- Une note sans aucun `---` reçoit une diapositive par titre `#` et `##` : une note ordinaire se présente donc telle quelle.
- Le texte qui ne tient pas sur une diapositive est réduit.

```markdown
# Bilan du T4

Ventes et projets

---

## Ce qui a bien marché

- Deux nouveaux marchés
- Attrition ramenée à 2 %
```

## Partir d'un modèle {#start-from-a-template}

- Fichier → **Nouvelle présentation** ouvre une présentation qui montre toutes les mises en page. Modifiez le texte et gardez ce qui vous sert.
- Format → **Diapositive** insère une mise en page au curseur : Diapositive de titre, Liste à puces, Deux colonnes, Image à gauche, Image à droite, Section ou Note de l’orateur.
- L'action **En diapositives** de l'[assistant](/docs/assistant/) transforme une note ou une sélection en présentation.

## Directives {#directives}

Les diapositives utilisent la syntaxe de [Marp](https://marp.app). Les réglages de toute la présentation se placent dans le front matter, en haut de la note :

```markdown
---
theme: gaia
paginate: true
footer: Bilan du T4
---
```

| Directive | Valeurs | Effet |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | L'apparence de la présentation |
| `paginate` | `true`, `false` | Numéros de diapositive |
| `size` | `16:9`, `4:3` | Le format des diapositives |
| `header`, `footer` | n'importe quel texte | Texte sur chaque diapositive |
| `headingDivider` | `1` à `6` | Commence une diapositive à chaque titre de ce niveau ou supérieur |
| `backgroundColor`, `color` | une couleur CSS | Couleurs des diapositives et du texte |
| `class` | `lead`, `invert`, `columns` | Une mise en page pour les diapositives |

## Mises en page {#layouts}

Une classe change la mise en page d'une diapositive. Placez-la dans un commentaire HTML sur la diapositive :

```markdown
<!-- _class: lead -->
# Merci !
```

- `lead` centre la diapositive : idéal pour les titres et les sections.
- `invert` inverse clair et sombre.
- `columns` place chaque sous-titre ou bloc dans sa propre colonne.

`<!-- _class: … -->` avec un tiret bas s'applique à cette diapositive seulement. `<!-- class: … -->` sans tiret bas s'applique à cette diapositive et à toutes les suivantes.

## Images {#pictures}

| Vous écrivez | Vous obtenez |
|---|---|
| `![bg](photo.jpg)` | L'image remplit la diapositive derrière le texte |
| `![bg contain](photo.jpg)` | L'image entière tient sur la diapositive |
| `![bg left:40%](photo.jpg)` | L'image occupe les 40 % de gauche, le texte se place à droite |
| `![bg right](photo.jpg)` | L'image sur la moitié droite |
| `![bg vertical](a.jpg)` | Plusieurs arrière-plans empilés de haut en bas au lieu d'être côte à côte |
| `![w:300](chart.png)` | L'image large de 300 pixels |

## Notes de l'orateur {#speaker-notes}

Tout autre commentaire HTML est une note de l'orateur. Elle n'apparaît pas sur la diapositive ; appuyez sur <kbd>n</kbd> pendant le diaporama pour la lire.

```markdown
## Tarifs

- Gratuit sur toutes les plateformes

<!-- Leur rappeler que c'est open source. -->
```

## Valeurs par défaut de toutes les présentations {#defaults-for-every-deck}

Réglages → Diapositives définit le thème, les diapositives sombres, le format, la police, les numéros de diapositive, l'en-tête et le pied de page pour les présentations qui ne les précisent pas. `{title}` dans l'en-tête ou le pied de page est remplacé par le nom de la note. Voir [Réglages](/docs/settings/#slides).
