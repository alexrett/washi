---
title: A Washi beállításai: minden lehetőség példákkal
description: A Washi összes beállítása, az alapértéke és a hatása: téma, betűtípusok, szövegméret, hasábszélesség, gépelési segítség, idézőjelek, diák, asszisztens, fájlok.
nav: Beállítások
h1: Beállítások
lead: A Washi Beállításainak összes lehetősége, a kezdeti értékük és a hatásuk.
---

A Beállításokat a <kbd>cmd-,</kbd> billentyűparanccsal nyithatja meg, Macen a Washi menüből, Windowson és Linuxon pedig a ☰ menüből. A módosítások azonnal érvénybe lépnek; nincs Mentés gomb. A Beállításoknak két oldala van: az **Általános**, amelyet itt mutatunk be, és a **Billentyűparancsok**, amelyről a [Billentyűparancsok](/docs/shortcuts/#change-a-shortcut) oldal szól.

## Megjelenés {#appearance}

| Beállítás | Alapérték | Mire szolgál |
|---|---|---|
| Téma | Rendszer | A **Rendszer** a számítógép világos vagy sötét módját követi. A **Világos** és a **Sötét** rögzíti az egyiket. A themes mappában lévő egyéni témák is itt jelennek meg. |
| Nyelv | Rendszer | A menük és üzenetek nyelve. A Washi 34 nyelven beszél. |

A <kbd>cmd-shift-l</kbd> bármikor vált a világos és a sötét téma között. Saját téma készítéséről az [Egyéni témák](/docs/views/#custom-themes) rész szól.

## Szöveg {#text}

| Beállítás | Alapérték | Mire szolgál |
|---|---|---|
| Szöveg betűtípusa | Rendszer | A jegyzet szövegének betűtípusa. Bármely, a számítógépen telepített betűtípus lehet. |
| Kód betűtípusa | Rendszer (fix szélességű) | A kódblokkok, a soron belüli kód és a forrásmód betűtípusa. |
| Szövegméret | 16 | A szöveg mérete pontban, 100%-os nagyításnál, 10 és 32 között. |
| Hasábszélesség | 48 | A szöveghasáb szélessége em-ben, 30 és 120 között. Egy em nagyjából két karakternyi, így 48-nál kb. 96 karakter fér egy sorba. |

Példa: 18-as szövegmérettel és 40-es hasábszélességgel a szöveg nagyobb, a sorok pedig rövidebbek, ami nagy képernyőn könnyebben olvasható. A nagyítás (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) csak ideiglenesen változtatja meg a jegyzet méretét, ezeket a beállításokat nem módosítja.

## Gépelés {#typing}

| Beállítás | Alapérték | Mire szolgál | Példa |
|---|---|---|---|
| Sorszámok a kódblokkokban | Ki | Minden kódblokk sorait megszámozza. | |
| Felső index ^x^ | Be | A kalapjelek közötti szöveg megemelve jelenik meg. Exportáláskor `<sup>` lesz belőle. | `x^2^` → x² |
| Alsó index ~x~ | Ki | Az egyszeres hullámjelek közötti szöveg lesüllyesztve jelenik meg. Kezdetben ki van kapcsolva, mert a GitHub az önálló `~` jelet áthúzásnak olvassa. | `H~2~O` → H₂O |
| Zárójelek és idézőjelek bezárása | Be | Nyitó zárójel vagy idézőjel beírásakor a záró párja is bekerül. Kijelölt szövegnél körbeveszi a szöveget, a `*`, a `` ` `` és a `~` pedig formázza. | `(` → `()` |
| Intelligens írásjelek | Be | Az írógépes jeleket tipográfiaiakra cseréli. Kódban soha. | `--` → —, `...` → …, `it's` → it’s |
| Idézőjelek | Nyelv szerint | Az intelligens írásjelek által használt idézőjelek. | lásd alább |
| Emoji-rövidkódok | Be | A kettőspontok közé írt kódot emojivá alakítja, és gépelés közben listát kínál. | `:tada:` → 🎉 |
| Helyesírás-ellenőrzés | Be | A hibásan írt szavakat piros pontokkal húzza alá. Jobb kattintásra javaslatok, valamint a **Helyesírás megtanulása** és a **Helyesírás figyelmen kívül hagyása** jelenik meg. | |

### Idézőjelek {#quotes}

| Választás | A `"idézet"` begépelésének eredménye |
|---|---|
| Nyelv szerint | a Washi nyelvének idézőjelei, az alábbi lista szerint |
| “ ” | “idézet” |
| « » | «idézet» |
| „ “ | „idézet“ |
| Egyenes | "idézet", változatlanul |

A **Nyelv szerint** a Washi menüinek nyelvét követi (Beállítások → Nyelv), nem a jegyzetét. Az orosz, ukrán, francia, spanyol, olasz, portugál, katalán, görög, norvég, arab, perzsa és vietnami nyelv « » jeleket kap. A német, cseh, szlovák, lengyel, román, horvát, magyar, dán, bolgár és litván „ “ jeleket kap. Minden más nyelv “ ” jeleket kap.

### Helyesírási szótárak {#spelling-dictionaries}

- **macOS** alatt a Mac saját szótárai működnek. A megtanított szavakat a többi Mac-alkalmazás is ismeri.
- **Windows** alatt a Windows saját helyesírás-ellenőrzői működnek, a Windows beállításaiban hozzáadott nyelvekhez.
- **Linux** alatt a `/usr/share/hunspell` és hasonló mappákban lévő Hunspell-szótárak működnek. Telepítse a nyelveinek megfelelőket, például: `sudo apt install hunspell-de-de` vagy `sudo dnf install hunspell-de`.

Minden írásrendszert a saját nyelvén ellenőriz, így egy jegyzetben az orosz és az angol szöveg is ellenőrzésre kerül.

## Diák {#slides}

Alapértékek minden diavetítéshez. A bemutató front matterében megadott saját beállítások az erősebbek. Lásd: [Diák](/docs/slides/).

| Beállítás | Alapérték | Mire szolgál |
|---|---|---|
| Téma | Klasszikus | **Klasszikus**, **Meleg (Gaia)** vagy **Középre igazított (Uncover)**: a Marp három témája. |
| Sötét diák | Ki | Világos szöveg sötét diákon. Ilyenkor az `invert` osztályú dia világos. |
| Méret | 16:9 | 16:9 vagy 4:3. |
| Diák betűtípusa | Mint a szövegé | Csak a diákhoz használt betűtípus. |
| Diaszámok | Be | Számok minden dia sarkában. |
| Élőfej | üres | Szöveg minden dia tetején. A `{title}` helyére a jegyzet neve kerül. |
| Élőláb | üres | Szöveg minden dia alján, a `{title}` itt is úgy működik, mint az élőfejben. |

Példa: a `{title} · ACME` élőláb egy `Q4 review.md` nevű jegyzetben minden dián ezt mutatja: „Q4 review · ACME”.

## Asszisztens {#assistant}

| Beállítás | Alapérték | Mire szolgál |
|---|---|---|
| Asszisztens | Automatikus | Melyik MI-eszközt használja: Claude Code, Codex, Gemini CLI vagy Ollama. Az **Automatikus** az elsőt választja, amelyet a számítógépen talál. |
| Modell: … | üres | Modellnév az adott eszközhöz. Üresen az eszköz saját alapértelmezett modellje működik. |

A szöveg csak a kiválasztott eszközhöz kerül. Lásd: [Asszisztens](/docs/assistant/).

## Fájlok {#files}

| Beállítás | Mire szolgál |
|---|---|
| Markdown-fájlok | Mutatja, hogy a Washi nyitja-e meg dupla kattintásra a `.md` fájlokat, és egy gombbal alapértelmezett alkalmazássá teheti. Azokon a rendszereken jelenik meg, ahol a Washi ezt ellenőrizni tudja. |
| Pandoc | Mutatja, hogy telepítve van-e a Pandoc, és egy gombbal letöltheti. A Pandoc csak az EPUB, LaTeX, OpenDocument és RTF exportáláshoz kell. |

## Adatmappa {#data-folder}

A beállítások, a billentyűparancsok, az egyéni témák és a mentetlen lapok egy mappában tárolódnak:

| Rendszer | Mappa |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

A mappa tartalma:

- `settings.json`: az ezen az oldalon leírt beállítások.
- `keymap.json`: a saját billentyűparancsok. Lásd: [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: az egyéni témák.

Ha az alapbeállításokkal szeretné újrakezdeni, lépjen ki a Washiból, és törölje a `settings.json` fájlt. Ha a fájl nem olvasható, a Washi az alapbeállításokkal indul, a hibás fájlt pedig `settings.json.bad` néven megőrzi.

### settings.json {#settingsjson}

A fájl kézzel is szerkeszthető, amíg a Washi be van zárva. Minden kulcs elhagyható:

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

- `theme`: `"system"`, `"light"`, `"dark"` vagy egy egyéni téma neve.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` vagy `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: a `null` a rendszer választását, illetve az Automatikus értéket jelenti.
- `offer_default_app`: a `false` elrejti azt a sávot, amely felajánlja, hogy a Washi nyissa meg a Markdown-fájlokat.

### Külön beállítások teszteléshez {#separate-settings-for-testing}

Ha a `WASHI_SESSION_DIR` környezeti változót egy másik mappára állítja, a Washi saját beállításokkal és mentetlen lapokkal fut, például ha egy új buildet szeretne kipróbálni a sajátjai érintése nélkül:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
