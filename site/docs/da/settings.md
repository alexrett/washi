---
title: Indstillinger i Washi: alle muligheder med eksempler
description: Alle indstillinger i Washi, standardværdier og hvad de ændrer: tema, skrift, tekststørrelse, spaltebredde, skrivehjælp, anførselstegn, dias, assistent og filer.
nav: Indstillinger
h1: Indstillinger
lead: Alle muligheder i Washis indstillinger, hvad de står til fra start, og hvad de ændrer.
---

Åbn Indstillinger med <kbd>cmd-,</kbd> eller fra menuen Washi på Mac og menuen ☰ på Windows og Linux. Ændringer træder i kraft med det samme; der er ingen Gem-knap. Indstillinger har to sider: **Generelt**, som beskrives her, og **Genveje**, som beskrives i [Tastaturgenveje](/docs/shortcuts/#change-a-shortcut).

## Udseende {#appearance}

| Indstilling | Standard | Hvad den gør |
|---|---|---|
| Tema | System | **System** følger computerens lyse eller mørke tilstand. **Lyst** og **Mørkt** låser et af dem. Egne temaer fra mappen themes vises også her. |
| Sprog | System | Sproget i menuer og meddelelser. Washi findes på 34 sprog. |

<kbd>cmd-shift-l</kbd> skifter mellem lyst og mørkt når som helst. Se [Egne temaer](/docs/views/#custom-themes), hvis du vil lave dit eget tema.

## Tekst {#text}

| Indstilling | Standard | Hvad den gør |
|---|---|---|
| Skrift til tekst | System | Skrifttypen i notens tekst. Enhver skrifttype, der er installeret på computeren. |
| Skrift til kode | System (fast bredde) | Skrifttypen i kodeblokke, kode i tekst og kildetekst. |
| Tekststørrelse | 16 | Tekststørrelsen i punkter ved 100 % zoom, fra 10 til 32. |
| Spaltebredde | 48 | Bredden af tekstspalten i em, fra 30 til 120. Én em rummer cirka to tegn, så 48 giver plads til cirka 96 tegn på en linje. |

Eksempel: Med Tekststørrelse 18 og Spaltebredde 40 bliver teksten større og linjerne kortere, hvilket er lettere at læse på en stor skærm. Zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) ændrer notens størrelse midlertidigt uden at ændre disse indstillinger.

## Indtastning {#typing}

| Indstilling | Standard | Hvad den gør | Eksempel |
|---|---|---|---|
| Linjenumre i kodeblokke | Fra | Nummererer linjerne i alle kodeblokke. | |
| Hævet skrift ^x^ | Til | Tekst mellem to ^ vises hævet. Ved eksport skrives det som `<sup>`. | `x^2^` → x² |
| Sænket skrift ~x~ | Fra | Tekst mellem enkelte tilder vises sænket. Slået fra fra start, fordi GitHub læser en enkelt `~` som gennemstregning. | `H~2~O` → H₂O |
| Luk parenteser og anførselstegn | Til | Når du skriver en startparentes eller et anførselstegn, tilføjes det afsluttende. Med markeret tekst omgives teksten, og `*`, `` ` `` og `~` formaterer den. | `(` → `()` |
| Smart tegnsætning | Til | Gør skrivemaskinetegn til typografiske tegn. Aldrig i kode. | `--` → —, `...` → …, `it's` → it’s |
| Anførselstegn | Efter sprog | De anførselstegn, smart tegnsætning skriver. | se nedenfor |
| Emoji-koder | Til | Gør en kode mellem koloner til en emoji og viser en liste, mens du skriver. | `:tada:` → 🎉 |
| Kontroller stavning | Til | Understreger ord med stavefejl med røde prikker. Højreklik på et for forslag, **Lær stavning** eller **Ignorer stavning**. | |

### Anførselstegn {#quotes}

| Valg | `"quote"` bliver til |
|---|---|
| Efter sprog | tegnene for Washis sprog, ifølge listen nedenfor |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Lige | "quote", uændret |

**Efter sprog** følger sproget i Washis menuer (Indstillinger → Sprog), ikke notens sprog. Russisk, ukrainsk, fransk, spansk, italiensk, portugisisk, catalansk, græsk, norsk, arabisk, persisk og vietnamesisk får « ». Tysk, tjekkisk, slovakisk, polsk, rumænsk, kroatisk, ungarsk, dansk, bulgarsk og litauisk får „ “. Alle andre sprog får “ ”.

### Stavekontrolordbøger {#spelling-dictionaries}

- **macOS** bruger Macens egne ordbøger. Ord, du lærer den, deles med andre Mac-apps.
- **Windows** bruger Windows' egne stavekontroller til de sprog, der er tilføjet i Windows-indstillingerne.
- **Linux** bruger Hunspell-ordbøger fra `/usr/share/hunspell` og lignende mapper. Installer dem til dine sprog, for eksempel `sudo apt install hunspell-de-de` eller `sudo dnf install hunspell-de`.

Hvert skriftsystem kontrolleres på sit eget sprog, så både russisk og engelsk i samme note bliver kontrolleret.

## Dias {#slides}

Standarder for alle præsentationer. En præsentations egne indstillinger i front matter vinder. Se [Dias](/docs/slides/).

| Indstilling | Standard | Hvad den gør |
|---|---|---|
| Tema | Klassisk | **Klassisk**, **Varm (Gaia)** eller **Centreret (Uncover)**: Marps tre temaer. |
| Mørke dias | Fra | Lys tekst på mørke dias. Et dias med klassen `invert` bliver så lyst. |
| Format | 16:9 | 16:9 eller 4:3. |
| Skrift på dias | Som teksten | En skrifttype kun til dias. |
| Diasnumre | Til | Numre i hjørnet af hvert dias. |
| Sidehoved | tom | Tekst øverst på hvert dias. `{title}` erstattes af notens navn. |
| Sidefod | tom | Tekst nederst på hvert dias, med `{title}` som i sidehovedet. |

Eksempel: Sidefoden `{title} · ACME` i en note med navnet `Q4 review.md` viser »Q4 review · ACME« på hvert dias.

## Assistent {#assistant}

| Indstilling | Standard | Hvad den gør |
|---|---|---|
| Assistent | Automatisk | Hvilket AI-værktøj der bruges: Claude Code, Codex, Gemini CLI eller Ollama. **Automatisk** tager det første, der findes på computeren. |
| Model til … | tom | Et modelnavn til det værktøj. Tom bruger værktøjets egen standard. |

Din tekst sendes kun til det værktøj, du vælger. Se [Assistent](/docs/assistant/).

## Filer {#files}

| Indstilling | Hvad den gør |
|---|---|
| Markdown-filer | Viser, om Washi åbner `.md`-filer ved dobbeltklik, med en knap til at gøre Washi til standardapp. Vises på systemer, hvor Washi kan tjekke det. |
| Pandoc | Viser, om Pandoc er installeret, med en knap til at hente det. Pandoc skal kun bruges til eksport til EPUB, LaTeX, OpenDocument og RTF. |

## Datamappe {#data-folder}

Indstillinger, genveje, egne temaer og ikke-gemte faner ligger i én mappe:

| System | Mappe |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

I mappen:

- `settings.json`: indstillingerne på denne side.
- `keymap.json`: dine egne genveje. Se [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: egne temaer.

For at starte forfra med standardindstillingerne skal du afslutte Washi og slette `settings.json`. Hvis filen ikke kan læses, starter Washi med standarderne og gemmer den ødelagte fil som `settings.json.bad`.

### settings.json {#settingsjson}

Filen kan redigeres manuelt, mens Washi er lukket. Alle nøgler er valgfrie:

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

- `theme`: `"system"`, `"light"`, `"dark"` eller navnet på et eget tema.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` eller `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` betyder systemets valg eller Automatisk.
- `offer_default_app`: `false` skjuler bjælken, der tilbyder at åbne Markdown-filer i Washi.

### Separate indstillinger til test {#separate-settings-for-testing}

Sæt miljøvariablen `WASHI_SESSION_DIR` til en anden mappe for at køre Washi med egne indstillinger og ikke-gemte faner, for eksempel for at prøve en ny version uden at røre dine egne:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
