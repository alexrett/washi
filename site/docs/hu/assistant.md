---
title: A Washi asszisztense: jegyzetszerkesztés saját MI-eszközzel
description: Claude Code, Codex, Gemini CLI vagy Ollama a Washiban: jegyzet csiszolása, rövidítése, fordítása, összefoglalása, diákká alakítása. Saját MI nélkül.
nav: Asszisztens
h1: Asszisztens
lead: Kérdezzen egy jegyzetről, vagy hagyja, hogy egy MI-eszköz csiszolja, rövidítse vagy lefordítsa. A Washi egy már meglévő eszközt használ; saját MI-szolgáltatása nincs.
---

Az asszisztens a Macre, Windowsra és Linuxra készült asztali alkalmazásban érhető el.

## Amire szükség van {#what-you-need}

Az alábbi parancssori eszközök egyike, telepítve és bejelentkezve a számítógépen:

| Eszköz | Honnan szerezhető be |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com); a modelleket a saját számítógépén, offline futtatja |

A Washi magától megtalálja az eszközt. Ha egyet sem talál, az asszisztens jelzi ezt; telepítsen egyet, és nyissa meg újra a Washit. Ha több is van, válasszon a Beállítások → Asszisztens lehetőségnél, vagy az asszisztens menüjének **Asszisztens kiválasztása…** pontjával.

A szöveg csak a kiválasztott eszközhöz kerül, az Ön saját fiókjával. Ollamával el sem hagyja a számítógépet.

## Megnyitás {#open-it}

<kbd>cmd-shift-a</kbd>, Nézet → Asszisztens, vagy az állapotsor csillogás ikonos gombja. A jegyzet mellett nyílik meg.

## Kérdezés {#ask}

Írjon be egy kérdést a jegyzetről, és nyomja meg az <kbd>enter</kbd> billentyűt, például:

- „Milyen nyitott kérdések vannak ebben a tervben?”
- „Írj három címet ehhez a bejegyzéshez.”
- „Túl nyers a második bekezdés hangneme?”

A **Leállítás** idő előtt befejezi a választ. A **Beszélgetés törlése** elölről kezdi.

## Műveletek {#actions}

Jelöljön ki szöveget, ha csak azon a részen szeretne dolgozni; kijelölés nélkül a művelet az egész jegyzetre vonatkozik.

| Művelet | Mire szolgál |
|---|---|
| Csiszolás | Világosabb, gördülékenyebb megfogalmazás ugyanazzal a jelentéssel |
| Nyelvtan javítása | Csak helyesírás, nyelvtan és írásjelek |
| Egyszerűsítés | Rövidebb szavak és mondatok |
| Rövidebben | Ugyanazok a gondolatok kevesebb szóval |
| Hosszabban | Több részlet és példa |
| Formálisabban | Hivatalos hangnem |
| Barátságosabban | Melegebb, közvetlenebb hangnem |
| Formázás rendbetétele | Egységes címsorok, listák és térközök a Markdownban |
| Összefoglalás | Rövid összefoglaló |
| Írás folytatása | Ott folytatja, ahol a szöveg véget ér |
| Fordítás… | A választott nyelvre |
| Diákká | A szövegből [bemutatót](/docs/slides/) készít |

## A válasz felhasználása {#use-the-answer}

Minden válasz alatt a hozzá illő gombok jelennek meg:

- A **Csere** a művelet eredményét a kijelölés vagy a jegyzet helyére teszi.
- A **Beszúrás utána** a szöveg után illeszti be, az **Írás folytatása** művelethez.
- A **Megnyitás új lapon** új jegyzetbe teszi, ahogy a **Diákká** a bemutatójával.
- A **Beszúrás** a kérdésre adott választ a kurzorhoz vagy a kijelölés helyére teszi.
- A **Másolás** kimásolja.

Egyetlen <kbd>cmd-z</kbd> visszavonja, amit az asszisztens módosított. A szerkesztés a formázott nézetben működik, forrásmódban nem.

Ha módosította a szöveget, miközben az asszisztens dolgozott, a Washi nem cseréli le; ilyenkor másolja ki a választ.

## Modell kiválasztása {#choose-a-model}

A Beállítások → Asszisztens → **Modell: …** mezőben minden eszközhöz megadhat egy modellnevet, például `sonnet` a Claude Code-hoz vagy `llama3.2` az Ollamához. Hagyja üresen az eszköz saját alapértelmezett modelljéhez.
