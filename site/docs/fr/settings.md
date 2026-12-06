---
title: Réglages de Washi : chaque option expliquée par l'exemple
description: Tous les réglages de Washi, leur valeur par défaut et leur effet : thème, polices, taille du texte, aide à la saisie, guillemets, diapositives, assistant.
nav: Réglages
h1: Réglages
lead: Chaque option des réglages de Washi, sa valeur de départ et ce qu'elle change.
---

Ouvrez les réglages avec <kbd>cmd-,</kbd>, ou depuis le menu Washi sur Mac et le menu ☰ sous Windows et Linux. Les changements s'appliquent aussitôt ; il n'y a pas de bouton Enregistrer. Les réglages comptent deux pages : **Général**, décrite ici, et **Raccourcis**, décrite dans [Raccourcis clavier](/docs/shortcuts/#change-a-shortcut).

## Apparence {#appearance}

| Réglage | Par défaut | Effet |
|---|---|---|
| Thème | Système | **Système** suit le mode clair ou sombre de votre ordinateur. **Clair** et **Sombre** en imposent un. Les thèmes personnalisés du dossier des thèmes apparaissent aussi ici. |
| Langue | Système | La langue des menus et des messages. Washi parle 34 langues. |

<kbd>cmd-shift-l</kbd> bascule à tout moment entre clair et sombre. Pour créer votre propre thème, voir [Thèmes personnalisés](/docs/views/#custom-themes).

## Texte {#text}

| Réglage | Par défaut | Effet |
|---|---|---|
| Police du texte | Système | La police du texte de la note. N'importe quelle police installée sur l'ordinateur. |
| Police du code | Système à chasse fixe | La police des blocs de code, du code en ligne et du mode source. |
| Taille du texte | 16 | La taille du texte en points à 100 % de zoom, de 10 à 32. |
| Largeur de colonne | 48 | La largeur de la colonne de texte en em, de 30 à 120. Un em contient environ deux caractères : 48 donne donc environ 96 caractères par ligne. |

Exemple : avec une taille du texte de 18 et une largeur de colonne de 40, le texte est plus grand et les lignes plus courtes, ce qui se lit mieux sur un grand écran. Le zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) change la taille de la note pour le moment, sans modifier ces réglages.

## Saisie {#typing}

| Réglage | Par défaut | Effet | Exemple |
|---|---|---|---|
| Numéros de ligne dans les blocs de code | Désactivé | Numérote les lignes de chaque bloc de code. | |
| Exposant ^x^ | Activé | Le texte entre accents circonflexes s'affiche surélevé. À l'export, il devient `<sup>`. | `x^2^` → x² |
| Indice ~x~ | Désactivé | Le texte entre tildes simples s'affiche abaissé. Désactivé au départ, car GitHub lit un `~` isolé comme du barré. | `H~2~O` → H₂O |
| Fermer les parenthèses et les guillemets | Activé | Taper une parenthèse ou un guillemet ouvrant ajoute le fermant. Si du texte est sélectionné, il est entouré, et `*`, `` ` `` et `~` le mettent en forme. | `(` → `()` |
| Ponctuation intelligente | Activé | Remplace les signes de machine à écrire par des signes typographiques. Jamais dans le code. | `--` → —, `...` → …, `it's` → it’s |
| Guillemets | Selon la langue | Les guillemets que tape la ponctuation intelligente. | voir ci-dessous |
| Codes courts d’emoji | Activé | Remplace un code entre deux-points par un emoji, et propose une liste pendant la saisie. | `:tada:` → 🎉 |
| Vérifier l’orthographe | Activé | Souligne les mots mal orthographiés de points rouges. Clic droit sur l'un d'eux pour des suggestions, **Mémoriser l’orthographe** ou **Ignorer l’orthographe**. | |

### Guillemets {#quotes}

| Choix | Taper `"quote"` donne |
|---|---|
| Selon la langue | les guillemets de la langue de Washi, d'après la liste ci-dessous |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Droits | "quote", sans changement |

**Selon la langue** suit la langue des menus de Washi (Réglages → Langue), et non la langue de la note. Le russe, l'ukrainien, le français, l'espagnol, l'italien, le portugais, le catalan, le grec, le norvégien, l'arabe, le persan et le vietnamien utilisent « ». L'allemand, le tchèque, le slovaque, le polonais, le roumain, le croate, le hongrois, le danois, le bulgare et le lituanien utilisent „ “. Toutes les autres langues utilisent “ ”.

### Dictionnaires orthographiques {#spelling-dictionaries}

- **macOS** utilise les dictionnaires du Mac. Les mots que vous mémorisez sont partagés avec les autres apps Mac.
- **Windows** utilise les correcteurs orthographiques de Windows, pour les langues ajoutées dans les Paramètres de Windows.
- **Linux** utilise les dictionnaires Hunspell de `/usr/share/hunspell` et des dossiers similaires. Installez ceux de vos langues, par exemple `sudo apt install hunspell-de-de` ou `sudo dnf install hunspell-de`.

Chaque système d'écriture est vérifié dans sa propre langue : le russe et l'anglais d'une même note sont donc tous deux vérifiés.

## Diapositives {#slides}

Valeurs par défaut de chaque diaporama. Les réglages propres à une présentation, dans son front matter, l'emportent. Voir [Diapositives](/docs/slides/).

| Réglage | Par défaut | Effet |
|---|---|---|
| Thème | Classique | **Classique**, **Chaleureux (Gaia)** ou **Centré (Uncover)** : les trois thèmes de Marp. |
| Diapositives sombres | Désactivé | Texte clair sur diapositives sombres. Une diapositive avec la classe `invert` devient alors claire. |
| Format | 16:9 | 16:9 ou 4:3. |
| Police des diapositives | Comme le texte | Une police réservée aux diapositives. |
| Numéros de diapositive | Activé | Des numéros dans le coin de chaque diapositive. |
| En-tête | vide | Texte en haut de chaque diapositive. `{title}` est remplacé par le nom de la note. |
| Pied de page | vide | Texte en bas de chaque diapositive, avec `{title}` comme dans l'en-tête. |

Exemple : le pied de page `{title} · ACME` sur une note nommée `Q4 review.md` affiche « Q4 review · ACME » sur chaque diapositive.

## Assistant {#assistant}

| Réglage | Par défaut | Effet |
|---|---|---|
| Assistant | Automatique | L'outil d'IA à utiliser : Claude Code, Codex, Gemini CLI ou Ollama. **Automatique** prend le premier trouvé sur l'ordinateur. |
| Modèle pour … | vide | Un nom de modèle pour cet outil. Vide, c'est le modèle par défaut de l'outil qui est utilisé. |

Votre texte n'est envoyé qu'à l'outil que vous choisissez. Voir [Assistant](/docs/assistant/).

## Fichiers {#files}

| Réglage | Effet |
|---|---|
| Fichiers Markdown | Indique si Washi ouvre les fichiers `.md` d'un double-clic, avec un bouton pour en faire l'app par défaut. Affiché sur les systèmes où Washi peut le vérifier. |
| Pandoc | Indique si Pandoc est installé, avec un bouton pour le télécharger. Pandoc n'est nécessaire que pour exporter en EPUB, LaTeX, OpenDocument et RTF. |

## Dossier de données {#data-folder}

Les réglages, les raccourcis, les thèmes personnalisés et les onglets non enregistrés sont conservés dans un même dossier :

| Système | Dossier |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

On y trouve :

- `settings.json` : les réglages de cette page.
- `keymap.json` : vos propres raccourcis. Voir [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/` : les thèmes personnalisés.

Pour repartir des réglages par défaut, quittez Washi et supprimez `settings.json`. Si le fichier est illisible, Washi démarre avec les valeurs par défaut et conserve le fichier endommagé sous le nom `settings.json.bad`.

### settings.json {#settingsjson}

Le fichier peut être modifié à la main quand Washi est fermé. Toutes les clés sont facultatives :

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme` : `"system"`, `"light"`, `"dark"` ou le nom d'un thème personnalisé.
- `quotes` : `"auto"`, `"curly"`, `"guillemets"`, `"low"` ou `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider` : `null` signifie le choix du système ou Automatique.
- `offer_default_app` : `false` masque la barre qui propose d'ouvrir les fichiers Markdown avec Washi.

### Réglages séparés pour les tests {#separate-settings-for-testing}

Donnez à la variable d'environnement `WASHI_SESSION_DIR` un autre dossier pour lancer Washi avec ses propres réglages et onglets non enregistrés, par exemple pour essayer une nouvelle version sans toucher aux vôtres :

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
