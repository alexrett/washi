---
title: Instellingen van Washi: elke optie uitgelegd
description: Elke instelling van Washi, de standaardwaarde en het effect: thema, lettertypen, tekstgrootte, kolombreedte, typhulp, dia’s, de assistent en bestanden.
nav: Instellingen
h1: Instellingen
lead: Elke optie in de Instellingen van Washi, waarop ze in het begin staat en wat ze verandert.
---

Open Instellingen met <kbd>cmd-,</kbd>, of via het Washi-menu op de Mac en het menu ☰ op Windows en Linux. Wijzigingen gelden meteen; er is geen knop om te bewaren. Instellingen heeft twee pagina’s: **Algemeen**, die hier wordt beschreven, en **Toetscombinaties**, beschreven in [Sneltoetsen](/docs/shortcuts/#change-a-shortcut).

## Weergave {#appearance}

| Instelling | Standaard | Wat ze doet |
|---|---|---|
| Thema | Systeem | **Systeem** volgt de lichte of donkere modus van je computer. **Licht** en **Donker** leggen er één vast. Eigen thema’s uit de map met thema’s staan hier ook. |
| Taal | Systeem | De taal van menu’s en meldingen. Washi spreekt 34 talen. |

<kbd>cmd-shift-l</kbd> wisselt op elk moment tussen licht en donker. Om je eigen thema te maken, zie [Eigen thema’s](/docs/views/#custom-themes).

## Tekst {#text}

| Instelling | Standaard | Wat ze doet |
|---|---|---|
| Tekstlettertype | Systeem | Het lettertype van de tekst van de notitie. Elk lettertype dat op de computer is geïnstalleerd. |
| Codelettertype | Systeem, vaste breedte | Het lettertype van codeblokken, inline code en de bronmodus. |
| Tekstgrootte | 16 | De tekstgrootte in punten bij 100% zoom, van 10 tot 32. |
| Kolombreedte | 48 | De breedte van de tekstkolom in em, van 30 tot 120. In één em passen ongeveer twee tekens, dus bij 48 passen er zo’n 96 tekens op een regel. |

Voorbeeld: met Tekstgrootte 18 en Kolombreedte 40 is de tekst groter en zijn de regels korter, wat op een groot scherm prettiger leest. Zoomen (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) verandert de grootte van de notitie tijdelijk, zonder deze instellingen te wijzigen.

## Typen {#typing}

| Instelling | Standaard | Wat ze doet | Voorbeeld |
|---|---|---|---|
| Regelnummers in codeblokken | Uit | Nummert de regels van elk codeblok. | |
| Superscript ^x^ | Aan | Tekst tussen dakjes wordt verhoogd weergegeven. Bij exporteren wordt het `<sup>`. | `x^2^` → x² |
| Subscript ~x~ | Uit | Tekst tussen enkele tildes wordt verlaagd weergegeven. Staat eerst uit omdat GitHub een enkele `~` als doorhaling leest. | `H~2~O` → H₂O |
| Haakjes en aanhalingstekens sluiten | Aan | Typ je een openingshaakje of aanhalingsteken, dan wordt het sluitende toegevoegd. Is er tekst geselecteerd, dan wordt die omsloten, en `*`, `` ` `` en `~` maken hem op. | `(` → `()` |
| Slimme interpunctie | Aan | Maakt van typemachinetekens typografische tekens. Nooit in code. | `--` → —, `...` → …, `it's` → it’s |
| Aanhalingstekens | Volgens taal | De aanhalingstekens die slimme interpunctie typt. | zie hieronder |
| Emoji-codes | Aan | Maakt van een code tussen dubbele punten een emoji, en toont een lijst terwijl je typt. | `:tada:` → 🎉 |
| Controleer spelling | Aan | Onderstreept verkeerd gespelde woorden met rode puntjes. Klik met de rechtermuisknop op een woord voor suggesties, **Leer spelling** of **Negeer spelling**. | |

### Aanhalingstekens {#quotes}

| Keuze | `"quote"` typen geeft |
|---|---|
| Volgens taal | de tekens van de taal van Washi, volgens de lijst hieronder |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Recht | "quote", ongewijzigd |

**Volgens taal** volgt de taal van de menu’s van Washi (Instellingen → Taal), niet de taal van de notitie. Russisch, Oekraïens, Frans, Spaans, Italiaans, Portugees, Catalaans, Grieks, Noors, Arabisch, Perzisch en Vietnamees krijgen « ». Duits, Tsjechisch, Slowaaks, Pools, Roemeens, Kroatisch, Hongaars, Deens, Bulgaars en Litouws krijgen „ “. Alle andere talen krijgen “ ”.

### Woordenboeken voor spelling {#spelling-dictionaries}

- **macOS** gebruikt de eigen woordenboeken van de Mac. Woorden die je laat leren, worden gedeeld met andere Mac-apps.
- **Windows** gebruikt de eigen spellingcontrole van Windows, voor de talen die in de Windows-instellingen zijn toegevoegd.
- **Linux** gebruikt Hunspell-woordenboeken uit `/usr/share/hunspell` en vergelijkbare mappen. Installeer die voor je talen, bijvoorbeeld `sudo apt install hunspell-de-de` of `sudo dnf install hunspell-de`.

Elk schrift wordt in zijn eigen taal gecontroleerd, dus Russisch en Engels in één notitie worden allebei gecontroleerd.

## Dia’s {#slides}

Standaardwaarden voor elke presentatie. De eigen instellingen van een presentatie in haar front matter gaan voor. Zie [Dia’s](/docs/slides/).

| Instelling | Standaard | Wat ze doet |
|---|---|---|
| Thema | Klassiek | **Klassiek**, **Warm (Gaia)** of **Gecentreerd (Uncover)**: de drie thema’s van Marp. |
| Donkere dia’s | Uit | Lichte tekst op donkere dia’s. Een dia met de klasse `invert` is dan licht. |
| Formaat | 16:9 | 16:9 of 4:3. |
| Lettertype van dia’s | Zoals de tekst | Een lettertype alleen voor dia’s. |
| Dianummers | Aan | Nummers in de hoek van elke dia. |
| Koptekst | leeg | Tekst bovenaan elke dia. `{title}` wordt vervangen door de naam van de notitie. |
| Voettekst | leeg | Tekst onderaan elke dia, met `{title}` zoals in de koptekst. |

Voorbeeld: voettekst `{title} · ACME` bij een notitie met de naam `Q4 review.md` toont ‘Q4 review · ACME’ op elke dia.

## Assistent {#assistant}

| Instelling | Standaard | Wat ze doet |
|---|---|---|
| Assistent | Automatisch | Welke AI-tool je gebruikt: Claude Code, Codex, Gemini CLI of Ollama. **Automatisch** neemt de eerste die op de computer wordt gevonden. |
| Model voor … | leeg | Een modelnaam voor die tool. Leeg gebruikt het standaardmodel van de tool. |

Je tekst gaat alleen naar de tool die je kiest. Zie [Assistent](/docs/assistant/).

## Bestanden {#files}

| Instelling | Wat ze doet |
|---|---|
| Markdown-bestanden | Toont of Washi `.md`-bestanden opent met een dubbelklik, met een knop om er de standaardapp van te maken. Verschijnt op systemen waar Washi dit kan nagaan. |
| Pandoc | Toont of Pandoc geïnstalleerd is, met een knop om het te downloaden. Pandoc is alleen nodig om te exporteren naar EPUB, LaTeX, OpenDocument en RTF. |

## Gegevensmap {#data-folder}

Instellingen, sneltoetsen, eigen thema’s en niet-bewaarde tabbladen staan in één map:

| Systeem | Map |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Daarin:

- `settings.json`: de instellingen op deze pagina.
- `keymap.json`: je eigen sneltoetsen. Zie [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: eigen thema’s.

Wil je opnieuw beginnen met de standaardinstellingen, stop dan Washi en verwijder `settings.json`. Kan het bestand niet worden gelezen, dan start Washi met de standaardwaarden en bewaart het kapotte bestand als `settings.json.bad`.

### settings.json {#settingsjson}

Je kunt het bestand met de hand bewerken terwijl Washi gesloten is. Elke sleutel is optioneel:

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

- `theme`: `"system"`, `"light"`, `"dark"` of de naam van een eigen thema.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` of `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` betekent de keuze van het systeem of Automatisch.
- `offer_default_app`: `false` verbergt de balk die aanbiedt Markdown-bestanden met Washi te openen.

### Aparte instellingen om te testen {#separate-settings-for-testing}

Zet de omgevingsvariabele `WASHI_SESSION_DIR` op een andere map om Washi te starten met eigen instellingen en niet-bewaarde tabbladen, bijvoorbeeld om een nieuwe build te proberen zonder aan je eigen instellingen te komen:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
