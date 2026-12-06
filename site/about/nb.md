---
title: Om Washi — en gratis Markdown-redigerer for alle enheter
description: Hvorfor Washi finnes, hva den lover, hvordan den er bygd i Rust på GPUI, og hva som kommer. Gratis på fem plattformer, åpen kildekode, ingen sporing.
nav: Om
h1: Om Washi
lead: En Markdown-redigerer jeg ville ha for meg selv, på alle enhetene mine, gratis og uten noe å registrere seg for.
---

## Hvorfor jeg lagde den {#why}

Jeg brukte Typora i årevis og var stort sett fornøyd. Så spurte jeg meg selv om den ga meg alt jeg trengte, og svaret var nei, to ganger.

- Jeg ville ha den samme redigereren på telefonen, og Typora har ingen mobilapp.
- En lisens gjelder på tre enheter. Vil du legge til en ny, må du gi opp en av dem. Og hvorfor skal et tekstprogram koste penger i det hele tatt?

Det finnes selvsagt andre redigerere. Obsidian er en god en, men synkronisering og publisering er [betalte tjenester](/obsidian-alternative/). Alle ser ut til å ha skrevet sin egen redigerer nå, men de jeg prøvde, kostet enten penger eller manglet noe jeg bruker hver dag.

Så jeg skrev Washi. Det er redigereren jeg skriver i hver dag nå.

## Hva Washi lover {#promises}

- **Gratis, på alle plattformer.** Mac, Windows, Linux, iPhone og iPad, og Android. Ingen prøveperiode, ingen betalingsnivå, ingen lisensnøkler. Dette kommer ikke til å bli et kommersielt produkt.
- **Notatene dine er vanlige filer.** Hvert notat er en `.md`-fil i en mappe du velger. Hvilken som helst annen redigerer kan åpne dem, i dag og om tjue år.
- **Ingen konto, ingen sporing.** Ingen telemetri, ingen analyse, ingen reklame. Appen bruker nettet bare når du ber den om det: for å synkronisere med Git, vise et bilde fra nettet som et notat lenker til, eller laste ned Pandoc.
- **Ingen automatiske oppdateringer.** Nye versjoner kommer fra butikken, Homebrew eller GitHub når du selv velger å installere dem.
- **Åpen kildekode.** Koden ligger på [GitHub](https://github.com/alexrett/washi). Stoler du ikke på et bygg, kan du bygge det selv.

## Hva den kan {#features}

- Markdown som ser ut som den ferdige teksten mens du skriver: tabeller, oppgavelister, kode med utheving, fotnoter, lenker mellom notater. Én tast bytter til kildeteksten.
- Formler i LaTeX og Mermaid-diagrammer tegnet rett i notatet.
- Eksport til PDF, Word, HTML, EPUB og LaTeX.
- Stavekontrollen i ditt eget system, på dine egne språk.
- Enkle lysbilder skrevet i Markdown, i [Marp](https://marp.app/)-stil.
- En assistent som bruker AI-verktøyet du allerede har, som Claude Code, Codex, Gemini CLI eller Ollama, rett i skrivebordsappen. Washi har ingen egen AI-tjeneste.
- Lite som forstyrrer: nesten alt har en hurtigtast, det finnes fokusmodus og skrivemaskinmodus, og tekststørrelsen endres med et tastetrykk.
- Lyse og mørke fargeoppsett, og egne temaer.
- Ingenting å lagre for hånd. Begynn å skrive, så er notatet allerede tatt vare på i appen til du gir det en plass på disken, slik Sublime Text gjør det.
- Tre måter å ha notatene på flere enheter:
  - send et notat gjennom en hvilken som helst app på enheten;
  - ha mappen i iCloud Drive, Dropbox, OneDrive eller en annen mappesynkronisering;
  - synkroniser med Git. Git er innebygd i appene for telefon og nettbrett. På en datamaskin bruker Washi Git-en du har, med en hjelper i appen.
- Under arbeid: et oppsett for den sammenleggbare iPhone Duo.

Alt er beskrevet trinn for trinn i [brukerveiledningen](/docs/).

## Hvordan den er bygd {#how}

Washi er skrevet i Rust og tegner sitt eget grensesnitt med [GPUI](https://www.gpui.rs/), rammeverket bak redigereren [Zed](https://zed.dev/). Det er ingen nettside inni: den starter raskt og holder seg lett.

Én kodebase dekker alle fem plattformene. GPUI kjører på Mac, Windows og Linux; for iPhone, iPad og Android har Washi sine egne porter av det. Grensesnittet er oversatt til 34 språk, og det samme er dette nettstedet.

Den første linjen ble skrevet 29. november 2026, og versjon 1.0 kom ut samme dag. Den første uken fikk Washi 14 utgivelser. Det meste av koden er skrevet sammen med en AI-kodeassistent: enhver utvikler med respekt for seg selv må skrive en teksteditor en gang, og dette er min.

Hver utgivelse bygges for alle fem plattformene på GitHubs gratis byggemaskiner. Det tar tid, så det kommer nye utgivelser hver andre til fjerde uke.

## Hva som kommer {#next}

- Mindre apper: byggene har fortsatt med mye feilsøkingsinformasjon.
- Raskere åpning av store filer.
- Pussing på alle plattformer. Mesteparten av testingen min skjer på Mac og iPhone; Windows, Linux og Android fungerer, men trenger mer oppmerksomhet.
- En bedre følelse totalt sett, i de små detaljene.
- Flere automatiske tester på alle plattformer.

## Takk {#thanks}

Washi ville ikke funnets uten Zed-teamet og -miljøet og deres GPUI. Den står også på [Typst](https://typst.app/) for PDF og lysbilder, RaTeX for formler, merman for Mermaid, cosmic-text for tekst, syntect og tree-sitter for kodeutheving, libgit2 for Git på telefoner, [Pandoc](https://pandoc.org/) for EPUB og LaTeX, og mange andre prosjekter med åpen kildekode.

## Bli med {#join}

Hvis denne måten å gjøre ting på ligger nær deg, er du velkommen. Bruk Washi, [meld fra om problemer og ideer](https://github.com/alexrett/washi/issues), og send endringer på [GitHub](https://github.com/alexrett/washi). Det skal være behagelig å skrive tekst, på hvilken som helst enhet, og gratis.
