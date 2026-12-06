---
title: Configuració del Washi: totes les opcions amb exemples
description: Cada opció del Washi, el valor per defecte i què canvia: tema, lletra, mida, amplada de columna, escriptura, cometes, diapositives, assistent i fitxers.
nav: Configuració
h1: Configuració
lead: Totes les opcions de la configuració del Washi, el valor que tenen al principi i què canvien.
---

Obre la configuració amb <kbd>cmd-,</kbd>, o des del menú Washi al Mac i des del menú ☰ a Windows i Linux. Els canvis s'apliquen de seguida; no hi ha cap botó per desar. La configuració té dues pàgines: **General**, descrita aquí, i **Dreceres**, descrita a [Dreceres de teclat](/docs/shortcuts/#change-a-shortcut).

## Aparença {#appearance}

| Opció | Per defecte | Què fa |
|---|---|---|
| Tema | Sistema | **Sistema** segueix el mode clar o fosc de l'ordinador. **Clar** i **Fosc** en fixen un. Aquí també apareixen els temes personalitzats de la carpeta de temes. |
| Idioma | Sistema | L'idioma dels menús i els missatges. El Washi parla 34 idiomes. |

<kbd>cmd-shift-l</kbd> canvia entre clar i fosc en qualsevol moment. Per crear el teu propi tema, consulta [Temes personalitzats](/docs/views/#custom-themes).

## Text {#text}

| Opció | Per defecte | Què fa |
|---|---|---|
| Tipus de lletra del text | Sistema | El tipus de lletra del text de la nota. Qualsevol que estigui instal·lat a l'ordinador. |
| Tipus de lletra del codi | Monoespaiat del sistema | El tipus de lletra dels blocs de codi, del codi en línia i del mode de codi font. |
| Mida del text | 16 | La mida del text en punts amb un zoom del 100%, de 10 a 32. |
| Amplada de columna | 48 | L'amplada de la columna de text en em, de 30 a 120. Un em equival a uns dos caràcters, així que amb 48 hi caben uns 96 caràcters per línia. |

Exemple: amb una mida del text de 18 i una amplada de columna de 40, el text és més gran i les línies més curtes, cosa que facilita la lectura en una pantalla gran. El zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) canvia la mida de la nota de moment, sense canviar aquestes opcions.

## Escriptura {#typing}

| Opció | Per defecte | Què fa | Exemple |
|---|---|---|---|
| Números de línia als blocs de codi | Desactivat | Numera les línies de tots els blocs de codi. | |
| Superíndex ^x^ | Activat | El text entre accents circumflexos es mostra elevat. En exportar, s'escriu com a `<sup>`. | `x^2^` → x² |
| Subíndex ~x~ | Desactivat | El text entre titlles simples es mostra rebaixat. Desactivat d'entrada perquè GitHub interpreta una sola `~` com a ratllat. | `H~2~O` → H₂O |
| Tancar parèntesis i cometes | Activat | En escriure un parèntesi o una cometa d'obertura s'hi afegeix el de tancament. Amb text seleccionat, l'envolta, i `*`, `` ` `` i `~` li donen format. | `(` → `()` |
| Puntuació intel·ligent | Activat | Converteix els signes mecanogràfics en tipogràfics. Mai dins del codi. | `--` → —, `...` → …, `it's` → it’s |
| Cometes | Segons l’idioma | Les cometes que escriu la puntuació intel·ligent. | vegeu més avall |
| Codis curts d’emoji | Activat | Converteix un codi entre dos punts en un emoji i, mentre escrius, mostra una llista. | `:tada:` → 🎉 |
| Comprova l’ortografia | Activat | Subratlla les paraules amb errors amb punts vermells. Fes clic amb el botó dret en una per veure suggeriments, **Aprèn l’ortografia** o **Ignora l’ortografia**. | |

### Cometes {#quotes}

| Opció | En escriure `"quote"` s'obté |
|---|---|
| Segons l’idioma | els signes de l'idioma del Washi, segons la llista de sota |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Rectes | "quote", sense canvis |

**Segons l’idioma** segueix l'idioma dels menús del Washi (Configuració → Idioma), no l'idioma de la nota. El rus, l'ucraïnès, el francès, l'espanyol, l'italià, el portuguès, el català, el grec, el noruec, l'àrab, el persa i el vietnamita fan servir « ». L'alemany, el txec, l'eslovac, el polonès, el romanès, el croat, l'hongarès, el danès, el búlgar i el lituà fan servir „ “. La resta d'idiomes fan servir “ ”.

### Diccionaris d'ortografia {#spelling-dictionaries}

- **macOS** fa servir els diccionaris del Mac. Les paraules que aprens es comparteixen amb les altres apps del Mac.
- **Windows** fa servir els correctors ortogràfics de Windows, per als idiomes afegits a la Configuració de Windows.
- **Linux** fa servir diccionaris Hunspell de `/usr/share/hunspell` i carpetes similars. Instal·la els dels teus idiomes, per exemple `sudo apt install hunspell-de-de` o `sudo dnf install hunspell-de`.

Cada sistema d'escriptura es comprova en el seu propi idioma, de manera que si una nota té rus i anglès, es comproven tots dos.

## Diapositives {#slides}

Valors per defecte per a totes les presentacions. La configuració pròpia d'una presentació, a la capçalera de metadades, té prioritat. Consulta [Diapositives](/docs/slides/).

| Opció | Per defecte | Què fa |
|---|---|---|
| Tema | Clàssic | **Clàssic**, **Càlid (Gaia)** o **Centrat (Uncover)**: els tres temes de Marp. |
| Diapositives fosques | Desactivat | Text clar sobre diapositives fosques. Llavors, una diapositiva amb la classe `invert` és clara. |
| Mida | 16:9 | 16:9 o 4:3. |
| Tipus de lletra de les diapositives | Igual que el text | Un tipus de lletra només per a les diapositives. |
| Números de diapositiva | Activat | Números a la cantonada de cada diapositiva. |
| Capçalera | buit | Text a la part superior de cada diapositiva. `{title}` se substitueix pel nom de la nota. |
| Peu de pàgina | buit | Text a la part inferior de cada diapositiva, amb `{title}` com a la capçalera. |

Exemple: el peu de pàgina `{title} · ACME` en una nota anomenada `Q4 review.md` mostra «Q4 review · ACME» a cada diapositiva.

## Assistent {#assistant}

| Opció | Per defecte | Què fa |
|---|---|---|
| Assistent | Automàtic | Quina eina d'IA s'ha de fer servir: Claude Code, Codex, Gemini CLI o Ollama. **Automàtic** agafa la primera que troba a l'ordinador. |
| Model per a … | buit | El nom d'un model per a aquesta eina. Si és buit, es fa servir el model per defecte de l'eina. |

El teu text només va a l'eina que triïs. Consulta [Assistent](/docs/assistant/).

## Arxius {#files}

| Opció | Què fa |
|---|---|
| Fitxers Markdown | Mostra si el Washi obre els fitxers `.md` amb un doble clic, amb un botó per fer-lo l'app per defecte. Apareix als sistemes on el Washi ho pot comprovar. |
| Pandoc | Mostra si Pandoc està instal·lat, amb un botó per baixar-lo. Pandoc només cal per exportar a EPUB, LaTeX, OpenDocument i RTF. |

## Carpeta de dades {#data-folder}

La configuració, les dreceres, els temes personalitzats i les pestanyes sense desar es guarden en una sola carpeta:

| Sistema | Carpeta |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

A dins hi ha:

- `settings.json`: les opcions d'aquesta pàgina.
- `keymap.json`: les teves dreceres. Consulta [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: els temes personalitzats.

Per tornar a començar amb la configuració per defecte, surt del Washi i elimina `settings.json`. Si el fitxer no es pot llegir, el Washi s'inicia amb els valors per defecte i conserva el fitxer malmès com a `settings.json.bad`.

### settings.json {#settingsjson}

El fitxer es pot editar a mà mentre el Washi està tancat. Totes les claus són opcionals:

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

- `theme`: `"system"`, `"light"`, `"dark"` o el nom d'un tema personalitzat.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` o `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` vol dir l'opció del sistema o Automàtic.
- `offer_default_app`: `false` amaga la barra que ofereix obrir els fitxers Markdown amb el Washi.

### Configuració separada per a proves {#separate-settings-for-testing}

Assigna a la variable d'entorn `WASHI_SESSION_DIR` una altra carpeta per executar el Washi amb la seva pròpia configuració i les seves pestanyes sense desar, per exemple per provar una compilació nova sense tocar la teva:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
