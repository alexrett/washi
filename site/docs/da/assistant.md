---
title: Assistenten i Washi: rediger noter med dit eget AI-værktøj
description: Brug Claude Code, Codex, Gemini CLI eller Ollama i Washi til at forbedre, forkorte, oversætte eller opsummere en note eller lave dias. Ingen egen AI-tjeneste.
nav: Assistent
h1: Assistent
lead: Spørg om en note, eller lad et AI-værktøj forbedre, forkorte eller oversætte den. Washi bruger et værktøj, du allerede har; appen har ingen egen AI-tjeneste.
---

Assistenten findes i desktopappen på Mac, Windows og Linux.

## Det skal du bruge {#what-you-need}

Et af disse kommandolinjeværktøjer, installeret og logget ind på computeren:

| Værktøj | Hvor du får det |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), der kører modeller på din egen computer, offline |

Washi finder selv værktøjet. Hvis den ikke finder nogen, siger assistenten det; installer et, og åbn Washi igen. Har du flere, så vælg under Indstillinger → Assistent eller med **Vælg assistent…** i assistentens menu.

Din tekst sendes kun til det værktøj, du har valgt, under din egen konto. Med Ollama forlader den ikke computeren.

## Åbn den {#open-it}

<kbd>cmd-shift-a</kbd>, Oversigt → Assistent eller knappen med gnister i statuslinjen. Den åbnes ved siden af noten.

## Spørg {#ask}

Skriv et spørgsmål om noten, og tryk på <kbd>enter</kbd>, for eksempel:

- »Hvilke spørgsmål er stadig åbne i denne plan?«
- »Skriv tre titler til dette indlæg.«
- »Er tonen i andet afsnit for hård?«

**Stop** afslutter et svar før tid. **Ryd samtale** starter forfra.

## Handlinger {#actions}

Markér tekst for kun at arbejde med den del; uden markering arbejder en handling med hele noten.

| Handling | Hvad den gør |
|---|---|
| Forbedr | Klarere, mere flydende formuleringer med samme betydning |
| Ret grammatik | Kun stavning, grammatik og tegnsætning |
| Forenkl | Kortere ord og sætninger |
| Kortere | De samme pointer med færre ord |
| Længere | Flere detaljer og eksempler |
| Mere formel | En forretningsmæssig tone |
| Mere venlig | En varmere, mere uformel tone |
| Ryd op i formatering | Ensartede overskrifter, lister og afstande i Markdown |
| Opsummer | Et kort resumé |
| Skriv videre | Fortsætter, hvor teksten slutter |
| Oversæt… | Til det sprog, du vælger |
| Til dias | Gør teksten til en [præsentation](/docs/slides/) |

## Brug svaret {#use-the-answer}

Under hvert svar står de knapper, der passer til det:

- **Erstat** sætter en handlings resultat i stedet for markeringen eller noten.
- **Indsæt efter** tilføjer det efter teksten, til **Skriv videre**.
- **Åbn i ny fane** lægger det i en ny note, som **Til dias** gør med sin præsentation.
- **Indsæt** sætter svaret på et spørgsmål ind ved markøren eller i stedet for markeringen.
- **Kopier** kopierer det.

Et enkelt <kbd>cmd-z</kbd> fortryder det, assistenten har ændret. Ændringer virker i den formaterede visning, ikke som kildetekst.

Hvis du har ændret teksten, mens assistenten arbejdede, erstatter Washi den ikke; kopier i stedet svaret.

## Vælg en model {#choose-a-model}

Indstillinger → Assistent → **Model til …** tager et modelnavn til hvert værktøj, for eksempel `sonnet` til Claude Code eller `llama3.2` til Ollama. Lad feltet være tomt for at bruge værktøjets egen standard.
