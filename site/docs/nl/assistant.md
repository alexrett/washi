---
title: De assistent van Washi: notities bewerken met je eigen AI
description: Verbeter, kort in, vertaal of vat een notitie samen in Washi met Claude Code, Codex, Gemini CLI of Ollama, of maak er dia’s van. Zonder eigen AI-dienst.
nav: Assistent
h1: Assistent
lead: Stel een vraag over een notitie, of laat een AI-tool haar verbeteren, inkorten of vertalen. Washi gebruikt een tool die je al hebt; het heeft geen eigen AI-dienst.
---

De assistent zit in de desktopapp op de Mac, Windows en Linux.

## Wat je nodig hebt {#what-you-need}

Een van deze opdrachtregeltools, geïnstalleerd en ingelogd op de computer:

| Tool | Waar je hem krijgt |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), dat modellen op je eigen computer draait, offline |

Washi vindt de tool zelf. Vindt het er geen, dan meldt de assistent dat; installeer er een en open Washi opnieuw. Heb je er meer dan één, kies dan in Instellingen → Assistent, of met **Kies assistent…** in het menu van de assistent.

Je tekst gaat alleen naar de tool die je hebt gekozen, onder je eigen account. Met Ollama verlaat hij de computer niet.

## Openen {#open-it}

<kbd>cmd-shift-a</kbd>, Weergave → Assistent, of de knop met de sterretjes in de statusbalk. De assistent opent naast de notitie.

## Vragen {#ask}

Typ een vraag over de notitie en druk op <kbd>enter</kbd>, bijvoorbeeld:

- ‘Wat zijn de open vragen in dit plan?’
- ‘Schrijf drie titels voor dit bericht.’
- ‘Is de toon van de tweede alinea te scherp?’

**Stop** beëindigt een antwoord eerder. **Gesprek wissen** begint opnieuw.

## Acties {#actions}

Selecteer tekst om alleen aan dat deel te werken; is er niets geselecteerd, dan werkt een actie op de hele notitie.

| Actie | Wat ze doet |
|---|---|
| Verbeter | Duidelijkere, vlottere formulering met dezelfde betekenis |
| Corrigeer grammatica | Alleen spelling, grammatica en interpunctie |
| Vereenvoudig | Kortere woorden en zinnen |
| Korter | Dezelfde punten in minder woorden |
| Langer | Meer details en voorbeelden |
| Formeler | Een zakelijke toon |
| Vriendelijker | Een warmere, lossere toon |
| Ruim opmaak op | Consistente koppen, lijsten en witruimte in de Markdown |
| Vat samen | Een korte samenvatting |
| Schrijf verder | Gaat verder waar de tekst ophoudt |
| Vertaal… | Naar de taal die je kiest |
| Naar dia’s | Maakt van de tekst een [presentatie](/docs/slides/) |

## Het antwoord gebruiken {#use-the-answer}

Onder elk antwoord staan de knoppen die erbij passen:

- **Vervang** zet het resultaat van een actie in de plaats van de selectie of de notitie.
- **Voeg erna in** voegt het toe na de tekst, voor **Schrijf verder**.
- **Openen in nieuw tabblad** zet het in een nieuwe notitie, zoals **Naar dia’s** doet met zijn presentatie.
- **Voeg in** zet het antwoord op een vraag bij de cursor, of in de plaats van de selectie.
- **Kopieer** kopieert het.

Eén keer <kbd>cmd-z</kbd> maakt ongedaan wat de assistent heeft veranderd. Bewerkingen werken in de opgemaakte weergave, niet in de bronmodus.

Heb je de tekst gewijzigd terwijl de assistent bezig was, dan vervangt Washi hem niet; kopieer dan het antwoord.

## Een model kiezen {#choose-a-model}

Instellingen → Assistent → **Model voor …** neemt een modelnaam voor elke tool, bijvoorbeeld `sonnet` voor Claude Code of `llama3.2` voor Ollama. Laat het leeg voor het standaardmodel van de tool.
