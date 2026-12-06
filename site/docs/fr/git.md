---
title: Synchroniser ses notes avec Git dans Washi
description: Git dans Washi : commit, pull, push et synchro depuis la barre latérale sur Mac, Windows et Linux, et en HTTPS ou SSH sur iPhone, iPad et Android.
nav: Git et synchronisation
h1: Git et synchronisation
lead: Gardez vos notes dans un dépôt Git : les mêmes notes apparaissent sur chaque ordinateur et chaque téléphone, avec tout l'historique.
---

Washi n'a pas de cloud à lui. Pour avoir les mêmes notes partout, gardez-les dans un dépôt Git, par exemple un dépôt privé sur GitHub, GitLab ou votre propre serveur. Sur iPhone et iPad, iCloud Drive est l'autre option.

## Sur ordinateur {#on-the-computer}

### Ce qu'il vous faut {#what-you-need}

Washi exécute la commande `git` installée sur l'ordinateur : vos propres réglages Git, clés SSH et mots de passe enregistrés s'appliquent donc.

| Système | Installer Git |
|---|---|
| macOS | Exécutez `xcode-select --install` dans Terminal, ou `brew install git` |
| Windows | Installez [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` ou le paquet de votre distribution |

### Configurer un dépôt {#set-up-a-repository}

Si vos notes sont déjà dans un dépôt, passez à l'étape 3.

1. Créez un dépôt privé vide, par exemple sur GitHub : **New repository**, nommez-le `notes`, choisissez **Private**.
2. Clonez-le dans un terminal :
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Dans Washi, Fichier → Ouvrir un dossier (<kbd>cmd-shift-o</kbd>) et choisissez le dossier.

Le bas de l'onglet **Fichiers** de la barre latérale affiche maintenant le panneau Git : la branche, le nombre de fichiers modifiés, une zone pour le message de commit et quatre boutons.

Des notes qui ne sont pas encore dans un dépôt peuvent le devenir avec `git init` dans leur dossier, puis `git remote add origin <address>`.

### Le panneau Git {#the-git-panel}

| Bouton | Effet | Équivalent |
|---|---|---|
| Commit | Enregistre dans l'historique chaque modification du dossier. | `git add -A` et `git commit` |
| Pull | Récupère les commits du serveur, en gardant vos modifications non commitées. | `git pull --rebase --autostash` |
| Push | Envoie vos commits au serveur. | `git push` |
| Synchroniser | Commit, puis Pull, puis Push, en s'arrêtant au premier problème. | les trois |

- **Le message de commit** est facultatif. Sans message, Washi en rédige un à partir des noms de fichiers, comme « Update notes: Plan.md and Ideas.md ».
- <kbd>enter</kbd> dans la zone du message lance le commit.
- **Sans dépôt distant**, Synchroniser ne fait que le commit.
- **Une branche jamais poussée** part vers `origin` (ou l'unique dépôt distant) et est configurée pour le suivre, comme le ferait `git push -u origin <branch>`.

La plupart du temps, **Synchroniser** est le seul bouton utile : écrivez, appuyez sur Synchroniser, et l'autre ordinateur reçoit les notes à sa prochaine synchronisation.

### Lettres des fichiers dans la barre latérale {#file-letters-in-the-sidebar}

| Lettre | Signification |
|---|---|
| M | Modifié depuis le dernier commit |
| A | Ajouté au prochain commit |
| U | Nouveau, pas encore dans Git |
| R | Renommé |
| D | Supprimé |
| ! | En conflit |

Un dossier qui contient des modifications est marqué lui aussi.

### Conflits {#conflicts}

Quand les mêmes lignes ont changé sur deux ordinateurs, Pull ou Synchroniser s'arrête et le signale, par exemple « Rebase interrompu : conflits dans 1 fichiers. Corrigez-les, puis cliquez sur Continuer. » Les fichiers en conflit sont marqués `!`.

1. Ouvrez chaque note marquée. Git y a placé les deux versions, entre des lignes de marqueurs :
  ```text
  <<<<<<< HEAD
  Le texte du serveur
  =======
  Votre texte
  >>>>>>> Votre commit
  ```
2. Modifiez la note pour garder ce que vous voulez, supprimez les lignes de marqueurs et enregistrez.
3. Appuyez sur **Continuer**.

**Abandonner** renonce et remet tout comme avant le Pull.

### Connexion {#signing-in}

Si Washi indique « Git n’a pas pu se connecter au dépôt distant », c'est que Git n'a pas encore accès au dépôt sur cet ordinateur. Configurez-le une fois dans un terminal ; Washi utilise ensuite la même connexion. Au choix :

- **GitHub CLI :** `gh auth login`, puis `gh auth setup-git`.
- **SSH :** créez une clé avec `ssh-keygen -t ed25519`, ajoutez la clé publique à votre compte (sur GitHub : Settings → SSH and GPG keys) et clonez avec l'adresse `git@github.com:you/notes.git`.
- **Un gestionnaire d'identifiants :** Git for Windows et le Trousseau du Mac retiennent le mot de passe ou le jeton après le premier `git pull` dans un terminal.

## Sur iPhone, iPad et Android {#on-iphone-ipad-and-android}

Les apps mobiles n'ont pas besoin que Git soit installé : la synchronisation est intégrée.

### Se connecter avec GitHub {#sign-in-with-github}

1. Ouvrez Réglages → **Emplacement des notes** → **Dépôt Git**.
2. Touchez **Se connecter avec GitHub**, puis **Copier le code et ouvrir GitHub**.
3. Collez le code sur la page GitHub et autorisez l'accès. Washi attend et continue tout seul.
4. Choisissez un dépôt pour les notes, ou touchez **Nouveau dépôt** pour en créer un ; il peut être privé.

Washi clone le dépôt dans un dossier de l'appareil et y conserve vos notes.

### Tout autre serveur Git {#any-other-git-server}

Choisissez **Autre serveur** ou **Configurer manuellement**, puis remplissez :

- **Adresse** : `https://…/notes.git` ou `git@…:you/notes.git`.
- **Branche** : laissez vide pour la branche par défaut du dépôt.
- Pour une adresse HTTPS, **Nom d’utilisateur** et un **Jeton d’accès** : un jeton d'accès personnel avec accès en lecture et en écriture au dépôt. Le jeton est conservé dans le Trousseau sur iPhone et iPad, et chiffré sur Android.
- Pour une adresse SSH, une **Clé SSH** : touchez **Créer une clé**, puis **Copier la clé publique**, et ajoutez-la au serveur. Sur GitHub, c'est dans Settings → SSH and GPG keys, ou dans les deploy keys du dépôt avec accès en écriture. Vous pouvez aussi toucher **Coller la clé privée** pour utiliser une clé existante, avec sa phrase secrète si elle en a une.
- **Nom de l’auteur** et **E-mail de l’auteur** pour vos commits.

Touchez ensuite **Cloner et utiliser**.

### Fonctionnement de la synchro mobile {#how-mobile-sync-works}

- Avec **Synchroniser automatiquement** activé, Washi synchronise à l'ouverture et quand vous quittez une note.
- Le bouton **Synchroniser** des réglages synchronise à tout moment.
- La synchronisation commite vos modifications, récupère celles du serveur et envoie les vôtres.
- Elle ne s'arrête jamais sur un conflit. Quand une note a changé des deux côtés, votre version reste et celle du serveur est enregistrée à côté sous le nom `Plan (conflict 3f2a9c1).md`. Comparez les deux, gardez ce que vous voulez et supprimez la copie.
- Si la clé SSH d'un serveur n'est plus celle qu'il avait, Washi refuse de se connecter et le signale, pour vous protéger d'un faux serveur.

## Sans Git {#without-git}

- **iCloud Drive** (iPhone, iPad et Mac) : sur iOS, choisissez Réglages → Emplacement des notes → **iCloud Drive**. Sur Mac, ouvrez le dossier iCloud Drive dans Washi avec Fichier → Ouvrir un dossier.
- **Tout dossier synchronisé** : les dossiers Dropbox, OneDrive, Google Drive ou Syncthing fonctionnent comme n'importe quel autre dossier de l'ordinateur. Ouvrez-les avec Fichier → Ouvrir un dossier.
