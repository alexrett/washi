---
title: Washi-assistenten: rediger notater med ditt eget KI-verktøy
description: Bruk Claude Code, Codex, Gemini CLI eller Ollama til å forbedre, korte ned, oversette eller oppsummere notater eller lage lysbilder. Ingen egen KI-tjeneste.
nav: Assistent
h1: Assistent
lead: Spør om et notat, eller la et KI-verktøy forbedre, korte ned eller oversette det. Washi bruker et verktøy du allerede har, og har ingen egen KI-tjeneste.
---

Assistenten finnes i skrivebordsappen på Mac, Windows og Linux.

## Dette trenger du {#what-you-need}

Ett av disse kommandolinjeverktøyene, installert og pålogget på datamaskinen:

| Verktøy | Hvor du får det |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), som kjører modeller på din egen datamaskin, uten nett |

Washi finner verktøyet selv. Finner den ingen, sier assistenten fra; installer et verktøy og åpne Washi på nytt. Har du flere, velger du i Innstillinger → Assistent, eller med **Velg assistent …** i assistentens meny.

Teksten din sendes bare til verktøyet du har valgt, under din egen konto. Med Ollama forlater den ikke datamaskinen.

## Åpne den {#open-it}

<kbd>cmd-shift-a</kbd>, Vis → Assistent, eller knappen med gnistene i statuslinjen. Den åpnes ved siden av notatet.

## Spør {#ask}

Skriv et spørsmål om notatet og trykk på <kbd>enter</kbd>, for eksempel:

- «Hvilke spørsmål er fortsatt åpne i denne planen?»
- «Skriv tre titler til dette innlegget.»
- «Er tonen i andre avsnitt for skarp?»

**Stopp** avbryter et svar tidlig. **Tøm samtalen** begynner på nytt.

## Handlinger {#actions}

Marker tekst for å jobbe bare med den delen; er ingenting markert, gjelder handlingen hele notatet.

| Handling | Hva den gjør |
|---|---|
| Forbedre | Klarere og mer flytende ordlyd med samme mening |
| Rett grammatikk | Bare rettskriving, grammatikk og tegnsetting |
| Forenkle | Kortere ord og setninger |
| Kortere | De samme poengene med færre ord |
| Lengre | Flere detaljer og eksempler |
| Mer formell | En forretningsmessig tone |
| Vennligere | En varmere og mer uformell tone |
| Rydd opp i formateringen | Konsekvente overskrifter, lister og avstander i Markdown-koden |
| Oppsummer | Et kort sammendrag |
| Skriv videre | Fortsetter der teksten slutter |
| Oversett… | Til språket du velger |
| Til lysbilder | Gjør teksten om til en [presentasjon](/docs/slides/) |

## Bruk svaret {#use-the-answer}

Under hvert svar står knappene som passer til det:

- **Erstatt** setter resultatet av en handling i stedet for markeringen eller notatet.
- **Sett inn etter** legger det til etter teksten, for **Skriv videre**.
- **Åpne i ny fane** legger det i et nytt notat, slik **Til lysbilder** gjør med presentasjonen.
- **Sett inn** setter svaret på et spørsmål inn ved markøren, eller i stedet for markeringen.
- **Kopier** kopierer det.

Ett <kbd>cmd-z</kbd> angrer det assistenten endret. Endringer virker i den formaterte visningen, ikke i kildemodus.

Hvis du endret teksten mens assistenten jobbet, erstatter ikke Washi den; kopier svaret i stedet.

## Velg en modell {#choose-a-model}

Innstillinger → Assistent → **Modell for …** tar et modellnavn for hvert verktøy, for eksempel `sonnet` for Claude Code eller `llama3.2` for Ollama. La feltet stå tomt for verktøyets egen standard.
