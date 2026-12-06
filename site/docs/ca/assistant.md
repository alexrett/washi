---
title: L'assistent del Washi: edita notes amb la teva eina d'IA
description: Fes servir Claude Code, Codex, Gemini CLI o Ollama al Washi per millorar, escurçar, traduir o resumir una nota, o fer-ne diapositives. Sense IA pròpia.
nav: Assistent
h1: Assistent
lead: Pregunta sobre una nota, o deixa que una eina d'IA la millori, l'escurci o la tradueixi. El Washi fa servir una eina que ja tens; no té cap servei d'IA propi.
---

L'assistent és a l'app d'escriptori per a Mac, Windows i Linux.

## Què necessites {#what-you-need}

Una d'aquestes eines de línia d'ordres, instal·lada a l'ordinador i amb la sessió iniciada:

| Eina | On aconseguir-la |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), que executa models al teu propi ordinador, sense connexió |

El Washi troba l'eina tot sol. Si no en troba cap, l'assistent t'ho diu; instal·la'n una i torna a obrir el Washi. Si n'hi ha més d'una, tria-la a Configuració → Assistent, o amb **Tria l’assistent…** al menú de l'assistent.

El teu text només va a l'eina que has triat, amb el teu propi compte. Amb Ollama, no surt de l'ordinador.

## Obre'l {#open-it}

<kbd>cmd-shift-a</kbd>, Visualització → Assistent, o el botó de les espurnes de la barra d'estat. S'obre al costat de la nota.

## Pregunta {#ask}

Escriu una pregunta sobre la nota i prem <kbd>enter</kbd>, per exemple:

- «Quines qüestions queden obertes en aquest pla?»
- «Escriu tres títols per a aquesta entrada.»
- «El to del segon paràgraf és massa dur?»

**Atura** acaba una resposta abans d'hora. **Esborra la conversa** torna a començar.

## Accions {#actions}

Selecciona text per treballar només amb aquesta part; sense cap selecció, l'acció s'aplica a tota la nota.

| Acció | Què fa |
|---|---|
| Millora | Una redacció més clara i fluida amb el mateix significat |
| Corregeix la gramàtica | Només ortografia, gramàtica i puntuació |
| Simplifica | Paraules i frases més curtes |
| Més curt | Les mateixes idees en menys paraules |
| Més llarg | Més detalls i exemples |
| Més formal | Un to professional |
| Més proper | Un to més càlid i informal |
| Endreça el format | Títols, llistes i espaiat coherents al Markdown |
| Resumeix | Un resum breu |
| Continua escrivint | Continua des d'on acaba el text |
| Tradueix… | A l'idioma que triïs |
| A diapositives | Converteix el text en una [presentació](/docs/slides/) |

## Fes servir la resposta {#use-the-answer}

Sota cada resposta hi ha els botons que hi escauen:

- **Substitueix** posa el resultat d'una acció en lloc de la selecció o de la nota.
- **Insereix després** l'afegeix després del text, per a **Continua escrivint**.
- **Obre en una pestanya nova** el posa en una nota nova, com fa **A diapositives** amb la seva presentació.
- **Insereix** posa la resposta a una pregunta al cursor, o en lloc de la selecció.
- **Copia** la copia.

Un sol <kbd>cmd-z</kbd> desfà el que ha canviat l'assistent. Les edicions funcionen a la vista amb format, no en mode de codi font.

Si has canviat el text mentre l'assistent treballava, el Washi no el substituirà; copia la resposta, en lloc d'això.

## Tria un model {#choose-a-model}

Configuració → Assistent → **Model per a …** admet un nom de model per a cada eina, per exemple `sonnet` per a Claude Code o `llama3.2` per a Ollama. Deixa-ho buit per fer servir el model per defecte de l'eina.
