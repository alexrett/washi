---
title: Assistenten i Washi: redigera med ditt eget AI-verktyg
description: Använd Claude Code, Codex, Gemini CLI eller Ollama i Washi för att förbättra, korta, översätta eller sammanfatta en anteckning. Ingen egen AI-tjänst.
nav: Assistent
h1: Assistent
lead: Fråga om en anteckning, eller låt ett AI-verktyg förbättra, korta eller översätta den. Washi använder ett verktyg som du redan har; appen har ingen egen AI-tjänst.
---

Assistenten finns i datorappen på Mac, Windows och Linux.

## Det här behöver du {#what-you-need}

Ett av de här kommandoradsverktygen, installerat och inloggat på datorn:

| Verktyg | Var du hämtar det |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), som kör modeller på din egen dator, offline |

Washi hittar verktyget själv. Om inget hittas säger assistenten det; installera ett och öppna Washi igen. Om det finns flera väljer du i Inställningar → Assistent, eller med **Välj assistent …** i assistentens meny.

Din text skickas bara till verktyget du har valt, under ditt eget konto. Med Ollama lämnar den aldrig datorn.

## Öppna den {#open-it}

<kbd>cmd-shift-a</kbd>, Innehåll → Assistent eller knappen med gnistor i statusfältet. Den öppnas bredvid anteckningen.

## Fråga {#ask}

Skriv en fråga om anteckningen och tryck på <kbd>enter</kbd>, till exempel:

- ”Vilka frågor är fortfarande öppna i den här planen?”
- ”Skriv tre rubriker till det här inlägget.”
- ”Är tonen i andra stycket för hård?”

**Stoppa** avbryter ett svar i förtid. **Rensa konversationen** börjar om.

## Åtgärder {#actions}

Markera text för att bara arbeta med den delen; om inget är markerat gäller åtgärden hela anteckningen.

| Åtgärd | Vad den gör |
|---|---|
| Förbättra | Tydligare och smidigare formuleringar med samma innebörd |
| Rätta grammatik | Bara stavning, grammatik och interpunktion |
| Förenkla | Kortare ord och meningar |
| Kortare | Samma poänger med färre ord |
| Längre | Fler detaljer och exempel |
| Mer formell | En affärsmässig ton |
| Vänligare | En varmare, mer avslappnad ton |
| Städa formatering | Enhetliga rubriker, listor och mellanrum i Markdown-texten |
| Sammanfatta | En kort sammanfattning |
| Skriv vidare | Fortsätter där texten slutar |
| Översätt… | Till det språk du väljer |
| Till bilder | Gör om texten till en [presentation](/docs/slides/) |

## Använd svaret {#use-the-answer}

Under varje svar finns de knappar som passar:

- **Ersätt** sätter en åtgärds resultat i stället för markeringen eller anteckningen.
- **Infoga efter** lägger till det efter texten, för **Skriv vidare**.
- **Öppna i ny flik** lägger det i en ny anteckning, som **Till bilder** gör med sin presentation.
- **Infoga** sätter svaret på en fråga vid markören, eller i stället för markeringen.
- **Kopiera** kopierar det.

Ett enda <kbd>cmd-z</kbd> ångrar det assistenten ändrade. Ändringar fungerar i den formaterade vyn, inte i källkodsläget.

Om du ändrade texten medan assistenten arbetade ersätter Washi den inte; kopiera svaret i stället.

## Välj en modell {#choose-a-model}

Inställningar → Assistent → **Modell för …** tar ett modellnamn för varje verktyg, till exempel `sonnet` för Claude Code eller `llama3.2` för Ollama. Lämna tomt för verktygets egen standardmodell.
