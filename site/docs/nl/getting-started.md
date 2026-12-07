---
title: Aan de slag met Washi: installeren, openen, schrijven
description: Installeer Washi op Mac, Windows of Linux, open een map met Markdown-notities, schrijf je eerste notitie en lees hoe bewaren, tabbladen en Snel openen werken.
nav: Aan de slag
h1: Aan de slag
lead: Installeer Washi, open een map met notities en schrijf binnen een paar minuten je eerste notitie.
---

## Installeren {#install}

| Systeem | Hoe |
|---|---|
| macOS 13 of nieuwer | Download de DMG, of voer `brew install --cask alexrett/tap/washi` uit. Zie [Washi voor Mac](/mac/). |
| Windows 10 of nieuwer, 64-bit | Installeer het via de [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), start het installatieprogramma, of de draagbare `washi.exe`. Zie [Washi voor Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 of nieuwer) | Installeer het `.deb`- of `.rpm`-pakket, of pak het archief uit. Zie [Washi voor Linux](/linux/). |
| iPhone en iPad, iOS 17 of nieuwer | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 of nieuwer | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi is gratis op elk platform. Er is geen account, geen advertenties en geen tracking.

## Je notities openen {#open-your-notes}

Washi werkt met bestanden die al op je schijf staan. Er is geen bibliotheek waarin je iets hoeft te importeren.

- **Een map.** Archief → Open map (<kbd>cmd-shift-o</kbd>) toont de map in de navigatiekolom. Klik op een notitie om haar te openen.
- **Eén bestand.** Archief → Open (<kbd>cmd-o</kbd>), of sleep een bestand naar het venster.
- **Een recent bestand of recente map.** Archief → Open recent.
- **Vanuit een terminal op de Mac.** `open -a Washi notes.md folder/` opent de bestanden als tabbladen en de map in de navigatiekolom.

Wil je dat Washi `.md`-bestanden opent met een dubbelklik, klik dan op **Maak standaard** in de balk met de vraag ‘Markdown-bestanden standaard openen met Washi?’, of gebruik Instellingen → Bestanden → Markdown-bestanden. **Niet nu** verbergt de balk voorgoed; de knop in Instellingen blijft.

## Schrijven {#write}

Druk op <kbd>cmd-n</kbd> voor een nieuw tabblad en begin te typen. Markdown wordt opmaak terwijl je typt:

```markdown
# Boodschappenlijst

- [ ] Brood
- [x] **Verse** melk
```

Hier wordt `# ` een kop, `- [ ] ` een selectievakje en `**Verse**` vette tekst. Het bestand houdt de Markdown, zodat elke andere editor het kan lezen. Zie [Schrijven in Markdown](/docs/writing/) voor alles wat je kunt typen.

## Bewaren {#save}

- <kbd>cmd-s</kbd> bewaart. De eerste keer vraagt Washi om een naam en een map.
- <kbd>cmd-shift-s</kbd> bewaart een kopie onder een andere naam.
- De statusbalk toont **gewijzigd** zolang een notitie niet-bewaarde wijzigingen heeft, en **bewaard** als ze op schijf staat.

Je kunt geen niet-bewaarde tekst kwijtraken door te stoppen. Niet-bewaarde tabbladen worden bewaard en komen terug bij de volgende start, zelfs na een crash.

Bij het bewaren schrijft Washi alleen de delen terug die je hebt gewijzigd. Blokken die je niet hebt bewerkt, blijven byte voor byte zoals ze waren, zodat een bestand uit een andere editor zijn stijl houdt.

Verandert een notitie op schijf terwijl ze in Washi niet-bewaarde wijzigingen heeft, dan vraagt een balk welke versie je wilt houden: **Laad van schijf** of **Behoud mijn versie**.

## Een notitie vinden {#find-a-note}

- **Snel openen** (<kbd>cmd-p</kbd>): typ een deel van de naam van een notitie en druk op <kbd>enter</kbd>.
- **Zoek in map** (<kbd>cmd-shift-f</kbd>): vindt tekst in elke notitie van de map in de navigatiekolom.
- **Zoek in de notitie** (<kbd>cmd-f</kbd>): markeert elke treffer terwijl je typt.

## Tabbladen {#tabs}

- Elke notitie opent in een eigen tabblad. <kbd>cmd-w</kbd> sluit het.
- Met <kbd>ctrl-tab</kbd> en <kbd>ctrl-shift-tab</kbd>, of <kbd>cmd-shift-]</kbd> en <kbd>cmd-shift-[</kbd>, ga je van tabblad naar tabblad.
- Klik met de rechtermuisknop op een tabblad, of gebruik het menu Venster, om andere tabbladen, tabbladen rechts of links, of alle tabbladen te sluiten.

## Verder {#next}

- [Sneltoetsen](/docs/shortcuts/)
- [Instellingen](/docs/settings/)
- [Vragen en antwoorden](/docs/faq/)
