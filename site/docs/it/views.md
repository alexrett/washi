---
title: Washi: sorgente, concentrazione, macchina da scrivere, temi
description: Come funzionano in Washi le modalità sorgente, concentrazione e macchina da scrivere, la barra laterale, lo zoom e la barra di stato, e come creare un tema.
nav: Viste e temi
h1: Viste e temi
lead: Modi diversi di guardare una nota: formattata o grezza, con tutto intorno o senza niente, chiara o scura.
---

## La finestra {#the-window}

- **Le schede** in alto: una per ogni nota aperta.
- **La barra laterale** a sinistra, con tre schede: **File** (<kbd>cmd-shift-1</kbd>), **Struttura** (<kbd>cmd-shift-2</kbd>) e **Cerca** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> la mostra o la nasconde. Trascinane il bordo per cambiarne la larghezza.
- **La nota** al centro, in una colonna larga quanto indicato nell'impostazione [Larghezza colonna](/docs/settings/#text).
- **La barra di stato** in basso: se la nota è salvata, il numero di parole, caratteri e frasi, il tempo di lettura e i pulsanti per la modalità sorgente, la modalità macchina da scrivere, il tema e l'assistente.
- **L'assistente** a destra, quando è aperto (<kbd>cmd-shift-a</kbd>).

## Modalità sorgente {#source-mode}

<kbd>cmd-/</kbd> mostra la nota come Markdown grezzo, con ogni `#`, `*` e `|` visibile. Premilo di nuovo per tornare alla vista formattata. Mentre è attiva, la barra di stato indica **sorgente**.

La modalità sorgente vale per singola scheda: le altre note restano formattate. Le abbreviazioni di formattazione e il menu Formato funzionano solo nella vista formattata.

I file che non sono Markdown, come HTML, JSON o codice sorgente, si aprono sempre in modalità sorgente. Washi non li riscrive mai come Markdown.

## Modalità macchina da scrivere {#typewriter-mode}

<kbd>f9</kbd> attiva e disattiva la modalità macchina da scrivere. Si trova anche in Vista → Modalità macchina da scrivere e in un pulsante della barra di stato.

In modalità macchina da scrivere:

- la riga su cui scrivi resta al centro della finestra, come su una macchina da scrivere;
- le schede, la barra laterale, la barra di stato e l'assistente sono nascosti, così resta solo il testo.

> **Per far ricomparire tutto, premi Esc** (o di nuovo F9). Puoi anche fare clic sul pulsante discreto in alto a destra nella finestra, oppure fare clic destro sulla pagina e scegliere **Esci dalla modalità macchina da scrivere**.

## Modalità concentrazione {#focus-mode}

<kbd>f8</kbd> attenua tutti i paragrafi tranne quello che stai scrivendo. Premilo di nuovo per far tornare il resto. Si trova anche in Vista → Modalità concentrazione.

La modalità concentrazione e la modalità macchina da scrivere funzionano insieme: attivale entrambe per avere una pagina con un solo paragrafo in risalto al centro e nient'altro.

## Zoom {#zoom}

| Azione | Abbreviazione |
|---|---|
| Ingrandisci | <kbd>cmd-=</kbd> |
| Riduci | <kbd>cmd--</kbd> |
| Dimensioni reali | <kbd>cmd-0</kbd> |

Lo zoom cambia solo la nota: le schede e la barra laterale mantengono la loro dimensione. Per una modifica permanente, imposta la [Dimensione testo](/docs/settings/#text).

## Chiaro e scuro {#light-and-dark}

<kbd>cmd-shift-l</kbd>, oppure il pulsante con il sole e la luna nella barra di stato, passa dal tema chiaro a quello scuro. Per seguire il sistema, o per usarne sempre uno, scegli in Impostazioni → Tema.

## Temi personalizzati {#custom-themes}

Un tema è un file JSON nella cartella `themes` della [cartella dei dati](/docs/settings/#data-folder). Washi legge la cartella mentre è in esecuzione: salva lì un file e i suoi temi compaiono in Impostazioni → Tema.

Parti dall'esempio nel codice sorgente, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Un file contiene un insieme di temi:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` è `light` o `dark`.
- `colors` accetta colori esadecimali; un colore a otto cifre come `#C2410C33` è parzialmente trasparente.
- I colori che ometti prendono quelli predefiniti per la modalità.
- Il file di esempio elenca tutti i nomi dei colori, da `title_bar.background` a `primary.background`.

## Ortografia {#spelling}

Le parole errate hanno puntini rossi. Fai clic destro su una per i suggerimenti, **Impara ortografia** o **Ignora ortografia**. Per disattivare il controllo, usa Impostazioni → [Controlla ortografia](/docs/settings/#typing).
