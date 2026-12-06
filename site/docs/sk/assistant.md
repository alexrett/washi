---
title: Asistent Washi: úpravy poznámok vlastným AI nástrojom
description: Vylepšite, skráťte, preložte či zhrňte poznámku vo Washi cez Claude Code, Codex, Gemini CLI alebo Ollama, či z nej urobte prezentáciu. Bez vlastnej AI služby.
nav: Asistent
h1: Asistent
lead: Pýtajte sa na poznámku alebo ju nechajte AI nástroj vylepšiť, skrátiť či preložiť. Washi používa nástroj, ktorý už máte; vlastnú AI službu nemá.
---

Asistent je v počítačovej aplikácii pre Mac, Windows a Linux.

## Čo potrebujete {#what-you-need}

Jeden z týchto nástrojov príkazového riadka, nainštalovaný a prihlásený v počítači:

| Nástroj | Kde ho získať |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), spúšťa modely priamo vo vašom počítači, offline |

Washi nástroj nájde sám. Ak nenájde žiadny, asistent vám to oznámi; nainštalujte niektorý a znova otvorte Washi. Ak ich máte viac, vyberte si v Nastavenia → Asistent alebo cez **Vybrať asistenta…** v ponuke asistenta.

Váš text sa odošle len nástroju, ktorý ste vybrali, pod vaším vlastným účtom. S Ollamou neopustí počítač.

## Otvorenie {#open-it}

<kbd>cmd-shift-a</kbd>, Zobraziť → Asistent alebo tlačidlo s iskrami v stavovom riadku. Otvorí sa vedľa poznámky.

## Otázky {#ask}

Napíšte otázku o poznámke a stlačte <kbd>enter</kbd>, napríklad:

- „Aké otvorené otázky sú v tomto pláne?“
- „Navrhni tri nadpisy pre tento príspevok.“
- „Nie je tón druhého odseku príliš ostrý?“

**Zastaviť** ukončí odpoveď predčasne. **Vymazať konverzáciu** začne odznova.

## Akcie {#actions}

Ak chcete spracovať len časť textu, vyberte ju; bez výberu akcia pracuje s celou poznámkou.

| Akcia | Čo robí |
|---|---|
| Vylepšiť | Jasnejšie a plynulejšie formulácie s rovnakým významom |
| Opraviť gramatiku | Len pravopis, gramatika a interpunkcia |
| Zjednodušiť | Kratšie slová a vety |
| Kratšie | Tie isté myšlienky menším počtom slov |
| Dlhšie | Viac podrobností a príkladov |
| Formálnejšie | Obchodný tón |
| Priateľskejšie | Vrelší, neformálnejší tón |
| Upratať formátovanie | Jednotné nadpisy, zoznamy a medzery v Markdowne |
| Zhrnúť | Krátke zhrnutie |
| Pokračovať v písaní | Pokračuje tam, kde text končí |
| Preložiť… | Do jazyka, ktorý vyberiete |
| Do snímok | Urobí z textu [prezentáciu](/docs/slides/) |

## Použitie odpovede {#use-the-answer}

Pod každou odpoveďou sú tlačidlá, ktoré sa k nej hodia:

- **Nahradiť** vloží výsledok akcie namiesto výberu alebo poznámky.
- **Vložiť za** ho pridá za text, pri akcii **Pokračovať v písaní**.
- **Otvoriť v novom paneli** ho vloží do novej poznámky, ako to robí **Do snímok** so svojou prezentáciou.
- **Vložiť** vloží odpoveď na otázku na miesto kurzora alebo namiesto výberu.
- **Kopírovať** ju skopíruje.

Jedno <kbd>cmd-z</kbd> odvolá, čo asistent zmenil. Úpravy fungujú vo formátovanom zobrazení, nie v režime zdroja.

Ak ste text zmenili, kým asistent pracoval, Washi ho nenahradí; radšej si skopírujte odpoveď.

## Výber modelu {#choose-a-model}

Nastavenia → Asistent → **Model pre …** prijíma názov modelu pre každý nástroj, napríklad `sonnet` pre Claude Code alebo `llama3.2` pre Ollamu. Ak ho necháte prázdne, použije sa predvolený model nástroja.
