---
title: Nastavení Washi: všechny volby vysvětlené na příkladech
description: Všechna nastavení Washi, jejich výchozí hodnoty a co mění: motiv, písma, velikost textu, šířka sloupce, pomoc při psaní, uvozovky, snímky, asistent a soubory.
nav: Nastavení
h1: Nastavení
lead: Všechny volby v Nastavení Washi, jejich výchozí hodnoty a co mění.
---

Nastavení otevřete klávesou <kbd>cmd-,</kbd>, nebo z nabídky Washi na Macu a z nabídky ☰ ve Windows a v Linuxu. Změny platí okamžitě; tlačítko Uložit tu není. Nastavení má dvě stránky: **Obecné**, popsanou zde, a **Zkratky**, popsanou v části [Klávesové zkratky](/docs/shortcuts/#change-a-shortcut).

## Vzhled {#appearance}

| Nastavení | Výchozí | Co dělá |
|---|---|---|
| Motiv | Systémový | **Systémový** se řídí světlým nebo tmavým režimem počítače. **Světlý** a **Tmavý** nastaví jeden natrvalo. Zobrazují se tu i vlastní motivy ze složky themes. |
| Jazyk | Systémový | Jazyk nabídek a zpráv. Washi umí 34 jazyků. |

<kbd>cmd-shift-l</kbd> kdykoli přepne mezi světlým a tmavým motivem. Jak vytvořit vlastní motiv, se dozvíte v části [Vlastní motivy](/docs/views/#custom-themes).

## Text {#text}

| Nastavení | Výchozí | Co dělá |
|---|---|---|
| Písmo textu | Systémové | Písmo textu poznámky. Libovolné písmo nainstalované v počítači. |
| Písmo kódu | Systémové neproporcionální | Písmo bloků kódu, kódu v textu a režimu zdroje. |
| Velikost textu | 16 | Velikost textu v bodech při zvětšení 100 %, od 10 do 32. |
| Šířka sloupce | 48 | Šířka textového sloupce v em, od 30 do 120. Jeden em pojme zhruba dva znaky, takže při 48 se na řádek vejde asi 96 znaků. |

Příklad: s Velikostí textu 18 a Šířkou sloupce 40 je text větší a řádky kratší, což se na velké obrazovce čte lépe. Zvětšení (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) mění velikost poznámky jen dočasně a tato nastavení nemění.

## Psaní {#typing}

| Nastavení | Výchozí | Co dělá | Příklad |
|---|---|---|---|
| Čísla řádků v blocích kódu | Vypnuto | Čísluje řádky každého bloku kódu. | |
| Horní index ^x^ | Zapnuto | Text mezi stříškami se zobrazí zvýšeně. Při exportu se zapíše jako `<sup>`. | `x^2^` → x² |
| Dolní index ~x~ | Vypnuto | Text mezi jednoduchými vlnovkami se zobrazí snížený. Ve výchozím stavu je vypnutý, protože GitHub čte samostatnou `~` jako přeškrtnutí. | `H~2~O` → H₂O |
| Uzavírat závorky a uvozovky | Zapnuto | Po napsání otevírací závorky nebo uvozovky se přidá uzavírací. Když je vybraný text, obalí ho, a `*`, `` ` `` a `~` ho naformátují. | `(` → `()` |
| Chytrá interpunkce | Zapnuto | Mění znaky z psacího stroje na typografické. Nikdy uvnitř kódu. | `--` → —, `...` → …, `it's` → it’s |
| Uvozovky | Podle jazyka | Uvozovky, které píše chytrá interpunkce. | viz níže |
| Kódy emoji | Zapnuto | Mění kód mezi dvojtečkami na emoji a při psaní nabízí seznam. | `:tada:` → 🎉 |
| Kontrolovat pravopis | Zapnuto | Podtrhává slova s chybou červenými tečkami. Pravým tlačítkem zobrazíte návrhy, **Naučit pravopis** nebo **Ignorovat pravopis**. | |

### Uvozovky {#quotes}

| Volba | Napsání `"citace"` dá |
|---|---|
| Podle jazyka | uvozovky jazyka Washi podle seznamu níže |
| “ ” | “citace” |
| « » | «citace» |
| „ “ | „citace“ |
| Rovné | "citace", beze změny |

**Podle jazyka** se řídí jazykem nabídek Washi (Nastavení → Jazyk), ne jazykem poznámky. Ruština, ukrajinština, francouzština, španělština, italština, portugalština, katalánština, řečtina, norština, arabština, perština a vietnamština dostanou « ». Němčina, čeština, slovenština, polština, rumunština, chorvatština, maďarština, dánština, bulharština a litevština dostanou „ “. Všechny ostatní jazyky dostanou “ ”.

### Slovníky pro kontrolu pravopisu {#spelling-dictionaries}

- **macOS** používá vlastní slovníky Macu. Slova, která naučíte, sdílí s ostatními aplikacemi na Macu.
- **Windows** používají vlastní kontrolu pravopisu Windows pro jazyky přidané v Nastavení Windows.
- **Linux** používá slovníky Hunspell z `/usr/share/hunspell` a podobných složek. Nainstalujte slovníky pro své jazyky, například `sudo apt install hunspell-de-de` nebo `sudo dnf install hunspell-de`.

Každé písmo se kontroluje ve svém jazyce, takže ruština i angličtina v jedné poznámce se zkontrolují obě.

## Snímky {#slides}

Výchozí hodnoty pro každou prezentaci. Vlastní nastavení prezentace v jejím úvodním bloku (front matter) mají přednost. Viz [Prezentace](/docs/slides/).

| Nastavení | Výchozí | Co dělá |
|---|---|---|
| Motiv | Klasický | **Klasický**, **Teplý (Gaia)** nebo **Na střed (Uncover)**: tři motivy Marpu. |
| Tmavé snímky | Vypnuto | Světlý text na tmavých snímcích. Snímek s třídou `invert` je pak světlý. |
| Velikost | 16:9 | 16:9 nebo 4:3. |
| Písmo snímků | Stejné jako text | Písmo jen pro snímky. |
| Čísla snímků | Zapnuto | Čísla v rohu každého snímku. |
| Záhlaví | prázdné | Text v horní části každého snímku. `{title}` se nahradí názvem poznámky. |
| Zápatí | prázdné | Text v dolní části každého snímku, s `{title}` jako v záhlaví. |

Příklad: Zápatí `{title} · ACME` v poznámce `Q4 review.md` zobrazí na každém snímku „Q4 review · ACME“.

## Asistent {#assistant}

| Nastavení | Výchozí | Co dělá |
|---|---|---|
| Asistent | Automaticky | Který AI nástroj použít: Claude Code, Codex, Gemini CLI nebo Ollama. **Automaticky** vezme první nalezený v počítači. |
| Model pro … | prázdné | Název modelu pro daný nástroj. Prázdné pole použije výchozí model nástroje. |

Váš text putuje jen do nástroje, který zvolíte. Viz [Asistent](/docs/assistant/).

## Soubory {#files}

| Nastavení | Co dělá |
|---|---|
| Soubory Markdown | Ukazuje, zda Washi otevírá soubory `.md` dvojitým kliknutím, a nabízí tlačítko, které z něj udělá výchozí aplikaci. Zobrazuje se v systémech, kde to Washi umí ověřit. |
| Pandoc | Ukazuje, zda je nainstalovaný Pandoc, a nabízí tlačítko k jeho stažení. Pandoc je potřeba jen pro export do EPUB, LaTeX, OpenDocument a RTF. |

## Složka s daty {#data-folder}

Nastavení, zkratky, vlastní motivy a neuložené karty se ukládají do jedné složky:

| Systém | Složka |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Obsahuje:

- `settings.json`: nastavení z této stránky.
- `keymap.json`: vaše vlastní zkratky. Viz [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: vlastní motivy.

Chcete-li začít znovu s výchozím nastavením, ukončete Washi a smažte `settings.json`. Pokud soubor nelze přečíst, Washi se spustí s výchozími hodnotami a poškozený soubor ponechá jako `settings.json.bad`.

### settings.json {#settingsjson}

Soubor můžete upravovat ručně, když je Washi zavřený. Každý klíč je nepovinný:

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

- `theme`: `"system"`, `"light"`, `"dark"` nebo název vlastního motivu.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` nebo `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` znamená volbu systému, případně Automaticky.
- `offer_default_app`: `false` skryje pruh, který nabízí otevírat soubory Markdown ve Washi.

### Samostatné nastavení pro testování {#separate-settings-for-testing}

Nastavte proměnnou prostředí `WASHI_SESSION_DIR` na jinou složku a Washi poběží s vlastním nastavením a neuloženými kartami, například když chcete vyzkoušet nové sestavení a nesáhnout přitom na svá data:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
