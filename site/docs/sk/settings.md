---
title: Nastavenia Washi: všetky voľby vysvetlené s príkladmi
description: Každé nastavenie Washi, jeho predvolená hodnota a čo mení: motív, písma, veľkosť textu, šírka stĺpca, pomoc pri písaní, úvodzovky, snímky, asistent a súbory.
nav: Nastavenia
h1: Nastavenia
lead: Každá voľba v Nastaveniach Washi, ako je nastavená na začiatku a čo mení.
---

Nastavenia otvoríte skratkou <kbd>cmd-,</kbd> alebo z ponuky Washi na Macu a z ponuky ☰ vo Windows a Linuxe. Zmeny platia hneď; tlačidlo Uložiť tu nie je. Nastavenia majú dve stránky: **Všeobecné**, opísanú tu, a **Skratky**, opísanú v časti [Klávesové skratky](/docs/shortcuts/#change-a-shortcut).

## Vzhľad {#appearance}

| Nastavenie | Predvolene | Čo robí |
|---|---|---|
| Motív | Systémový | **Systémový** sa riadi svetlým alebo tmavým režimom počítača. **Svetlý** a **Tmavý** nastavia jeden z nich napevno. Zobrazujú sa tu aj vlastné motívy z priečinka themes. |
| Jazyk | Systémový | Jazyk ponúk a hlásení. Washi hovorí 34 jazykmi. |

<kbd>cmd-shift-l</kbd> kedykoľvek prepne medzi svetlým a tmavým motívom. Ako si vytvoriť vlastný motív, nájdete v časti [Vlastné motívy](/docs/views/#custom-themes).

## Text {#text}

| Nastavenie | Predvolene | Čo robí |
|---|---|---|
| Písmo textu | Systémové | Písmo textu poznámky. Akékoľvek písmo nainštalované v počítači. |
| Písmo kódu | Systémové neproporcionálne | Písmo blokov kódu, kódu v texte a režimu zdroja. |
| Veľkosť textu | 16 | Veľkosť textu v bodoch pri zväčšení 100 %, od 10 do 32. |
| Šírka stĺpca | 48 | Šírka textového stĺpca v em, od 30 do 120. Jeden em pojme asi dva znaky, takže pri 48 sa na riadok zmestí asi 96 znakov. |

Príklad: pri Veľkosti textu 18 a Šírke stĺpca 40 je text väčší a riadky kratšie, čo sa na veľkej obrazovke číta ľahšie. Zväčšenie (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) zmení veľkosť poznámky len dočasne a tieto nastavenia nemení.

## Písanie {#typing}

| Nastavenie | Predvolene | Čo robí | Príklad |
|---|---|---|---|
| Čísla riadkov v blokoch kódu | Vypnuté | Očísluje riadky každého bloku kódu. | |
| Horný index ^x^ | Zapnuté | Text medzi striežkami sa zobrazí zdvihnutý. Pri exporte sa zapíše ako `<sup>`. | `x^2^` → x² |
| Dolný index ~x~ | Vypnuté | Text medzi jednoduchými vlnovkami sa zobrazí znížený. Na začiatku je vypnutý, lebo GitHub číta samostatnú `~` ako prečiarknutie. | `H~2~O` → H₂O |
| Uzatvárať zátvorky a úvodzovky | Zapnuté | Po napísaní otváracej zátvorky alebo úvodzovky sa doplní uzatváracia. Ak je vybraný text, obalí sa ním a `*`, `` ` `` a `~` ho naformátujú. | `(` → `()` |
| Inteligentná interpunkcia | Zapnuté | Mení znaky z písacieho stroja na typografické. Nikdy v kóde. | `--` → —, `...` → …, `it's` → it’s |
| Úvodzovky | Podľa jazyka | Úvodzovky, ktoré píše inteligentná interpunkcia. | pozrite nižšie |
| Kódy emoji | Zapnuté | Zmení kód medzi dvojbodkami na emoji a pri písaní ponúkne zoznam. | `:tada:` → 🎉 |
| Kontrolovať pravopis | Zapnuté | Podčiarkne nesprávne napísané slová červenými bodkami. Kliknutím pravým tlačidlom na slovo zobrazíte návrhy, **Naučiť pravopis** alebo **Ignorovať pravopis**. | |

### Úvodzovky {#quotes}

| Voľba | Napísanie `"quote"` dá |
|---|---|
| Podľa jazyka | úvodzovky jazyka Washi podľa zoznamu nižšie |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Rovné | "quote", bez zmeny |

**Podľa jazyka** sa riadi jazykom ponúk Washi (Nastavenia → Jazyk), nie jazykom poznámky. Ruština, ukrajinčina, francúzština, španielčina, taliančina, portugalčina, katalánčina, gréčtina, nórčina, arabčina, perzština a vietnamčina dostanú « ». Nemčina, čeština, slovenčina, poľština, rumunčina, chorvátčina, maďarčina, dánčina, bulharčina a litovčina dostanú „ “. Všetky ostatné jazyky dostanú “ ”.

### Slovníky pravopisu {#spelling-dictionaries}

- **macOS** používa vlastné slovníky Macu. Slová, ktoré pridáte, zdieľajú aj ostatné macové aplikácie.
- **Windows** používa vlastné kontroly pravopisu systému Windows pre jazyky pridané v Nastaveniach Windows.
- **Linux** používa slovníky Hunspell z `/usr/share/hunspell` a podobných priečinkov. Nainštalujte si tie pre svoje jazyky, napríklad `sudo apt install hunspell-de-de` alebo `sudo dnf install hunspell-de`.

Každá abeceda sa kontroluje vo svojom jazyku, takže ruština aj angličtina v jednej poznámke sa skontrolujú obe.

## Snímky {#slides}

Predvolené hodnoty pre každú prezentáciu. Vlastné nastavenia prezentácie v jej úvodnej hlavičke (front matter) majú prednosť. Pozrite [Prezentácie](/docs/slides/).

| Nastavenie | Predvolene | Čo robí |
|---|---|---|
| Motív | Klasický | **Klasický**, **Teplý (Gaia)** alebo **Na stred (Uncover)**: tri motívy Marp. |
| Tmavé snímky | Vypnuté | Svetlý text na tmavých snímkach. Snímka s triedou `invert` je potom svetlá. |
| Veľkosť | 16:9 | 16:9 alebo 4:3. |
| Písmo snímok | Rovnaké ako text | Písmo len pre snímky. |
| Čísla snímok | Zapnuté | Čísla v rohu každej snímky. |
| Hlavička | prázdne | Text v hornej časti každej snímky. `{title}` sa nahradí názvom poznámky. |
| Päta | prázdne | Text v dolnej časti každej snímky, s `{title}` ako v hlavičke. |

Príklad: Päta `{title} · ACME` v poznámke s názvom `Q4 review.md` zobrazí na každej snímke „Q4 review · ACME“.

## Asistent {#assistant}

| Nastavenie | Predvolene | Čo robí |
|---|---|---|
| Asistent | Automaticky | Ktorý nástroj AI použiť: Claude Code, Codex, Gemini CLI alebo Ollama. **Automaticky** vezme prvý, ktorý v počítači nájde. |
| Model pre … | prázdne | Názov modelu pre daný nástroj. Ak je prázdne, použije sa predvolený model nástroja. |

Váš text sa odošle len nástroju, ktorý vyberiete. Pozrite [Asistent](/docs/assistant/).

## Súbory {#files}

| Nastavenie | Čo robí |
|---|---|
| Súbory Markdown | Ukazuje, či Washi otvára súbory `.md` dvojklikom, s tlačidlom, ktoré z neho urobí predvolenú aplikáciu. Zobrazuje sa v systémoch, kde to Washi vie overiť. |
| Pandoc | Ukazuje, či je Pandoc nainštalovaný, s tlačidlom na jeho stiahnutie. Pandoc je potrebný len na export do EPUB, LaTeX, OpenDocument a RTF. |

## Priečinok s dátami {#data-folder}

Nastavenia, skratky, vlastné motívy a neuložené karty sa uchovávajú v jednom priečinku:

| Systém | Priečinok |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

V ňom sú:

- `settings.json`: nastavenia z tejto stránky.
- `keymap.json`: vaše vlastné skratky. Pozrite [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: vlastné motívy.

Ak chcete začať odznova s predvolenými nastaveniami, ukončite Washi a vymažte `settings.json`. Ak súbor nemožno prečítať, Washi sa spustí s predvolenými hodnotami a poškodený súbor si ponechá ako `settings.json.bad`.

### settings.json {#settingsjson}

Súbor môžete upravovať ručne, keď je Washi zatvorený. Každý kľúč je nepovinný:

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

- `theme`: `"system"`, `"light"`, `"dark"` alebo názov vlastného motívu.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` alebo `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` znamená voľbu systému alebo Automaticky.
- `offer_default_app`: `false` skryje lištu, ktorá ponúka otvárať súbory Markdown vo Washi.

### Samostatné nastavenia na testovanie {#separate-settings-for-testing}

Nastavte premennú prostredia `WASHI_SESSION_DIR` na iný priečinok a Washi sa spustí s vlastnými nastaveniami a neuloženými kartami, napríklad keď chcete vyskúšať novú verziu bez toho, aby ste sa dotkli svojich:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
