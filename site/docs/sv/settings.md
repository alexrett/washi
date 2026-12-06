---
title: Inställningar i Washi: alla alternativ med exempel
description: Alla inställningar i Washi, deras standardvärden och vad de ändrar: tema, typsnitt, textstorlek, spaltbredd, skrivhjälp, citattecken, bilder, assistent, filer.
nav: Inställningar
h1: Inställningar
lead: Varje alternativ i Washis inställningar, vad det är inställt på från början och vad det ändrar.
---

Öppna Inställningar med <kbd>cmd-,</kbd>, eller från Washi-menyn på Mac och ☰-menyn på Windows och Linux. Ändringar gäller direkt; det finns ingen Spara-knapp. Inställningar har två sidor: **Allmänt**, som beskrivs här, och **Kortkommandon**, som beskrivs i [Kortkommandon](/docs/shortcuts/#change-a-shortcut).

## Utseende {#appearance}

| Inställning | Standard | Vad den gör |
|---|---|---|
| Tema | System | **System** följer datorns ljusa eller mörka läge. **Ljust** och **Mörkt** låser ett av dem. Egna teman från mappen themes visas också här. |
| Språk | System | Språket i menyer och meddelanden. Washi finns på 34 språk. |

<kbd>cmd-shift-l</kbd> växlar mellan ljust och mörkt när som helst. Om du vill göra ett eget tema, se [Egna teman](/docs/views/#custom-themes).

## Text {#text}

| Inställning | Standard | Vad den gör |
|---|---|---|
| Typsnitt för text | System | Typsnittet för anteckningens text. Vilket typsnitt som helst som är installerat på datorn. |
| Typsnitt för kod | System (fast bredd) | Typsnittet för kodblock, kod i text och källkodsläge. |
| Textstorlek | 16 | Textstorleken i punkter vid 100 % zoom, från 10 till 32. |
| Spaltbredd | 48 | Bredden på textspalten i em, från 30 till 120. En em rymmer ungefär två tecken, så 48 ger plats för ungefär 96 tecken per rad. |

Exempel: med Textstorlek 18 och Spaltbredd 40 blir texten större och raderna kortare, vilket är lättare att läsa på en stor skärm. Zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) ändrar anteckningens storlek tillfälligt utan att ändra de här inställningarna.

## Skrivning {#typing}

| Inställning | Standard | Vad den gör | Exempel |
|---|---|---|---|
| Radnummer i kodblock | Av | Numrerar raderna i varje kodblock. | |
| Upphöjd ^x^ | På | Text mellan cirkumflex visas upphöjd. Vid export skrivs den som `<sup>`. | `x^2^` → x² |
| Nedsänkt ~x~ | Av | Text mellan enkla tilde visas nedsänkt. Av från början eftersom GitHub läser ett enskilt `~` som genomstrykning. | `H~2~O` → H₂O |
| Stäng parenteser och citattecken | På | När du skriver en inledande parentes eller ett citattecken läggs det avslutande till. Är text markerad omsluts den, och `*`, `` ` `` och `~` formaterar den. | `(` → `()` |
| Smart interpunktion | På | Gör om skrivmaskinstecken till typografiska tecken. Aldrig i kod. | `--` → —, `...` → …, `it's` → it’s |
| Citattecken | Efter språk | Citattecknen som smart interpunktion skriver. | se nedan |
| Emojikoder | På | Gör om en kod mellan kolon till en emoji och visar en lista medan du skriver. | `:tada:` → 🎉 |
| Kontrollera stavning | På | Markerar felstavade ord med röda prickar. Högerklicka på ett ord för förslag, **Lär in stavning** eller **Ignorera stavning**. | |

### Citattecken {#quotes}

| Val | `"quote"` blir |
|---|---|
| Efter språk | tecknen för Washis språk, enligt listan nedan |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Raka | "quote", oförändrat |

**Efter språk** följer språket i Washis menyer (Inställningar → Språk), inte anteckningens språk. Ryska, ukrainska, franska, spanska, italienska, portugisiska, katalanska, grekiska, norska, arabiska, persiska och vietnamesiska får « ». Tyska, tjeckiska, slovakiska, polska, rumänska, kroatiska, ungerska, danska, bulgariska och litauiska får „ “. Alla andra språk får “ ”.

### Stavningsordlistor {#spelling-dictionaries}

- **macOS** använder Macens egna ordlistor. Ord som du lär in delas med andra Mac-appar.
- **Windows** använder Windows egna stavningskontroller, för de språk som lagts till i Windows inställningar.
- **Linux** använder Hunspell-ordlistor från `/usr/share/hunspell` och liknande mappar. Installera dem för dina språk, till exempel `sudo apt install hunspell-de-de` eller `sudo dnf install hunspell-de`.

Varje skriftsystem kontrolleras på sitt eget språk, så ryska och engelska i samma anteckning kontrolleras båda.

## Bilder {#slides}

Standardvärden för alla bildspel. En presentations egna inställningar i dess front matter har företräde. Se [Bildspel](/docs/slides/).

| Inställning | Standard | Vad den gör |
|---|---|---|
| Tema | Klassiskt | **Klassiskt**, **Varmt (Gaia)** eller **Centrerat (Uncover)**: Marps tre teman. |
| Mörka bilder | Av | Ljus text på mörka bilder. En bild med klassen `invert` blir då ljus. |
| Format | 16:9 | 16:9 eller 4:3. |
| Typsnitt för bilder | Samma som texten | Ett typsnitt bara för bilder. |
| Bildnummer | På | Nummer i hörnet av varje bild. |
| Sidhuvud | tomt | Text högst upp på varje bild. `{title}` ersätts med anteckningens namn. |
| Sidfot | tomt | Text längst ned på varje bild, med `{title}` som i sidhuvudet. |

Exempel: Sidfot `{title} · ACME` i en anteckning som heter `Q4 review.md` visar ”Q4 review · ACME” på varje bild.

## Assistent {#assistant}

| Inställning | Standard | Vad den gör |
|---|---|---|
| Assistent | Automatiskt | Vilket AI-verktyg som används: Claude Code, Codex, Gemini CLI eller Ollama. **Automatiskt** tar det första som hittas på datorn. |
| Modell för … | tomt | Ett modellnamn för verktyget. Tomt betyder verktygets egen standardmodell. |

Din text skickas bara till verktyget du väljer. Se [Assistent](/docs/assistant/).

## Filer {#files}

| Inställning | Vad den gör |
|---|---|
| Markdown-filer | Visar om Washi öppnar `.md`-filer vid dubbelklick, med en knapp för att göra Washi till standardapp. Visas på system där Washi kan kontrollera detta. |
| Pandoc | Visar om Pandoc är installerat, med en knapp för att hämta det. Pandoc behövs bara för att exportera EPUB, LaTeX, OpenDocument och RTF. |

## Datamapp {#data-folder}

Inställningar, kortkommandon, egna teman och osparade flikar sparas i en och samma mapp:

| System | Mapp |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

I mappen finns:

- `settings.json`: inställningarna på den här sidan.
- `keymap.json`: dina egna kortkommandon. Se [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: egna teman.

Om du vill börja om med standardinställningarna avslutar du Washi och raderar `settings.json`. Om filen inte går att läsa startar Washi med standardvärdena och behåller den trasiga filen som `settings.json.bad`.

### settings.json {#settingsjson}

Filen kan redigeras för hand medan Washi är stängt. Alla nycklar är valfria:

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

- `theme`: `"system"`, `"light"`, `"dark"` eller namnet på ett eget tema.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` eller `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` betyder systemets val eller Automatiskt.
- `offer_default_app`: `false` döljer fältet som erbjuder att öppna Markdown-filer med Washi.

### Separata inställningar för test {#separate-settings-for-testing}

Sätt miljövariabeln `WASHI_SESSION_DIR` till en annan mapp för att köra Washi med egna inställningar och osparade flikar, till exempel för att prova en ny version utan att röra dina egna:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
