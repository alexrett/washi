---
title: Om Washi — en gratis Markdown-editor til alle enheder
description: Hvorfor Washi findes, hvad den lover, hvordan den er bygget i Rust på GPUI, og hvad der kommer. Gratis på fem platforme, open source, ingen sporing.
nav: Om
h1: Om Washi
lead: En Markdown-editor, jeg ville have til mig selv, på alle mine enheder, gratis og uden noget at oprette sig til.
---

## Hvorfor jeg lavede den {#why}

Jeg brugte Typora i årevis og var for det meste glad for den. Så spurgte jeg mig selv, om den gav mig alt, hvad jeg havde brug for, og svaret var nej, to gange.

- Jeg ville have den samme editor på telefonen, og Typora har ingen mobilapp.
- En licens gælder på tre enheder. Vil man tilføje en ny, må man opgive en af de andre. Og hvorfor skal en teksteditor overhovedet koste penge?

Der findes selvfølgelig andre editorer. Obsidian er en god en, men synkronisering og udgivelse er [betalte tjenester](/obsidian-alternative/). Efterhånden har alle vist skrevet deres egen editor, men dem, jeg prøvede, kostede enten penge eller manglede noget, jeg bruger hver dag.

Så jeg skrev Washi. Det er den editor, jeg skriver i hver dag nu.

## Hvad Washi lover {#promises}

- **Gratis, på alle platforme.** Mac, Windows, Linux, iPhone og iPad samt Android. Ingen prøveperiode, intet betalingsniveau, ingen licensnøgler. Det bliver ikke et kommercielt produkt.
- **Dine noter er almindelige filer.** Hver note er en `.md`-fil i en mappe, du selv vælger. Enhver anden editor kan åbne dem, i dag og om tyve år.
- **Ingen konto, ingen sporing.** Ingen telemetri, ingen analyse, ingen reklamer. Appen går kun på nettet, når du beder den om det: for at synkronisere med Git, vise et billede fra nettet, som en note linker til, eller hente Pandoc.
- **Ingen automatiske opdateringer.** Nye versioner kommer fra butikken, Homebrew eller GitHub, når du selv vælger at installere dem.
- **Open source.** Koden ligger på [GitHub](https://github.com/alexrett/washi). Stoler du ikke på en build, så byg den selv.

## Hvad den kan {#features}

- Markdown, der ligner den færdige tekst, mens du skriver: tabeller, opgavelister, kode med farvemarkering, fodnoter, links mellem noter. Én tast skifter til kildeteksten.
- Formler i LaTeX og Mermaid-diagrammer tegnet direkte i noten.
- Eksport til PDF, Word, HTML, EPUB og LaTeX.
- Dit eget systems stavekontrol, på dine egne sprog.
- Enkle dias skrevet i Markdown, i [Marp](https://marp.app/)-stil.
- En assistent, der bruger det AI-værktøj, du allerede har, f.eks. Claude Code, Codex, Gemini CLI eller Ollama, direkte i skrivebordsappen. Washi har ingen AI-tjeneste af sin egen.
- Kun lidt, der forstyrrer: næsten alt har en genvej, der er fokustilstand og skrivemaskinetilstand, og tekststørrelsen ændres med et tastetryk.
- Lyst og mørkt farveskema samt dine egne temaer.
- Intet at gemme manuelt. Begynd at skrive, og noten er allerede gemt i appen, indtil du giver den en plads på disken, ligesom i Sublime Text.
- Tre måder at have dine noter på flere enheder:
  - send en note gennem en hvilken som helst app på din enhed;
  - læg mappen i iCloud Drive, Dropbox, OneDrive eller en anden mappesynkronisering;
  - synkroniser med Git. Git er indbygget i apps til telefon og tablet. På en computer bruger Washi den Git, du har, med en hjælper i appen.
- Under arbejde: et layout til den foldbare iPhone Duo.

Alt er beskrevet trin for trin i [brugervejledningen](/docs/).

## Hvordan den er bygget {#how}

Washi er skrevet i Rust og tegner sin egen brugerflade med [GPUI](https://www.gpui.rs/), det framework, som editoren [Zed](https://zed.dev/) er bygget på. Der er ingen webside indeni: den starter hurtigt og forbliver let.

Én kodebase dækker alle fem platforme. GPUI kører på Mac, Windows og Linux; til iPhone, iPad og Android har Washi sine egne porte af det. Brugerfladen er oversat til 34 sprog, og det samme er dette websted.

Den første linje blev skrevet den 29. november 2026, og version 1.0 udkom samme dag. I sin første uge fik Washi 14 udgivelser. Det meste af koden er skrevet sammen med en AI-kodeassistent: enhver udvikler med respekt for sig selv må skrive en teksteditor på et tidspunkt, og dette er min.

Hver udgivelse bygges til alle fem platforme på GitHubs gratis byggemaskiner. Det tager tid, så der kommer udgivelser hver anden til fjerde uge.

## Hvad der kommer {#next}

- Mindre apps: builds indeholder stadig en masse fejlfindingsinformation.
- Hurtigere åbning af store filer.
- Finpudsning på alle platforme. Det meste af min testning foregår på Mac og iPhone; Windows, Linux og Android virker, men de har brug for mere opmærksomhed.
- En bedre fornemmelse generelt, i de små detaljer.
- Flere automatiske tests på alle platforme.

## Tak {#thanks}

Washi ville ikke findes uden Zed-teamet og -fællesskabet og deres GPUI. Den bygger også på [Typst](https://typst.app/) til PDF og dias, RaTeX til formler, merman til Mermaid, cosmic-text til tekst, syntect og tree-sitter til farvemarkering af kode, libgit2 til Git på telefoner, [Pandoc](https://pandoc.org/) til EPUB og LaTeX og mange andre open source-projekter.

## Vær med {#join}

Hvis denne måde at gøre tingene på ligger dig nær, så velkommen. Brug Washi, [rapportér problemer og idéer](https://github.com/alexrett/washi/issues), og send ændringer på [GitHub](https://github.com/alexrett/washi). Det skal være behageligt at skrive tekst, på enhver enhed, og gratis.
