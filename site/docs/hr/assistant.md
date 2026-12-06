---
title: Asistent u Washiju: uređujte bilješke vlastitim AI alatom
description: Uz Claude Code, Codex, Gemini CLI ili Ollama Washi poboljšava, skraćuje, prevodi i sažima bilješke ili ih pretvara u slajdove. Bez vlastite AI usluge.
nav: Asistent
h1: Asistent
lead: Pitajte nešto o bilješci ili neka je AI alat poboljša, skrati ili prevede. Washi koristi alat koji već imate; nema vlastitu AI uslugu.
---

Asistent je dostupan u aplikaciji za računalo na Macu, Windowsima i Linuxu.

## Što vam treba {#what-you-need}

Jedan od ovih alata za naredbeni redak, instaliran na računalu i s prijavljenim računom:

| Alat | Gdje ga nabaviti |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), koji pokreće modele na vašem računalu, bez mreže |

Washi sam pronalazi alat. Ako ne pronađe nijedan, asistent to javi; instalirajte jedan i ponovno otvorite Washi. Ako ih ima više, odaberite u Postavke → Asistent ili pomoću **Odaberi asistenta…** u izborniku asistenta.

Vaš tekst ide samo alatu koji ste odabrali, pod vašim vlastitim računom. S Ollamom ne napušta računalo.

## Otvaranje {#open-it}

<kbd>cmd-shift-a</kbd>, Prikaz → Asistent ili gumb s iskricama u traci stanja. Otvara se pokraj bilješke.

## Pitanja {#ask}

Upišite pitanje o bilješci i pritisnite <kbd>enter</kbd>, na primjer:

- „Koja su otvorena pitanja u ovom planu?“
- „Napiši tri naslova za ovu objavu.“
- „Je li ton drugog odlomka pregrub?“

**Zaustavi** prekida odgovor prije kraja. **Očisti razgovor** počinje ispočetka.

## Radnje {#actions}

Odaberite tekst da biste radili samo na tom dijelu; ako ništa nije odabrano, radnja se primjenjuje na cijelu bilješku.

| Radnja | Što radi |
|---|---|
| Poboljšaj | Jasniji, tečniji izričaj istog značenja |
| Ispravi gramatiku | Samo pravopis, gramatika i interpunkcija |
| Pojednostavi | Kraće riječi i rečenice |
| Kraće | Iste misli u manje riječi |
| Dulje | Više pojedinosti i primjera |
| Formalnije | Poslovni ton |
| Prijateljskije | Topliji, opušteniji ton |
| Uredi formatiranje | Ujednačeni naslovi, popisi i razmaci u Markdownu |
| Sažmi | Kratak sažetak |
| Nastavi pisati | Nastavlja ondje gdje tekst završava |
| Prevedi… | Na jezik koji odaberete |
| U slajdove | Pretvara tekst u [prezentaciju](/docs/slides/) |

## Korištenje odgovora {#use-the-answer}

Ispod svakog odgovora nalaze se gumbi koji mu odgovaraju:

- **Zamijeni** stavlja rezultat radnje umjesto odabira ili bilješke.
- **Umetni iza** dodaje ga iza teksta, za **Nastavi pisati**.
- **Otvori u novoj kartici** stavlja ga u novu bilješku, kao što **U slajdove** čini sa svojom prezentacijom.
- **Umetni** stavlja odgovor na pitanje na mjesto kursora ili umjesto odabira.
- **Kopiraj** ga kopira.

Jedan <kbd>cmd-z</kbd> poništava ono što je asistent promijenio. Izmjene rade u oblikovanom prikazu, ne u načinu izvornog koda.

Ako ste promijenili tekst dok je asistent radio, Washi ga neće zamijeniti; umjesto toga kopirajte odgovor.

## Odabir modela {#choose-a-model}

Postavke → Asistent → **Model za …** prima naziv modela za svaki alat, na primjer `sonnet` za Claude Code ili `llama3.2` za Ollamu. Ostavite prazno za zadani model alata.
