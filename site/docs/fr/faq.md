---
title: Washi en questions et réponses : solutions et astuces
description: Réponses rapides sur Washi : quitter le mode machine à écrire ou concentration, retrouver la barre latérale, voir le Markdown brut, synchroniser, exporter.
nav: Questions et réponses
h1: Questions et réponses
lead: De courtes réponses aux questions les plus fréquentes. Les raccourcis s'affichent pour votre système.
faq: true
---

## Quelque chose a disparu {#something-disappeared}

### Les onglets, la barre latérale et la barre d'état ont disparu. Comment les retrouver ? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Vous êtes en mode machine à écrire. Appuyez sur <kbd>escape</kbd> ou <kbd>f9</kbd> pour le quitter, ou cliquez sur le bouton discret en haut à droite de la fenêtre. Voir [Mode machine à écrire](/docs/views/#typewriter-mode).

### Tout est estompé sauf un paragraphe. Comment annuler cela ? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

C'est le mode concentration. Appuyez sur <kbd>f8</kbd>, ou choisissez Présentation → Mode concentration.

### La barre latérale a disparu. Comment l'afficher de nouveau ? {#the-sidebar-is-gone-how-do-i-show-it-again}

Appuyez sur <kbd>cmd-\</kbd>, ou choisissez Présentation → Afficher ou masquer la barre latérale. Si les onglets ont aussi disparu, appuyez d'abord sur <kbd>escape</kbd>.

### Je vois `#`, `**` et `|` au lieu de la mise en forme. Comment revenir en arrière ? {#i-see-and-instead-of-formatting-how-do-i-go-back}

La note est en mode source. Appuyez sur <kbd>cmd-/</kbd> pour la revoir mise en forme. Les fichiers qui ne sont pas en Markdown, comme `.txt`, `.json` ou `.html`, s'ouvrent toujours en mode source.

### Le texte est soudain devenu très grand ou très petit. {#the-text-suddenly-got-very-big-or-very-small}

Appuyez sur <kbd>cmd-0</kbd> pour revenir à la taille réelle. Pour changer la taille durablement, utilisez Réglages → Taille du texte.

### Le panneau de l'assistant me gêne. {#the-assistant-panel-is-in-the-way}

Appuyez sur <kbd>cmd-shift-a</kbd> pour le masquer.

## Écriture {#writing}

### J'ai tapé `**` ou `#` et je veux le garder comme texte, pas comme mise en forme. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Appuyez sur <kbd>cmd-z</kbd> juste après la mise en forme : une seule annulation rétablit exactement ce que vous avez tapé.

### Comment sortir d'un bloc de code ? {#how-do-i-get-out-of-a-code-block}

Appuyez sur <kbd>enter</kbd> sur la dernière ligne vide du bloc, ou sur la flèche vers le bas à la fin de la note.

### Comment sortir d'un tableau ? {#how-do-i-get-out-of-a-table}

Appuyez sur <kbd>cmd-enter</kbd>. Le curseur passe à la ligne qui suit le tableau.

### Comment terminer une liste ? {#how-do-i-end-a-list}

Appuyez sur <kbd>enter</kbd> sur un élément vide.

### Comment aller à la ligne sans créer de nouveau paragraphe ? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Appuyez sur <kbd>shift-enter</kbd>.

### Comment retransformer un titre en texte normal ? {#how-do-i-turn-a-heading-back-into-normal-text}

Appuyez sur <kbd>cmd-alt-0</kbd>, ou choisissez Format → Paragraphe.

### Les tirets et les guillemets changent pendant la saisie. Comment l'empêcher ? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Désactivez Réglages → **Ponctuation intelligente**. Pour la garder mais changer les guillemets, utilisez Réglages → **Guillemets**. Juste après une transformation, <kbd>cmd-z</kbd> l'annule à cet endroit.

### Une parenthèse que je tape en ajoute une seconde. Comment l'empêcher ? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Désactivez Réglages → **Fermer les parenthèses et les guillemets**.

### `H~2~O` s'affiche barré ou en texte brut. Comment obtenir un indice ? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Activez Réglages → **Indice ~x~**. Il est désactivé au départ, car GitHub lit un `~` isolé comme du barré.

### Comment coller sans mise en forme ? {#how-do-i-paste-without-formatting}

Appuyez sur <kbd>cmd-shift-v</kbd>.

### Des mots sont soulignés en rouge. Comment désactiver la vérification orthographique ? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Désactivez Réglages → **Vérifier l’orthographe**. Pour accepter un mot, cliquez dessus avec le bouton droit et choisissez **Mémoriser l’orthographe**.

### La vérification orthographique ne fonctionne pas sous Linux. {#spell-checking-doesnt-work-on-linux}

Washi utilise les dictionnaires Hunspell du système. Installez ceux de vos langues, par exemple `sudo apt install hunspell-en-us hunspell-ru`, puis redémarrez Washi.

## Fichiers {#files}

### Où mes notes sont-elles enregistrées ? {#where-are-my-notes-saved}

Là où vous les enregistrez : Washi travaille avec des fichiers `.md` ordinaires, dans vos propres dossiers. Une nouvelle note demande un emplacement la première fois que vous appuyez sur <kbd>cmd-s</kbd>. Les notes ne sont jamais conservées dans une base de données cachée.

### J'ai quitté sans enregistrer. Mon texte est-il perdu ? {#i-quit-without-saving-is-my-text-lost}

Non. Les onglets non enregistrés sont conservés et reviennent au prochain démarrage de Washi, même après un plantage.

### Une note a changé sur le disque pendant que je l'avais ouverte. Que faire ? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Si vous n'avez pas de modifications non enregistrées, Washi charge la nouvelle version tout seul. Sinon, une barre vous demande de choisir : **Charger depuis le disque** prend le fichier du disque, **Garder ma version** conserve vos modifications.

### Comment faire ouvrir les fichiers Markdown par Washi d'un double-clic ? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Cliquez sur **Définir par défaut** dans la barre qui le propose, ou allez dans Réglages → Fichiers → Fichiers Markdown.

### Où vont les images que je dépose dans une note ? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Dans un dossier `assets` à côté de la note, avec un lien dans la note. Votre note et ses images restent ensemble.

### Comment retrouver une note quand je ne sais plus où elle est ? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Ouvrez son dossier dans la barre latérale, puis appuyez sur <kbd>cmd-p</kbd> pour la trouver par son nom, ou sur <kbd>cmd-shift-f</kbd> pour chercher dans le texte de toutes les notes.

### Où sont stockés les réglages et les raccourcis ? {#where-are-the-settings-and-shortcuts-stored}

Dans le dossier de données : `~/Library/Application Support/dev.malikov.washi` sur Mac, `%APPDATA%\dev.malikov.washi` sous Windows et `~/.local/share/dev.malikov.washi` sous Linux. Voir [Dossier de données](/docs/settings/#data-folder).

### Comment réinitialiser tous les réglages ? {#how-do-i-reset-all-settings}

Quittez Washi, supprimez `settings.json` du dossier de données et relancez Washi. Pour ne réinitialiser que les raccourcis, utilisez **Tout réinitialiser** sur la page Raccourcis des réglages.

## Raccourcis {#shortcuts}

### Comment modifier un raccourci ? {#how-do-i-change-a-shortcut}

Réglages → Raccourcis, trouvez la commande, cliquez sur **Modifier** et appuyez sur les nouvelles touches. Voir [Modifier un raccourci](/docs/shortcuts/#change-a-shortcut).

### Un raccourci ne fonctionne pas. {#a-shortcut-doesnt-work}

Une autre app l'intercepte peut-être, ou une commande de Washi utilise les mêmes touches : Réglages → Raccourcis affiche « Également utilisé par » pour ces touches. Les raccourcis de mise en forme ne fonctionnent pas en mode source ; appuyez sur <kbd>cmd-/</kbd> pour le quitter.

### F8 et F9 ne fonctionnent pas sur mon clavier. {#f8-and-f9-dont-work-on-my-keyboard}

Sur beaucoup d'ordinateurs portables, les touches F règlent la luminosité et le volume. Maintenez Fn en appuyant dessus, ou attribuez d'autres touches aux commandes Mode machine à écrire et Mode concentration dans Réglages → Raccourcis. Pour quitter le mode machine à écrire, <kbd>escape</kbd> fonctionne aussi.

## Synchronisation et Git {#sync-and-git}

### Comment utiliser les mêmes notes sur mon ordinateur et mon téléphone ? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Gardez-les dans un dépôt Git et utilisez la [synchronisation Git](/docs/git/), ou, entre appareils Apple, dans iCloud Drive.

### « Git n’est pas installé ». Que faire ? {#git-isnt-installed-what-do-i-do}

Installez Git : sur Mac, exécutez `xcode-select --install` dans Terminal ; sous Windows, installez Git for Windows ; sous Linux, installez le paquet `git`.

### « Git n’a pas pu se connecter au dépôt distant ». Que faire ? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git n'a pas encore accès au dépôt sur cet ordinateur. Connectez-vous une fois dans un terminal, par exemple avec `gh auth login` et `gh auth setup-git`, ou configurez une clé SSH. Voir [Connexion](/docs/git/#signing-in).

### Le pull s'est arrêté sur des conflits. {#pull-stopped-with-conflicts}

Ouvrez les notes marquées `!`, gardez le texte voulu entre les lignes `<<<<<<<` et `>>>>>>>`, supprimez les lignes de marqueurs, enregistrez et appuyez sur **Continuer**. **Abandonner** annule le pull.

### Mon téléphone a créé un fichier nommé « (conflict …) ». {#my-phone-made-a-file-called-conflict}

La note a changé sur deux appareils avant leur synchronisation. Votre version est restée en place et l'autre a été enregistrée à côté. Comparez-les, gardez ce que vous voulez et supprimez la copie.

## Exportation et diapositives {#export-and-slides}

### L'exportation en EPUB demande de télécharger quelque chose. {#export-to-epub-asks-to-download-something}

Les formats EPUB, LaTeX, OpenDocument et RTF nécessitent Pandoc, un convertisseur gratuit d'environ 40 Mo. Washi le télécharge une fois et le conserve. Le PDF, Word et le HTML n'en ont pas besoin.

### Comment imprimer ? {#how-do-i-print}

Fichier → Imprimer. Sous Windows et Linux, la note s'ouvre en PDF dans le lecteur du système, et vous imprimez depuis celui-ci.

### Comment transformer une note en diapositives ? {#how-do-i-turn-a-note-into-slides}

Présentation → Lancer le diaporama (<kbd>cmd-alt-p</kbd>). Les lignes `---` séparent les diapositives ; sans elles, chaque titre `#` et `##` en commence une. Voir [Diapositives](/docs/slides/).

### Comment voir mes notes de l'orateur pendant un diaporama ? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Appuyez sur <kbd>n</kbd>. Les notes de l'orateur sont des commentaires HTML sur une diapositive : `<!-- like this -->`.

## Assistant {#assistant}

### L'assistant indique qu'aucun assistant n'a été trouvé. {#the-assistant-says-no-assistant-was-found}

Installez Claude Code, Codex, Gemini CLI ou Ollama et connectez-vous-y, puis rouvrez Washi. Voir [Assistant](/docs/assistant/).

### Washi envoie-t-il mes notes quelque part ? {#does-washi-send-my-notes-anywhere}

Seulement si vous utilisez l'assistant, et alors uniquement à l'outil d'IA choisi, avec votre propre compte. Avec Ollama, rien ne quitte l'ordinateur. Washi lui-même n'a ni serveurs, ni comptes, ni pistage.

### Le bouton Remplacer de l'assistant ne fonctionne pas. {#the-assistants-replace-button-doesnt-work}

Le texte a changé pendant que l'assistant travaillait, ou la note est en mode source. Appuyez sur <kbd>cmd-/</kbd> pour quitter le mode source, ou copiez la réponse et collez-la vous-même.
