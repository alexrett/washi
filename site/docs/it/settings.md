---
title: Impostazioni di Washi: ogni opzione spiegata con esempi
description: Ogni impostazione di Washi, il valore predefinito e l'effetto: tema, font, dimensione testo, colonna, digitazione, virgolette, diapositive, assistente, file.
nav: Impostazioni
h1: Impostazioni
lead: Ogni opzione delle Impostazioni di Washi, il suo valore iniziale e cosa cambia.
---

Apri le Impostazioni con <kbd>cmd-,</kbd>, oppure dal menu Washi su Mac e dal menu ☰ su Windows e Linux. Le modifiche si applicano subito; non c'è un pulsante Salva. Le Impostazioni hanno due pagine: **Generali**, descritta qui, e **Abbreviazioni**, descritta in [Abbreviazioni da tastiera](/docs/shortcuts/#change-a-shortcut).

## Aspetto {#appearance}

| Impostazione | Predefinito | Cosa fa |
|---|---|---|
| Tema | Sistema | **Sistema** segue la modalità chiara o scura del computer. **Chiaro** e **Scuro** ne fissano una. Qui compaiono anche i temi personalizzati della cartella dei temi. |
| Lingua | Sistema | La lingua di menu e messaggi. Washi parla 34 lingue. |

<kbd>cmd-shift-l</kbd> passa in qualsiasi momento dal tema chiaro a quello scuro. Per creare un tema tutto tuo, vedi [Temi personalizzati](/docs/views/#custom-themes).

## Testo {#text}

| Impostazione | Predefinito | Cosa fa |
|---|---|---|
| Font del testo | Sistema | Il font del testo della nota. Qualsiasi font installato sul computer. |
| Font del codice | Monospaziato di sistema | Il font dei blocchi di codice, del codice in linea e della modalità sorgente. |
| Dimensione testo | 16 | La dimensione del testo in punti con zoom al 100%, da 10 a 32. |
| Larghezza colonna | 48 | La larghezza della colonna di testo in em, da 30 a 120. Un em contiene circa due caratteri, quindi 48 corrisponde a circa 96 caratteri per riga. |

Esempio: con Dimensione testo 18 e Larghezza colonna 40, il testo è più grande e le righe più corte, il che è più facile da leggere su uno schermo grande. Lo zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) cambia la dimensione della nota solo per il momento, senza toccare queste impostazioni.

## Digitazione {#typing}

| Impostazione | Predefinito | Cosa fa | Esempio |
|---|---|---|---|
| Numeri di riga nei blocchi di codice | Disattivato | Numera le righe di ogni blocco di codice. | |
| Apice ^x^ | Attivato | Il testo tra due accenti circonflessi viene mostrato in alto. Le esportazioni lo scrivono come `<sup>`. | `x^2^` → x² |
| Pedice ~x~ | Disattivato | Il testo tra due tilde singole viene mostrato in basso. Disattivato all'inizio perché GitHub legge una singola `~` come barrato. | `H~2~O` → H₂O |
| Chiudi parentesi e virgolette | Attivato | Digitando una parentesi o una virgoletta di apertura viene aggiunta quella di chiusura. Con del testo selezionato, lo racchiude, e `*`, `` ` `` e `~` lo formattano. | `(` → `()` |
| Punteggiatura intelligente | Attivato | Trasforma i segni dattilografici in segni tipografici. Mai all'interno del codice. | `--` → —, `...` → …, `it's` → it’s |
| Virgolette | In base alla lingua | Le virgolette inserite dalla punteggiatura intelligente. | vedi sotto |
| Codici brevi emoji | Attivato | Trasforma un codice tra due punti in un'emoji e mostra un elenco mentre digiti. | `:tada:` → 🎉 |
| Controlla ortografia | Attivato | Sottolinea le parole errate con puntini rossi. Fai clic destro su una per i suggerimenti, **Impara ortografia** o **Ignora ortografia**. | |

### Virgolette {#quotes}

| Scelta | Digitando `"quote"` ottieni |
|---|---|
| In base alla lingua | le virgolette della lingua di Washi, secondo l'elenco qui sotto |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Dritte | "quote", invariato |

**In base alla lingua** segue la lingua dei menu di Washi (Impostazioni → Lingua), non la lingua della nota. Russo, ucraino, francese, spagnolo, italiano, portoghese, catalano, greco, norvegese, arabo, persiano e vietnamita usano « ». Tedesco, ceco, slovacco, polacco, rumeno, croato, ungherese, danese, bulgaro e lituano usano „ “. Tutte le altre lingue usano “ ”.

### Dizionari ortografici {#spelling-dictionaries}

- **macOS** usa i dizionari del Mac. Le parole che impari sono condivise con le altre app per Mac.
- **Windows** usa i correttori ortografici di Windows, per le lingue aggiunte nelle Impostazioni di Windows.
- **Linux** usa i dizionari Hunspell di `/usr/share/hunspell` e cartelle simili. Installa quelli per le tue lingue, ad esempio `sudo apt install hunspell-de-de` o `sudo dnf install hunspell-de`.

Ogni sistema di scrittura viene controllato nella propria lingua, quindi russo e inglese nella stessa nota vengono controllati entrambi.

## Diapositive {#slides}

Valori predefiniti per ogni presentazione. Le impostazioni proprie di una presentazione, nel suo front matter, hanno la precedenza. Vedi [Diapositive](/docs/slides/).

| Impostazione | Predefinito | Cosa fa |
|---|---|---|
| Tema | Classico | **Classico**, **Caldo (Gaia)** o **Centrato (Uncover)**: i tre temi di Marp. |
| Diapositive scure | Disattivato | Testo chiaro su diapositive scure. Una diapositiva con la classe `invert` diventa allora chiara. |
| Formato | 16:9 | 16:9 o 4:3. |
| Font delle diapositive | Come il testo | Un font solo per le diapositive. |
| Numeri delle diapositive | Attivato | Numeri nell'angolo di ogni diapositiva. |
| Intestazione | vuoto | Testo in cima a ogni diapositiva. `{title}` viene sostituito dal nome della nota. |
| Piè di pagina | vuoto | Testo in fondo a ogni diapositiva, con `{title}` come nell'intestazione. |

Esempio: il piè di pagina `{title} · ACME` in una nota chiamata `Q4 review.md` mostra “Q4 review · ACME” su ogni diapositiva.

## Assistente {#assistant}

| Impostazione | Predefinito | Cosa fa |
|---|---|---|
| Assistente | Automatico | Quale strumento di IA usare: Claude Code, Codex, Gemini CLI o Ollama. **Automatico** sceglie il primo trovato sul computer. |
| Modello per … | vuoto | Il nome di un modello per quello strumento. Se vuoto, si usa il modello predefinito dello strumento. |

Il tuo testo viene inviato solo allo strumento che scegli. Vedi [Assistente](/docs/assistant/).

## File {#files}

| Impostazione | Cosa fa |
|---|---|
| File Markdown | Mostra se Washi apre i file `.md` con un doppio clic, con un pulsante per renderla l'app predefinita. Compare sui sistemi in cui Washi può verificarlo. |
| Pandoc | Mostra se Pandoc è installato, con un pulsante per scaricarlo. Pandoc serve solo per esportare in EPUB, LaTeX, OpenDocument e RTF. |

## Cartella dei dati {#data-folder}

Impostazioni, abbreviazioni, temi personalizzati e schede non salvate sono conservati in un'unica cartella:

| Sistema | Cartella |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Al suo interno:

- `settings.json`: le impostazioni di questa pagina.
- `keymap.json`: le tue abbreviazioni. Vedi [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: i temi personalizzati.

Per ripartire con le impostazioni predefinite, esci da Washi ed elimina `settings.json`. Se il file non si può leggere, Washi parte con i valori predefiniti e conserva il file danneggiato come `settings.json.bad`.

### settings.json {#settingsjson}

Il file si può modificare a mano mentre Washi è chiuso. Ogni chiave è facoltativa:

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

- `theme`: `"system"`, `"light"`, `"dark"` o il nome di un tema personalizzato.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` o `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` indica la scelta del sistema oppure Automatico.
- `offer_default_app`: `false` nasconde la barra che propone di aprire i file Markdown con Washi.

### Impostazioni separate per i test {#separate-settings-for-testing}

Imposta la variabile d'ambiente `WASHI_SESSION_DIR` su un'altra cartella per avviare Washi con impostazioni e schede non salvate proprie, ad esempio per provare una nuova build senza toccare le tue:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
