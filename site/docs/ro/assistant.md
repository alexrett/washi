---
title: Asistentul Washi: editează notițe cu propriul instrument AI
description: Folosește Claude Code, Codex, Gemini CLI sau Ollama în Washi ca să îmbunătățești, scurtezi, traduci, rezumi o notiță sau s-o faci diapozitive. Fără AI propriu.
nav: Asistent
h1: Asistent
lead: Întreabă ceva despre o notiță sau lasă un instrument AI s-o îmbunătățească, s-o scurteze ori s-o traducă. Washi folosește un instrument pe care îl ai deja; nu are un serviciu AI propriu.
---

Asistentul există în aplicația desktop pentru Mac, Windows și Linux.

## De ce ai nevoie {#what-you-need}

Unul dintre aceste instrumente de linie de comandă, instalat pe computer și cu autentificarea făcută:

| Instrument | De unde îl iei |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), care rulează modelele pe propriul computer, offline |

Washi găsește singur instrumentul. Dacă nu găsește niciunul, asistentul îți spune; instalează unul și redeschide Washi. Dacă ai mai multe, alege în Configurări → Asistent sau cu **Alege asistentul…** din meniul asistentului.

Textul tău ajunge doar la instrumentul pe care l-ai ales, în propriul tău cont. Cu Ollama, nu părăsește computerul.

## Deschide-l {#open-it}

<kbd>cmd-shift-a</kbd>, Vizualizare → Asistent sau butonul cu steluțe din bara de stare. Se deschide lângă notiță.

## Întreabă {#ask}

Scrie o întrebare despre notiță și apasă <kbd>enter</kbd>, de exemplu:

- „Ce întrebări au rămas deschise în acest plan?”
- „Scrie trei titluri pentru această postare.”
- „E prea dur tonul celui de-al doilea paragraf?”

**Oprește** încheie un răspuns mai devreme. **Șterge conversația** o ia de la capăt.

## Acțiuni {#actions}

Selectează text ca să lucrezi doar pe acea parte; fără selecție, acțiunea se aplică întregii notițe.

| Acțiune | Ce face |
|---|---|
| Îmbunătățește | Formulare mai clară și mai fluentă, cu același sens |
| Corectează gramatica | Doar ortografie, gramatică și punctuație |
| Simplifică | Cuvinte și propoziții mai scurte |
| Mai scurt | Aceleași idei în mai puține cuvinte |
| Mai lung | Mai multe detalii și exemple |
| Mai formal | Un ton de afaceri |
| Mai prietenos | Un ton mai cald și mai relaxat |
| Aranjează formatarea | Titluri, liste și spațieri consecvente în Markdown |
| Rezumă | Un rezumat scurt |
| Continuă textul | Continuă de unde se termină textul |
| Tradu… | În limba pe care o alegi |
| În diapozitive | Transformă textul într-o [prezentare](/docs/slides/) |

## Folosește răspunsul {#use-the-answer}

Sub fiecare răspuns sunt butoanele potrivite pentru el:

- **Înlocuiește** pune rezultatul unei acțiuni în locul selecției sau al notiței.
- **Inserează după** îl adaugă după text, pentru **Continuă textul**.
- **Deschide într-o filă nouă** îl pune într-o notiță nouă, cum face **În diapozitive** cu prezentarea.
- **Inserează** pune răspunsul la o întrebare la cursor sau în locul selecției.
- **Copiază** îl copiază.

Un singur <kbd>cmd-z</kbd> anulează ce a schimbat asistentul. Editările funcționează în afișarea formatată, nu în modul sursă.

Dacă ai schimbat textul cât timp asistentul lucra, Washi nu îl înlocuiește; copiază răspunsul în schimb.

## Alege un model {#choose-a-model}

Configurări → Asistent → **Model pentru …** primește numele unui model pentru fiecare instrument, de exemplu `sonnet` pentru Claude Code sau `llama3.2` pentru Ollama. Lasă gol pentru modelul implicit al instrumentului.
