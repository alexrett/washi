---
title: Innstillinger i Washi: alle valg forklart med eksempler
description: Alle innstillingene i Washi, standardverdien og hva de endrer: tema, skrift, tekststørrelse, spaltebredde, skrivehjelp, anførselstegn, lysbilder, assistent.
nav: Innstillinger
h1: Innstillinger
lead: Alle valgene i Innstillinger i Washi, hva de er satt til fra start, og hva de endrer.
---

Åpne Innstillinger med <kbd>cmd-,</kbd>, eller fra Washi-menyen på Mac og ☰-menyen på Windows og Linux. Endringer gjelder med en gang; det finnes ingen Lagre-knapp. Innstillinger har to sider: **Generelt**, som beskrives her, og **Snarveier**, som beskrives i [Hurtigtaster](/docs/shortcuts/#change-a-shortcut).

## Utseende {#appearance}

| Innstilling | Standard | Hva den gjør |
|---|---|---|
| Tema | System | **System** følger lys eller mørk modus på datamaskinen. **Lyst** og **Mørkt** låser det ene. Egne temaer fra temamappen vises også her. |
| Språk | System | Språket i menyer og meldinger. Washi snakker 34 språk. |

<kbd>cmd-shift-l</kbd> bytter mellom lyst og mørkt når som helst. Vil du lage ditt eget tema, se [Egne temaer](/docs/views/#custom-themes).

## Tekst {#text}

| Innstilling | Standard | Hva den gjør |
|---|---|---|
| Skrift for tekst | System | Skriften i notatets tekst. Alle skrifter som er installert på datamaskinen. |
| Skrift for kode | System (fast bredde) | Skriften i kodeblokker, kode i tekst og kildemodus. |
| Tekststørrelse | 16 | Tekststørrelsen i punkter ved 100 % zoom, fra 10 til 32. |
| Spaltebredde | 48 | Bredden på tekstspalten i em, fra 30 til 120. Én em rommer omtrent to tegn, så 48 gir plass til omtrent 96 tegn på en linje. |

Eksempel: med Tekststørrelse 18 og Spaltebredde 40 blir teksten større og linjene kortere, noe som er lettere å lese på en stor skjerm. Zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) endrer størrelsen på notatet midlertidig uten å endre disse innstillingene.

## Skriving {#typing}

| Innstilling | Standard | Hva den gjør | Eksempel |
|---|---|---|---|
| Linjenumre i kodeblokker | Av | Nummererer linjene i alle kodeblokker. | |
| Hevet skrift ^x^ | På | Tekst mellom cirkumflekser vises hevet. Ved eksport skrives den som `<sup>`. | `x^2^` → x² |
| Senket skrift ~x~ | Av | Tekst mellom enkle tilder vises senket. Av fra start fordi GitHub leser én enkelt `~` som gjennomstreking. | `H~2~O` → H₂O |
| Lukk parenteser og anførselstegn | På | Når du skriver en åpningsparentes eller et anførselstegn, legges det avsluttende til. Er tekst markert, omsluttes den, og `*`, `` ` `` og `~` formaterer den. | `(` → `()` |
| Smart tegnsetting | På | Gjør skrivemaskintegn om til typografiske tegn. Aldri i kode. | `--` → —, `...` → …, `it's` → it’s |
| Anførselstegn | Etter språk | Anførselstegnene som smart tegnsetting setter inn. | se nedenfor |
| Emoji-koder | På | Gjør en kode mellom kolon om til en emoji, og viser en liste mens du skriver. | `:tada:` → 🎉 |
| Kontroller stavemåte | På | Markerer feilstavede ord med røde prikker. Høyreklikk på et ord for forslag, **Lær stavemåte** eller **Ignorer stavemåte**. | |

### Anførselstegn {#quotes}

| Valg | Å skrive `"quote"` gir |
|---|---|
| Etter språk | tegnene for språket i Washi, fra listen nedenfor |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Rette | "quote", uendret |

**Etter språk** følger språket i Washis menyer (Innstillinger → Språk), ikke språket i notatet. Russisk, ukrainsk, fransk, spansk, italiensk, portugisisk, katalansk, gresk, norsk, arabisk, persisk og vietnamesisk får « ». Tysk, tsjekkisk, slovakisk, polsk, rumensk, kroatisk, ungarsk, dansk, bulgarsk og litauisk får „ “. Alle andre språk får “ ”.

### Ordbøker for stavekontroll {#spelling-dictionaries}

- **macOS** bruker Macens egne ordbøker. Ord du lærer opp, deles med andre Mac-apper.
- **Windows** bruker Windows' egne stavekontroller, for språkene som er lagt til i Innstillinger i Windows.
- **Linux** bruker Hunspell-ordbøker fra `/usr/share/hunspell` og lignende mapper. Installer dem for språkene dine, for eksempel `sudo apt install hunspell-de-de` eller `sudo dnf install hunspell-de`.

Hvert skriftsystem kontrolleres på sitt eget språk, så både russisk og engelsk i samme notat blir kontrollert.

## Lysbilder {#slides}

Standardverdier for alle lysbildefremvisninger. En presentasjons egne innstillinger i front matter går foran. Se [Lysbilder](/docs/slides/).

| Innstilling | Standard | Hva den gjør |
|---|---|---|
| Tema | Klassisk | **Klassisk**, **Varm (Gaia)** eller **Sentrert (Uncover)**: de tre temaene i Marp. |
| Mørke lysbilder | Av | Lys tekst på mørke lysbilder. Et lysbilde med klassen `invert` blir da lyst. |
| Format | 16:9 | 16:9 eller 4:3. |
| Skrift for lysbilder | Som teksten | En skrift bare for lysbilder. |
| Lysbildenumre | På | Tall i hjørnet av hvert lysbilde. |
| Topptekst | tom | Tekst øverst på hvert lysbilde. `{title}` erstattes med navnet på notatet. |
| Bunntekst | tom | Tekst nederst på hvert lysbilde, med `{title}` som i toppteksten. |

Eksempel: Bunntekst `{title} · ACME` i et notat som heter `Q4 review.md`, viser «Q4 review · ACME» på hvert lysbilde.

## Assistent {#assistant}

| Innstilling | Standard | Hva den gjør |
|---|---|---|
| Assistent | Automatisk | Hvilket KI-verktøy som skal brukes: Claude Code, Codex, Gemini CLI eller Ollama. **Automatisk** tar det første som finnes på datamaskinen. |
| Modell for … | tom | Et modellnavn for det verktøyet. Tomt felt bruker verktøyets egen standard. |

Teksten din sendes bare til verktøyet du velger. Se [Assistent](/docs/assistant/).

## Filer {#files}

| Innstilling | Hva den gjør |
|---|---|
| Markdown-filer | Viser om Washi åpner `.md`-filer når du dobbeltklikker, med en knapp for å gjøre den til standardappen. Vises på systemer der Washi kan sjekke dette. |
| Pandoc | Viser om Pandoc er installert, med en knapp for å laste det ned. Pandoc trengs bare for å eksportere til EPUB, LaTeX, OpenDocument og RTF. |

## Datamappe {#data-folder}

Innstillinger, hurtigtaster, egne temaer og ulagrede faner oppbevares i én mappe:

| System | Mappe |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

I den finner du:

- `settings.json`: innstillingene på denne siden.
- `keymap.json`: dine egne hurtigtaster. Se [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: egne temaer.

For å begynne på nytt med standardinnstillingene avslutter du Washi og sletter `settings.json`. Hvis filen ikke kan leses, starter Washi med standardverdiene og beholder den ødelagte filen som `settings.json.bad`.

### settings.json {#settingsjson}

Filen kan redigeres for hånd mens Washi er lukket. Alle nøkler er valgfrie:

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
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` betyr systemets valg eller Automatisk.
- `offer_default_app`: `false` skjuler linjen som tilbyr å åpne Markdown-filer i Washi.

### Egne innstillinger for testing {#separate-settings-for-testing}

Sett miljøvariabelen `WASHI_SESSION_DIR` til en annen mappe for å kjøre Washi med egne innstillinger og ulagrede faner, for eksempel for å prøve et nytt bygg uten å røre dine egne:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
