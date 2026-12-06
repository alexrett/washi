---
title: Postavke u Washiju: sve mogućnosti objašnjene s primjerima
description: Sve postavke u Washiju, zadane vrijednosti i što mijenjaju: tema, fontovi, veličina teksta, širina stupca, tipkanje, navodnici, slajdovi, asistent i datoteke.
nav: Postavke
h1: Postavke
lead: Sve mogućnosti u Postavkama Washija, njihove početne vrijednosti i što mijenjaju.
---

Postavke otvorite pomoću <kbd>cmd-,</kbd> ili iz izbornika Washi na Macu odnosno izbornika ☰ na Windowsima i Linuxu. Promjene se primjenjuju odmah; nema gumba za spremanje. Postavke imaju dvije stranice: **Općenito**, opisanu ovdje, i **Prečaci**, opisanu u [Tipkovničkim prečacima](/docs/shortcuts/#change-a-shortcut).

## Izgled {#appearance}

| Postavka | Zadano | Što radi |
|---|---|---|
| Tema | Sustav | **Sustav** prati svijetli ili tamni način računala. **Svijetla** i **Tamna** postavljaju jednu stalnu temu. Ovdje se pojavljuju i vlastite teme iz mape themes. |
| Jezik | Sustav | Jezik izbornika i poruka. Washi govori 34 jezika. |

<kbd>cmd-shift-l</kbd> u svakom trenutku prebacuje između svijetle i tamne teme. Kako izraditi vlastitu temu, pogledajte u [Vlastitim temama](/docs/views/#custom-themes).

## Tekst {#text}

| Postavka | Zadano | Što radi |
|---|---|---|
| Font teksta | Sustav | Font teksta bilješke. Bilo koji font instaliran na računalu. |
| Font koda | Sustavni font fiksne širine | Font blokova koda, koda u retku i načina izvornog koda. |
| Veličina teksta | 16 | Veličina teksta u točkama pri zumu od 100 %, od 10 do 32. |
| Širina stupca | 48 | Širina stupca teksta u em jedinicama, od 30 do 120. Jedan em sadrži otprilike dva znaka, pa 48 stane oko 96 znakova u redak. |

Primjer: s veličinom teksta 18 i širinom stupca 40 tekst je veći, a retci kraći, što se lakše čita na velikom zaslonu. Zumiranje (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) privremeno mijenja veličinu bilješke bez mijenjanja ovih postavki.

## Tipkanje {#typing}

| Postavka | Zadano | Što radi | Primjer |
|---|---|---|---|
| Brojevi redaka u blokovima koda | Isključeno | Numerira retke svakog bloka koda. | |
| Gornji indeks ^x^ | Uključeno | Tekst između znakova ^ prikazuje se podignuto. Pri izvozu se zapisuje kao `<sup>`. | `x^2^` → x² |
| Donji indeks ~x~ | Isključeno | Tekst između pojedinačnih tilda prikazuje se spušteno. Isprva je isključeno jer GitHub jednu `~` čita kao precrtano. | `H~2~O` → H₂O |
| Zatvaranje zagrada i navodnika | Uključeno | Upisivanje otvorene zagrade ili navodnika dodaje zatvarajući par. Ako je tekst odabran, omata ga, a `*`, `` ` `` i `~` ga oblikuju. | `(` → `()` |
| Pametna interpunkcija | Uključeno | Pretvara znakove s pisaćeg stroja u tipografske. Nikad unutar koda. | `--` → —, `...` → …, `it's` → it’s |
| Navodnici | Prema jeziku | Navodnici koje upisuje pametna interpunkcija. | vidi niže |
| Kratki kodovi emojija | Uključeno | Pretvara kôd između dvotočaka u emoji i nudi popis dok tipkate. | `:tada:` → 🎉 |
| Provjeravaj pravopis | Uključeno | Podcrtava pogrešno napisane riječi crvenim točkicama. Kliknite riječ desnom tipkom za prijedloge, **Nauči pravopis** ili **Zanemari pravopis**. | |

### Navodnici {#quotes}

| Izbor | Upisivanje `"quote"` daje |
|---|---|
| Prema jeziku | navodnike jezika Washija, prema popisu niže |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Ravni | "quote", bez promjene |

**Prema jeziku** prati jezik izbornika Washija (Postavke → Jezik), a ne jezik bilješke. Ruski, ukrajinski, francuski, španjolski, talijanski, portugalski, katalonski, grčki, norveški, arapski, perzijski i vijetnamski dobivaju « ». Njemački, češki, slovački, poljski, rumunjski, hrvatski, mađarski, danski, bugarski i litavski dobivaju „ “. Svi ostali jezici dobivaju “ ”.

### Pravopisni rječnici {#spelling-dictionaries}

- **macOS** koristi vlastite rječnike Maca. Riječi koje naučite dijele se s ostalim aplikacijama na Macu.
- **Windows** koristi vlastite provjere pravopisa sustava Windows, za jezike dodane u postavkama Windowsa.
- **Linux** koristi rječnike Hunspell iz `/usr/share/hunspell` i sličnih mapa. Instalirajte rječnike za svoje jezike, na primjer `sudo apt install hunspell-de-de` ili `sudo dnf install hunspell-de`.

Svako se pismo provjerava na svom jeziku, pa se u bilješci s ruskim i engleskim provjeravaju oba.

## Slajdovi {#slides}

Zadane vrijednosti za svaku prezentaciju. Postavke u uvodnom zaglavlju (front matter) same prezentacije imaju prednost. Pogledajte [Slajdove](/docs/slides/).

| Postavka | Zadano | Što radi |
|---|---|---|
| Tema | Klasična | **Klasična**, **Topla (Gaia)** ili **Centrirana (Uncover)**: tri Marpove teme. |
| Tamni slajdovi | Isključeno | Svijetli tekst na tamnim slajdovima. Slajd s klasom `invert` tada je svijetao. |
| Veličina | 16:9 | 16:9 ili 4:3. |
| Font slajdova | Kao tekst | Font samo za slajdove. |
| Brojevi slajdova | Uključeno | Brojevi u kutu svakog slajda. |
| Zaglavlje | prazno | Tekst na vrhu svakog slajda. `{title}` zamjenjuje se nazivom bilješke. |
| Podnožje | prazno | Tekst na dnu svakog slajda, s `{title}` kao u zaglavlju. |

Primjer: podnožje `{title} · ACME` u bilješci `Q4 review.md` prikazuje „Q4 review · ACME“ na svakom slajdu.

## Asistent {#assistant}

| Postavka | Zadano | Što radi |
|---|---|---|
| Asistent | Automatski | Koji AI alat koristiti: Claude Code, Codex, Gemini CLI ili Ollama. **Automatski** uzima prvi pronađeni na računalu. |
| Model za … | prazno | Naziv modela za taj alat. Prazno znači zadani model alata. |

Vaš tekst ide samo alatu koji odaberete. Pogledajte [Asistent](/docs/assistant/).

## Datoteke {#files}

| Postavka | Što radi |
|---|---|
| Markdown datoteke | Prikazuje otvara li Washi `.md` datoteke dvostrukim klikom, s gumbom kojim ga postavljate kao zadanu aplikaciju. Prikazuje se na sustavima na kojima Washi to može provjeriti. |
| Pandoc | Prikazuje je li Pandoc instaliran, s gumbom za preuzimanje. Pandoc je potreban samo za izvoz u EPUB, LaTeX, OpenDocument i RTF. |

## Podatkovna mapa {#data-folder}

Postavke, prečaci, vlastite teme i nespremljene kartice čuvaju se u jednoj mapi:

| Sustav | Mapa |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

U njoj su:

- `settings.json`: postavke s ove stranice.
- `keymap.json`: vaši vlastiti prečaci. Pogledajte [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: vlastite teme.

Da biste krenuli ispočetka sa zadanim postavkama, zatvorite Washi i izbrišite `settings.json`. Ako se datoteka ne može pročitati, Washi se pokreće sa zadanim postavkama i čuva oštećenu datoteku kao `settings.json.bad`.

### settings.json {#settingsjson}

Datoteku možete ručno uređivati dok je Washi zatvoren. Svaki je ključ neobavezan:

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

- `theme`: `"system"`, `"light"`, `"dark"` ili naziv vlastite teme.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` ili `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` znači izbor sustava ili Automatski.
- `offer_default_app`: `false` skriva traku koja nudi otvaranje Markdown datoteka u Washiju.

### Zasebne postavke za testiranje {#separate-settings-for-testing}

Postavite varijablu okruženja `WASHI_SESSION_DIR` na drugu mapu da biste pokrenuli Washi s vlastitim postavkama i nespremljenim karticama, primjerice da isprobate novu verziju bez diranja svojih:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
