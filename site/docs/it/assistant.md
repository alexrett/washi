---
title: L'assistente di Washi: modifica le note con la tua IA
description: Usa Claude Code, Codex, Gemini CLI o Ollama in Washi per migliorare, accorciare, tradurre o riassumere una nota, o farne diapositive. Nessuna IA propria.
nav: Assistente
h1: Assistente
lead: Fai domande su una nota, oppure lascia che uno strumento di IA la migliori, la accorci o la traduca. Washi usa uno strumento che hai già; non ha un servizio di IA proprio.
---

L'assistente è disponibile nell'app per computer su Mac, Windows e Linux.

## Cosa serve {#what-you-need}

Uno di questi strumenti da riga di comando, installato sul computer e con accesso effettuato:

| Strumento | Dove trovarlo |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), che esegue i modelli sul tuo computer, offline |

Washi trova lo strumento da solo. Se non ne trova nessuno, l'assistente lo segnala; installane uno e riapri Washi. Se ce n'è più di uno, scegli in Impostazioni → Assistente, oppure con **Scegli assistente…** nel menu dell'assistente.

Il tuo testo viene inviato solo allo strumento che hai scelto, con il tuo account. Con Ollama non lascia il computer.

## Aprirlo {#open-it}

<kbd>cmd-shift-a</kbd>, Vista → Assistente, oppure il pulsante con le scintille nella barra di stato. Si apre accanto alla nota.

## Fare domande {#ask}

Scrivi una domanda sulla nota e premi <kbd>enter</kbd>, ad esempio:

- “Quali sono le questioni aperte in questo piano?”
- “Scrivi tre titoli per questo articolo.”
- “Il tono del secondo paragrafo è troppo duro?”

**Interrompi** termina una risposta in anticipo. **Cancella conversazione** ricomincia da capo.

## Azioni {#actions}

Seleziona del testo per lavorare solo su quella parte; senza selezione, un'azione agisce sull'intera nota.

| Azione | Cosa fa |
|---|---|
| Migliora | Formulazione più chiara e scorrevole, con lo stesso significato |
| Correggi grammatica | Solo ortografia, grammatica e punteggiatura |
| Semplifica | Parole e frasi più brevi |
| Più breve | Gli stessi concetti in meno parole |
| Più lungo | Più dettagli ed esempi |
| Più formale | Un tono professionale |
| Più amichevole | Un tono più caldo e informale |
| Riordina formattazione | Titoli, elenchi e spaziature coerenti nel Markdown |
| Riassumi | Un breve riassunto |
| Continua a scrivere | Prosegue da dove finisce il testo |
| Traduci… | Nella lingua che scegli |
| In diapositive | Trasforma il testo in una [presentazione](/docs/slides/) |

## Usare la risposta {#use-the-answer}

Sotto ogni risposta ci sono i pulsanti adatti:

- **Sostituisci** mette il risultato di un'azione al posto della selezione o della nota.
- **Inserisci dopo** lo aggiunge dopo il testo, per **Continua a scrivere**.
- **Apri in un nuovo pannello** lo mette in una nuova nota, come fa **In diapositive** con la sua presentazione.
- **Inserisci** mette la risposta a una domanda nella posizione del cursore, o al posto della selezione.
- **Copia** la copia.

Un solo <kbd>cmd-z</kbd> annulla ciò che l'assistente ha cambiato. Le modifiche funzionano nella vista formattata, non in modalità sorgente.

Se hai cambiato il testo mentre l'assistente lavorava, Washi non lo sostituisce; copia invece la risposta.

## Scegliere un modello {#choose-a-model}

Impostazioni → Assistente → **Modello per …** accetta il nome di un modello per ogni strumento, ad esempio `sonnet` per Claude Code o `llama3.2` per Ollama. Lascialo vuoto per usare il modello predefinito dello strumento.
