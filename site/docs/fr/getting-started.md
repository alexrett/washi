---
title: Premiers pas avec Washi : installer, ouvrir, écrire
description: Installez Washi sur Mac, Windows ou Linux, ouvrez un dossier de notes Markdown, écrivez votre première note : enregistrement, onglets, ouverture rapide.
nav: Premiers pas
h1: Premiers pas
lead: Installez Washi, ouvrez un dossier de notes et écrivez la première en quelques minutes.
---

## Installation {#install}

| Système | Comment |
|---|---|
| macOS 13 ou ultérieur | Téléchargez le DMG, ou exécutez `brew install --cask alexrett/tap/washi`. Voir [Washi pour Mac](/mac/). |
| Windows 10 ou ultérieur, 64 bits | Installez-le depuis le [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), lancez le programme d'installation, ou la version portable `washi.exe`. Voir [Washi pour Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 ou ultérieur) | Installez le paquet `.deb` ou `.rpm`, ou décompressez l'archive. Voir [Washi pour Linux](/linux/). |
| iPhone et iPad, iOS 17 ou ultérieur | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 ou ultérieur | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi est gratuit sur toutes les plateformes. Sans compte, sans pub, sans pistage.

## Ouvrir vos notes {#open-your-notes}

Washi travaille avec les fichiers déjà présents sur votre disque. Il n'y a pas de bibliothèque dans laquelle importer.

- **Un dossier.** Fichier → Ouvrir un dossier (<kbd>cmd-shift-o</kbd>) affiche le dossier dans la barre latérale. Cliquez sur une note pour l'ouvrir.
- **Un seul fichier.** Fichier → Ouvrir (<kbd>cmd-o</kbd>), ou faites glisser un fichier sur la fenêtre.
- **Un fichier ou un dossier récent.** Fichier → Ouvrir l’élément récent.
- **Depuis un terminal sur Mac.** `open -a Washi notes.md folder/` ouvre les fichiers dans des onglets et le dossier dans la barre latérale.

Pour que Washi ouvre les fichiers `.md` d'un double-clic, cliquez sur **Définir par défaut** dans la barre qui demande « Ouvrir les fichiers Markdown avec Washi par défaut ? », ou passez par Réglages → Fichiers → Fichiers Markdown. **Plus tard** masque définitivement la barre ; le bouton reste dans les réglages.

## Écrire {#write}

Appuyez sur <kbd>cmd-n</kbd> pour ouvrir un nouvel onglet et commencez à taper. Le Markdown se met en forme pendant la saisie :

```markdown
# Liste de courses

- [ ] Pain
- [x] Lait **frais**
```

Ici, `# ` devient un titre, `- [ ] ` une case à cocher et `**frais**` du texte en gras. Le fichier garde le Markdown, donc n'importe quel autre éditeur peut le lire. Voir [Écrire en Markdown](/docs/writing/) pour tout ce que vous pouvez taper.

## Enregistrer {#save}

- <kbd>cmd-s</kbd> enregistre. La première fois, Washi demande un nom et un dossier.
- <kbd>cmd-shift-s</kbd> enregistre une copie sous un autre nom.
- La barre d'état indique **modifié** tant qu'une note a des modifications non enregistrées, et **enregistré** quand elle est sur le disque.

Quitter l'app ne fait pas perdre le texte non enregistré. Les onglets non enregistrés sont conservés et reviennent au lancement suivant, même après un plantage.

À l'enregistrement, Washi ne réécrit que les parties que vous avez modifiées. Les blocs que vous n'avez pas touchés restent identiques, octet pour octet : un fichier écrit dans un autre éditeur garde donc son style.

Si une note change sur le disque alors qu'elle a des modifications non enregistrées dans Washi, une barre demande quelle version garder : **Charger depuis le disque** ou **Garder ma version**.

## Retrouver une note {#find-a-note}

- **Ouverture rapide** (<kbd>cmd-p</kbd>) : tapez une partie du nom de la note et appuyez sur <kbd>enter</kbd>.
- **Rechercher dans le dossier** (<kbd>cmd-shift-f</kbd>) : cherche du texte dans toutes les notes du dossier ouvert dans la barre latérale.
- **Rechercher dans la note** (<kbd>cmd-f</kbd>) : surligne chaque occurrence pendant la saisie.

## Onglets {#tabs}

- Chaque note s'ouvre dans son propre onglet. <kbd>cmd-w</kbd> le ferme.
- <kbd>ctrl-tab</kbd> et <kbd>ctrl-shift-tab</kbd>, ou <kbd>cmd-shift-]</kbd> et <kbd>cmd-shift-[</kbd>, passent d'un onglet à l'autre.
- Cliquez sur un onglet avec le bouton droit, ou utilisez le menu Fenêtre, pour fermer les autres onglets, les onglets à droite ou à gauche, ou tous les onglets.

## Et ensuite {#next}

- [Raccourcis clavier](/docs/shortcuts/)
- [Réglages](/docs/settings/)
- [Questions et réponses](/docs/faq/)
