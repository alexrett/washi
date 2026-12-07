---
title: Scrivere in Markdown con Washi: sintassi ed esempi
description: Cosa digitare in Washi per titoli, elenchi, attività, tabelle, codice, formule, diagrammi, link, link wiki, immagini, note a piè di pagina e avvisi.
nav: Scrivere in Markdown
h1: Scrivere in Markdown
lead: Scrivi in Markdown e Washi formatta il testo mentre digiti. Il file conserva il Markdown, così ogni altra app può leggerlo.
---

## Come funziona {#how-it-works}

Washi non ha un'anteprima separata. Quando digiti `## ` all'inizio di una riga, la riga diventa subito un titolo. Quando chiudi `**grassetto**`, gli asterischi spariscono e la parola diventa in grassetto. Un solo <kbd>cmd-z</kbd> riporta il testo letterale, se volevi gli asterischi.

Puoi anche formattare con le abbreviazioni e il menu Formato, senza digitare Markdown. Per vedere e modificare il Markdown grezzo, premi <kbd>cmd-/</kbd> per la [modalità sorgente](/docs/views/#source-mode).

## Testo {#text}

| Digiti | Ottieni | Oppure premi |
|---|---|---|
| `**bold**` | **grassetto** | <kbd>cmd-b</kbd> |
| `*italic*` | *corsivo* | <kbd>cmd-i</kbd> |
| `~~struck~~` | barrato | <kbd>cmd-shift-x</kbd> |
| un apice inverso per lato | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | evidenziato | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (apice) | |
| `H~2~O` | H₂O (pedice, se attivato nelle Impostazioni) | |
| `[Washi](https://washi.malikov.tech)` | un link | <kbd>cmd-k</kbd> |

Con del testo selezionato, digitare `*`, `` ` `` o `~` racchiude la selezione in quel segno. Anche parentesi e virgolette racchiudono la selezione.

<kbd>shift-enter</kbd> va a capo all'interno dello stesso paragrafo.

## Titoli {#headings}

Digita da uno a sei `#` e uno spazio all'inizio di una riga:

```markdown
# Titolo 1
## Titolo 2
### Titolo 3
```

Oppure premi da <kbd>cmd-1</kbd> a <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> riporta un titolo a testo normale. I titoli compaiono nella Struttura della barra laterale (<kbd>cmd-shift-2</kbd>); fai clic su uno per andarci.

## Elenchi e attività {#lists-and-tasks}

| Digiti all'inizio di una riga | Ottieni |
|---|---|
| `- ` o `* ` o `+ ` | un elenco puntato |
| `1. ` | un elenco numerato |
| `[ ] ` o `- [ ] ` | un'attività da fare |
| `[x] ` | un'attività completata |
| `> ` | una citazione |
| `---` e <kbd>enter</kbd> | una linea orizzontale |

- <kbd>tab</kbd> aumenta il rientro di una voce dell'elenco, <kbd>shift-tab</kbd> lo riduce.
- <kbd>enter</kbd> su una voce vuota termina l'elenco.
- Fai clic su una casella di controllo per spuntarla.
- Abbreviazioni del menu Formato: elenco puntato <kbd>cmd-alt-u</kbd>, elenco numerato <kbd>cmd-alt-o</kbd>, elenco di attività <kbd>cmd-alt-x</kbd>, citazione <kbd>cmd-alt-q</kbd>.

## Avvisi {#alerts}

Gli avvisi in stile GitHub sono citazioni con un'etichetta nella prima riga:

```markdown
> [!TIP]
> Premi Esc per uscire dalla modalità macchina da scrivere.
```

Le etichette sono `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` e `[!CAUTION]`. Ognuna ha il suo colore.

## Tabelle {#tables}

Digita una riga di intestazione e premi <kbd>enter</kbd>:

```markdown
| Nome | Prezzo |
```

Washi crea una tabella con quell'intestazione e una riga vuota. Oppure inseriscine una con <kbd>cmd-alt-t</kbd>. Poi:

- <kbd>tab</kbd> e <kbd>shift-tab</kbd> spostano tra le celle. <kbd>tab</kbd> nell'ultima cella aggiunge una riga.
- <kbd>cmd-alt-up</kbd> e <kbd>cmd-alt-down</kbd> inseriscono una riga sopra o sotto.
- <kbd>cmd-alt-left</kbd> e <kbd>cmd-alt-right</kbd> inseriscono una colonna a sinistra o a destra.
- <kbd>cmd-alt-backspace</kbd> elimina la riga o la colonna.
- La maniglia accanto a una riga o sopra una colonna apre un menu: inserimento, eliminazione e allineamento della colonna.
- <kbd>cmd-enter</kbd> esce dalla tabella e va alla riga successiva.

Le celle copiate da Excel, Numbers o Google Sheets vengono incollate come tabella.

## Codice {#code}

Digita tre apici inversi e il linguaggio, poi <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Oppure premi <kbd>cmd-alt-c</kbd>. Il codice viene colorato secondo il suo linguaggio. Con il cursore in un blocco di codice, nell'angolo compare un pulsante per il linguaggio. I numeri di riga si attivano nelle [Impostazioni](/docs/settings/#typing).

Per uscire da un blocco di codice, premi <kbd>enter</kbd> sulla sua ultima riga vuota, oppure la freccia giù alla fine della nota.

## Formule {#math}

Le formule usano la sintassi LaTeX e sono disegnate con KaTeX:

```markdown
In linea: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> inserisce un blocco matematico. La chimica funziona con `\ce{…}`, ad esempio `$\ce{H2O}$`.

## Diagrammi {#diagrams}

I blocchi di codice Mermaid vengono disegnati come diagrammi:

````markdown
```mermaid
graph LR
  Idea --> Bozza --> Fatto
```
````

Funzionano diagrammi di flusso, diagrammi di sequenza, diagrammi di Gantt, grafici a torta e gli altri tipi di Mermaid.

## Link {#links}

- Seleziona del testo e premi <kbd>cmd-k</kbd> per aggiungere un link. Con il cursore in un link, un piccolo pannello ne mostra l'indirizzo; <kbd>cmd-k</kbd> lo apre per modificarlo.
- Fai <kbd>cmd|ctrl</kbd>-clic su un link, oppure posiziona il cursore al suo interno e premi <kbd>cmd-enter</kbd>, per seguirlo.
- I link ad altre note sono relativi alla nota: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` apre la nota a quel titolo. `[Ideas](ideas)` trova `ideas.md`.
- `[Up](#top)` porta a un titolo nella stessa nota.
- I link ad altri file li aprono nelle rispettive app.

### Link wiki {#wiki-links}

Scrivi il nome di una nota tra doppie parentesi quadre per collegarla da qualsiasi punto della cartella:

```markdown
Vedi [[Piano]], [[Piano#Passo 2]] o [[Piano|il piano]].
```

Digitando `[[` compare l'elenco delle note della cartella. Se nessuna nota ha quel nome, seguire il link la crea. Le esportazioni trasformano i link wiki in link normali.

## Immagini {#pictures}

```markdown
![Un gatto sulla tastiera](assets/cat.jpg)
```

- Trascina un'immagine su una nota: viene copiata in una cartella `assets` accanto alla nota e collegata.
- Oppure scegli Formato → Immagine… per selezionarne una: viene inserita nel punto del cursore e copiata in `assets` allo stesso modo.
- Fai clic su un'immagine per impostarne la dimensione (Originale, oppure dal 25 al 100% della colonna) e la descrizione.
- Un'immagine dal web si può salvare in `assets` con **Salva in assets**, così la nota funziona anche offline.

## Note a piè di pagina e indice {#footnotes-and-contents}

```markdown
Washi salva file semplici.[^1]

[^1]: Markdown, per la precisione.
```

Una riga con `[TOC]` mostra un indice costruito dai titoli.

## HTML {#html}

L'HTML usato nei file README viene mostrato come su GitHub: `<p align="center">`, `<img width="200">`, `<details>` e `<summary>`, `<kbd>`, `<b>`, `<br>`, link e tabelle. `<video>`, `<audio>` e `<iframe>` compaiono come schede che si aprono con un clic. Fai clic su un blocco HTML per modificarne il sorgente.

## Aiuti alla digitazione {#typing-help}

Ognuno di questi si può disattivare nelle [Impostazioni](/docs/settings/#typing).

| Funzione | Esempio |
|---|---|
| Chiudi parentesi e virgolette | `(` aggiunge `)`; `"` aggiunge la virgoletta di chiusura |
| Punteggiatura intelligente | `--` diventa —, `...` diventa …, `"text"` diventa “text” |
| Codici brevi emoji | `:smile:` diventa 😄; digitando `:sm` compare un elenco |
| Ortografia | le parole errate hanno puntini rossi; fai clic destro per i suggerimenti |

La punteggiatura intelligente non modifica mai il testo all'interno del codice.

## Menu contestuale {#right-click-menu}

Fai clic destro in qualsiasi punto della pagina per i comandi che servono mentre scrivi:

- su una parola errata, prima i suggerimenti ortografici, poi **Impara ortografia** e **Ignora ortografia**;
- Taglia, Copia, Incolla e Incolla come testo semplice;
- **Formato**: grassetto, corsivo, barrato, evidenziato, codice in linea e link;
- **Stile paragrafo**: testo normale, titoli da 1 a 6, citazione ed elenchi;
- **Inserisci**: tabella, immagine, blocco di codice, blocco matematico e linea orizzontale;
- **Tabella**, dentro una tabella: aggiungere righe e colonne, o eliminare la riga o la colonna in cui si trova il cursore.

Il clic destro non sposta il cursore: il comando agisce sulla selezione, oppure inserisce nel punto del cursore.

## Incollare {#pasting}

- Il testo copiato da Word, Google Docs, Pages o da una pagina web viene incollato come Markdown pulito.
- <kbd>cmd-shift-v</kbd> incolla come testo semplice, senza formattazione.
- Copiando da Washi, le altre app ricevono testo formattato.
