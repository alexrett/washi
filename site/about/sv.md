---
title: Om Washi – en gratis Markdown-redigerare för alla enheter
description: Varför Washi finns, vad den lovar, hur den är byggd i Rust på GPUI och vad som kommer. Gratis på fem plattformar, öppen källkod, ingen spårning.
nav: Om
h1: Om Washi
lead: En Markdown-redigerare som jag ville ha för egen del, på alla mina enheter, gratis och utan något att registrera sig för.
---

## Varför jag gjorde den {#why}

Jag använde Typora i flera år och var mestadels nöjd. Sedan frågade jag mig om den gav mig allt jag behövde, och svaret var nej, två gånger.

- Jag ville ha samma redigerare i telefonen, och Typora har ingen mobilapp.
- En licens gäller på tre enheter. Vill man lägga till en ny måste man ge upp en av dem. Och varför ska en textredigerare alls kosta pengar?

Det finns förstås andra redigerare. Obsidian är en bra, men synk och publicering är [betaltjänster](/obsidian-alternative/). Alla verkar ha skrivit en egen redigerare vid det här laget, men de jag provade kostade antingen pengar eller saknade något som jag använder varje dag.

Så jag skrev Washi. Det är redigeraren jag skriver i varje dag nu.

## Vad Washi lovar {#promises}

- **Gratis, på alla plattformar.** Mac, Windows, Linux, iPhone och iPad samt Android. Ingen provperiod, ingen betalnivå, inga licensnycklar. Det här kommer inte att bli en kommersiell produkt.
- **Dina anteckningar är vanliga filer.** Varje anteckning är en `.md`-fil i en mapp som du väljer. Vilken annan redigerare som helst kan öppna dem, i dag och om tjugo år.
- **Inget konto, ingen spårning.** Ingen telemetri, ingen analys, ingen reklam. Appen går ut på nätet bara när du ber den: för att synka med Git, visa en bild från webben som en anteckning länkar till eller hämta Pandoc.
- **Inga automatiska uppdateringar.** Nya versioner kommer från butiken, Homebrew eller GitHub när du själv väljer att installera dem.
- **Öppen källkod.** Koden finns på [GitHub](https://github.com/alexrett/washi). Litar du inte på ett bygge kan du bygga det själv.

## Vad den kan {#features}

- Markdown som ser ut som den färdiga texten medan du skriver: tabeller, uppgiftslistor, kod med färgmarkering, fotnoter, länkar mellan anteckningar. En tangent växlar till källtexten.
- Formler i LaTeX och Mermaid-diagram ritade direkt i anteckningen.
- Export till PDF, Word, HTML, EPUB och LaTeX.
- Ditt eget systems stavningskontroll, på dina egna språk.
- Enkla bildspel skrivna i Markdown, i [Marp](https://marp.app/)-stil.
- En assistent som använder det AI-verktyg du redan har, som Claude Code, Codex, Gemini CLI eller Ollama, direkt i skrivbordsappen. Washi har ingen egen AI-tjänst.
- Lite som stör: nästan allt har ett kortkommando, det finns fokusläge och skrivmaskinsläge, och textstorleken ändras med en knapptryckning.
- Ljusa och mörka färgscheman, och egna teman.
- Inget att spara för hand. Börja skriva så är anteckningen redan sparad i appen tills du ger den en plats på disken, precis som i Sublime Text.
- Tre sätt att ha dina anteckningar på flera enheter:
  - skicka en anteckning via vilken app som helst på enheten;
  - lägg mappen i iCloud Drive, Dropbox, OneDrive eller någon annan mappsynk;
  - synka med Git. Git är inbyggt i apparna för telefon och surfplatta. På en dator använder Washi det Git du har, med en hjälpare i appen.
- På gång: en layout för den vikbara iPhone Duo.

Allt beskrivs steg för steg i [användarguiden](/docs/).

## Hur den är byggd {#how}

Washi är skriven i Rust och ritar sitt eget gränssnitt med [GPUI](https://www.gpui.rs/), ramverket bakom redigeraren [Zed](https://zed.dev/). Det finns ingen webbsida inuti: den startar snabbt och förblir lätt.

En och samma kodbas täcker alla fem plattformar. GPUI körs på Mac, Windows och Linux; för iPhone, iPad och Android har Washi egna porteringar av det. Gränssnittet är översatt till 34 språk, och det är den här webbplatsen också.

Den första raden skrevs den 29 november 2026, och version 1.0 kom ut samma dag. Under sin första vecka fick Washi 14 versioner. Det mesta av koden skrevs tillsammans med en AI-kodassistent: varje utvecklare med självaktning måste skriva en textredigerare någon gång, och det här är min.

Varje version byggs för alla fem plattformar på GitHubs gratis byggmaskiner. Det tar tid, så nya versioner kommer var annan till var fjärde vecka.

## Vad som kommer {#next}

- Mindre appar: byggena innehåller fortfarande mycket felsökningsinformation.
- Snabbare öppning av stora filer.
- Finslipning på alla plattformar. Det mesta av mitt testande sker på Mac och iPhone; Windows, Linux och Android fungerar, men behöver mer uppmärksamhet.
- En bättre känsla överlag, i små detaljer.
- Fler automatiska tester på alla plattformar.

## Tack {#thanks}

Washi skulle inte finnas utan Zed-teamet och -communityn och deras GPUI. Den står också på [Typst](https://typst.app/) för PDF och bildspel, RaTeX för formler, merman för Mermaid, cosmic-text för text, syntect och tree-sitter för färgmarkering av kod, libgit2 för Git i telefoner, [Pandoc](https://pandoc.org/) för EPUB och LaTeX och många andra projekt med öppen källkod.

## Var med {#join}

Om det här sättet att göra saker ligger dig nära är du välkommen. Använd Washi, [rapportera problem och idéer](https://github.com/alexrett/washi/issues) och skicka ändringar på [GitHub](https://github.com/alexrett/washi). Att skriva text ska vara bekvämt, på vilken enhet som helst, och gratis.
