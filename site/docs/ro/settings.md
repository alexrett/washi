---
title: Configurările Washi: fiecare opțiune explicată cu exemple
description: Toate configurările Washi, valorile implicite și ce schimbă: tema, fonturile, textul, coloana, ajutorul la tastare, ghilimelele, diapozitive, asistent, fișiere.
nav: Configurări
h1: Configurări
lead: Fiecare opțiune din Configurările Washi, valoarea ei inițială și ce schimbă.
---

Deschide Configurările cu <kbd>cmd-,</kbd> sau din meniul Washi pe Mac și din meniul ☰ pe Windows și Linux. Modificările se aplică imediat; nu există un buton de salvare. Configurările au două pagini: **Generale**, descrisă aici, și **Scurtături**, descrisă în [Scurtături de la tastatură](/docs/shortcuts/#change-a-shortcut).

## Aspect {#appearance}

| Configurare | Implicit | Ce face |
|---|---|---|
| Temă | Sistem | **Sistem** urmează modul luminos sau întunecat al computerului. **Luminoasă** și **Întunecată** fixează unul dintre ele. Aici apar și temele personalizate din dosarul themes. |
| Limbă | Sistem | Limba meniurilor și a mesajelor. Washi vorbește 34 de limbi. |

<kbd>cmd-shift-l</kbd> comută oricând între luminos și întunecat. Ca să-ți faci propria temă, vezi [Teme personalizate](/docs/views/#custom-themes).

## Text {#text}

| Configurare | Implicit | Ce face |
|---|---|---|
| Font text | Sistem | Fontul textului din notiță. Orice font instalat pe computer. |
| Font cod | Monospațiat de sistem | Fontul blocurilor de cod, al codului în linie și al modului sursă. |
| Dimensiune text | 16 | Dimensiunea textului în puncte la zoom 100%, de la 10 la 32. |
| Lățime coloană | 48 | Lățimea coloanei de text în em, de la 30 la 120. Un em cuprinde cam două caractere, așa că la 48 încap cam 96 de caractere pe rând. |

Exemplu: cu Dimensiune text 18 și Lățime coloană 40, textul e mai mare și rândurile mai scurte, ceea ce se citește mai ușor pe un ecran mare. Zoomul (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) schimbă dimensiunea notiței pe moment, fără să modifice aceste configurări.

## Tastare {#typing}

| Configurare | Implicit | Ce face | Exemplu |
|---|---|---|---|
| Numere de linie în blocurile de cod | Dezactivat | Numerotează rândurile fiecărui bloc de cod. | |
| Exponent ^x^ | Activat | Textul dintre două căciulițe este afișat ridicat. La export se scrie ca `<sup>`. | `x^2^` → x² |
| Indice ~x~ | Dezactivat | Textul dintre două tilde simple este afișat coborât. Dezactivat inițial, pentru că GitHub citește un singur `~` ca tăiat. | `H~2~O` → H₂O |
| Închide parantezele și ghilimelele | Activat | Când tastezi o paranteză sau ghilimele de deschidere, se adaugă și cele de închidere. Cu text selectat, îl încadrează, iar `*`, `` ` `` și `~` îl formatează. | `(` → `()` |
| Punctuație inteligentă | Activat | Transformă semnele de mașină de scris în semne tipografice. Niciodată în cod. | `--` → —, `...` → …, `it's` → it’s |
| Ghilimele | După limbă | Ghilimelele pe care le pune punctuația inteligentă. | vezi mai jos |
| Coduri scurte emoji | Activat | Transformă un cod dintre două puncte în emoji și oferă o listă pe măsură ce tastezi. | `:tada:` → 🎉 |
| Verifică ortografia | Activat | Subliniază cuvintele greșite cu puncte roșii. Dă clic dreapta pe unul pentru sugestii, **Învață ortografia** sau **Ignoră ortografia**. | |

### Ghilimele {#quotes}

| Opțiune | Tastarea lui `"citat"` dă |
|---|---|
| După limbă | ghilimelele limbii Washi, după lista de mai jos |
| “ ” | “citat” |
| « » | «citat» |
| „ “ | „citat“ |
| Drepte | "citat", neschimbat |

**După limbă** urmează limba meniurilor Washi (Configurări → Limbă), nu limba notiței. Rusa, ucraineana, franceza, spaniola, italiana, portugheza, catalana, greaca, norvegiana, araba, persana și vietnameza primesc « ». Germana, ceha, slovaca, polona, româna, croata, maghiara, daneza, bulgara și lituaniana primesc „ “. Toate celelalte limbi primesc “ ”.

### Dicționare de ortografie {#spelling-dictionaries}

- **macOS** folosește dicționarele Mac-ului. Cuvintele pe care le înveți sunt comune cu celelalte aplicații Mac.
- **Windows** folosește verificatoarele ortografice ale Windows, pentru limbile adăugate în Setările Windows.
- **Linux** folosește dicționarele Hunspell din `/usr/share/hunspell` și din dosare similare. Instalează-le pe cele pentru limbile tale, de exemplu `sudo apt install hunspell-de-de` sau `sudo dnf install hunspell-de`.

Fiecare sistem de scriere este verificat în limba lui, așa că rusa și engleza din aceeași notiță sunt verificate amândouă.

## Diapozitive {#slides}

Valori implicite pentru orice prezentare. Configurările proprii ale unei prezentări, din front matter, au prioritate. Vezi [Diapozitive](/docs/slides/).

| Configurare | Implicit | Ce face |
|---|---|---|
| Temă | Clasică | **Clasică**, **Caldă (Gaia)** sau **Centrată (Uncover)**: cele trei teme Marp. |
| Diapozitive întunecate | Dezactivat | Text deschis pe diapozitive întunecate. Un diapozitiv cu clasa `invert` devine atunci luminos. |
| Dimensiune | 16:9 | 16:9 sau 4:3. |
| Fontul diapozitivelor | Ca textul | Un font doar pentru diapozitive. |
| Numerele diapozitivelor | Activat | Numere în colțul fiecărui diapozitiv. |
| Antet | gol | Text în partea de sus a fiecărui diapozitiv. `{title}` este înlocuit cu numele notiței. |
| Subsol | gol | Text în partea de jos a fiecărui diapozitiv, cu `{title}` ca în antet. |

Exemplu: subsolul `{title} · ACME` într-o notiță numită `Q4 review.md` afișează „Q4 review · ACME” pe fiecare diapozitiv.

## Asistent {#assistant}

| Configurare | Implicit | Ce face |
|---|---|---|
| Asistent | Automat | Ce instrument AI se folosește: Claude Code, Codex, Gemini CLI sau Ollama. **Automat** îl ia pe primul găsit pe computer. |
| Model pentru … | gol | Numele unui model pentru acel instrument. Gol înseamnă modelul implicit al instrumentului. |

Textul tău ajunge doar la instrumentul pe care îl alegi. Vezi [Asistent](/docs/assistant/).

## Fișiere {#files}

| Configurare | Ce face |
|---|---|
| Fișiere Markdown | Arată dacă Washi deschide fișierele `.md` la dublu clic, cu un buton care îl face aplicația implicită. Apare pe sistemele unde Washi poate verifica acest lucru. |
| Pandoc | Arată dacă Pandoc este instalat, cu un buton pentru descărcare. Pandoc este necesar doar pentru exportul în EPUB, LaTeX, OpenDocument și RTF. |

## Dosarul de date {#data-folder}

Configurările, scurtăturile, temele personalizate și filele nesalvate sunt păstrate într-un singur dosar:

| Sistem | Dosar |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

În el:

- `settings.json`: configurările de pe această pagină.
- `keymap.json`: scurtăturile tale. Vezi [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: temele personalizate.

Ca să o iei de la capăt cu configurările implicite, închide Washi și șterge `settings.json`. Dacă fișierul nu poate fi citit, Washi pornește cu valorile implicite și păstrează fișierul stricat ca `settings.json.bad`.

### settings.json {#settingsjson}

Fișierul poate fi editat de mână cât timp Washi este închis. Toate cheile sunt opționale:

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

- `theme`: `"system"`, `"light"`, `"dark"` sau numele unei teme personalizate.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` sau `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` înseamnă alegerea sistemului sau Automat.
- `offer_default_app`: `false` ascunde bara care propune deschiderea fișierelor Markdown cu Washi.

### Configurări separate pentru teste {#separate-settings-for-testing}

Setează variabila de mediu `WASHI_SESSION_DIR` la alt dosar ca să rulezi Washi cu configurări și file nesalvate proprii, de exemplu ca să încerci o versiune nouă fără să-ți atingi configurările:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
