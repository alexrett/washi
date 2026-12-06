---
title: Over Washi: een gratis Markdown-editor voor elk apparaat
description: Waarom Washi bestaat, wat het belooft, hoe het in Rust met GPUI is gebouwd en wat er nog komt. Gratis op vijf platforms, open source, zonder tracking.
nav: Over
h1: Over Washi
lead: Een Markdown-editor die ik voor mezelf wilde, op al mijn apparaten, gratis en zonder je ergens voor aan te melden.
---

## Waarom ik het maakte {#why}

Ik gebruikte jarenlang Typora en was er grotendeels tevreden mee. Toen vroeg ik me af of het me alles gaf wat ik nodig had, en het antwoord was nee, twee keer.

- Ik wilde dezelfde editor op mijn telefoon, en Typora heeft geen mobiele app.
- Een licentie werkt op drie apparaten. Wil je er een nieuw bij, dan moet je er een opgeven. En waarom zou een teksteditor eigenlijk geld kosten?

Er zijn natuurlijk andere editors. Obsidian is een goede, maar synchroniseren en publiceren zijn er [betaalde diensten](/obsidian-alternative/). Iedereen lijkt inmiddels zijn eigen editor te hebben geschreven, maar de editors die ik probeerde waren betaald of misten iets wat ik elke dag gebruik.

Dus schreef ik Washi. Het is nu de editor waarin ik elke dag schrijf.

## Wat Washi belooft {#promises}

- **Gratis, op elk platform.** Mac, Windows, Linux, iPhone en iPad, en Android. Geen proefperiode, geen betaalde versie, geen licentiesleutels. Dit wordt geen commercieel product.
- **Je notities zijn gewone bestanden.** Elke notitie is een `.md`-bestand in een map die je zelf kiest. Elke andere editor opent ze, vandaag en over twintig jaar.
- **Geen account, geen tracking.** Geen telemetrie, geen statistieken, geen advertenties. De app gaat alleen het netwerk op als jij daarom vraagt: om met Git te synchroniseren, een afbeelding van het web te tonen waar een notitie naar linkt, of Pandoc te downloaden.
- **Geen automatische updates.** Nieuwe versies komen uit de store, via Homebrew of van GitHub, wanneer jij ze wilt installeren.
- **Open source.** De code staat op [GitHub](https://github.com/alexrett/washi). Vertrouw je een build niet, bouw hem dan zelf.

## Wat het kan {#features}

- Markdown dat er al tijdens het typen uitziet als de afgewerkte tekst: tabellen, takenlijsten, code met markering, voetnoten, links tussen notities. Met één toets zie je de bron.
- Formules in LaTeX en Mermaid-diagrammen, direct in de notitie getekend.
- Exporteren naar PDF, Word, HTML, EPUB en LaTeX.
- De spellingcontrole van je eigen systeem, in je eigen talen.
- Eenvoudige dia’s in Markdown, in de stijl van [Marp](https://marp.app/).
- Een assistent die de AI-tool gebruikt die je al hebt, zoals Claude Code, Codex, Gemini CLI of Ollama, gewoon in de desktop-app. Washi heeft zelf geen AI-dienst.
- Weinig afleiding: bijna alles heeft een sneltoets, er is een focusmodus en een typemachinemodus, en de tekstgrootte verander je met één toets.
- Lichte en donkere thema’s, en je eigen thema’s.
- Niets met de hand op te slaan. Begin te typen en de notitie wordt al in de app bewaard tot je haar een plek op schijf geeft, zoals Sublime Text dat doet.
- Drie manieren om je notities op meerdere apparaten te hebben:
  - een notitie versturen via een willekeurige app op je apparaat;
  - de map in iCloud Drive, Dropbox, OneDrive of een andere mapsynchronisatie zetten;
  - synchroniseren met Git. Git zit ingebouwd in de apps voor telefoon en tablet. Op een computer gebruikt Washi de Git die je al hebt, met hulp in de app.
- In de maak: een indeling voor de opvouwbare iPhone Duo.

Alles staat stap voor stap beschreven in de [handleiding](/docs/).

## Hoe het gebouwd is {#how}

Washi is geschreven in Rust en tekent zijn eigen interface met [GPUI](https://www.gpui.rs/), het framework achter de editor [Zed](https://zed.dev/). Er zit geen webpagina in: het start snel en blijft licht.

Eén codebase bedient alle vijf platforms. GPUI draait op Mac, Windows en Linux; voor iPhone, iPad en Android heeft Washi eigen ports. De interface is vertaald in 34 talen, en deze site ook.

De eerste regel werd geschreven op 29 november 2026, en versie 1.0 verscheen dezelfde dag. In de eerste week kreeg Washi 14 releases. De meeste code is samen met een AI-programmeerassistent geschreven: elke zichzelf respecterende ontwikkelaar moet ooit een teksteditor schrijven, en dit is de mijne.

Elke release wordt voor alle vijf platforms gebouwd op de gratis buildmachines van GitHub. Dat kost tijd, dus nieuwe versies verschijnen elke twee tot vier weken.

## Wat er nog komt {#next}

- Kleinere apps: de builds bevatten nog veel debuginformatie.
- Grote bestanden sneller openen.
- Afwerking op elk platform. Ik test vooral op de Mac en de iPhone; Windows, Linux en Android werken, maar verdienen meer aandacht.
- Een beter gevoel in het algemeen, in kleine details.
- Meer automatische tests op elk platform.

## Bedankt {#thanks}

Washi zou niet bestaan zonder het team en de community van Zed en hun GPUI. Het steunt ook op [Typst](https://typst.app/) voor PDF en dia’s, RaTeX voor formules, merman voor Mermaid, cosmic-text voor tekst, syntect en tree-sitter voor codemarkering, libgit2 voor Git op telefoons, [Pandoc](https://pandoc.org/) voor EPUB en LaTeX, en veel andere opensourceprojecten.

## Doe mee {#join}

Spreekt deze manier van werken je aan, welkom. Gebruik Washi, [meld problemen en ideeën](https://github.com/alexrett/washi/issues) en stuur wijzigingen in op [GitHub](https://github.com/alexrett/washi). Tekst schrijven hoort prettig te zijn, op elk apparaat, en gratis.
