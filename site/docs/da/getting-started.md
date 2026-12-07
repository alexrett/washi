---
title: Kom i gang med Washi: installer, åbn, skriv, gem
description: Installer Washi på Mac, Windows eller Linux, åbn en mappe med Markdown-noter, skriv din første note, og lær at gemme, bruge faner og Hurtig åbning.
nav: Kom i gang
h1: Kom i gang
lead: Installer Washi, åbn en mappe med noter, og skriv din første på få minutter.
---

## Installer {#install}

| System | Sådan |
|---|---|
| macOS 13 eller nyere | Hent DMG-filen, eller kør `brew install --cask alexrett/tap/washi`. Se [Washi til Mac](/mac/). |
| Windows 10 eller nyere, 64 bit | Installer den fra [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), kør installationsprogrammet eller den portable `washi.exe`. Se [Washi til Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 eller nyere) | Installer pakken `.deb` eller `.rpm`, eller pak arkivet ud. Se [Washi til Linux](/linux/). |
| iPhone og iPad, iOS 17 eller nyere | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 eller nyere | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi er gratis på alle platforme. Ingen konto, ingen reklamer og ingen sporing.

## Åbn dine noter {#open-your-notes}

Washi arbejder med filer, der allerede ligger på din disk. Der er intet bibliotek, du skal importere til.

- **En mappe.** Arkiv → Åbn mappe (<kbd>cmd-shift-o</kbd>) viser mappen i sidepanelet. Klik på en note for at åbne den.
- **En enkelt fil.** Arkiv → Åbn (<kbd>cmd-o</kbd>), eller træk en fil hen på vinduet.
- **En nylig fil eller mappe.** Arkiv → Åbn seneste.
- **Fra en terminal på Mac.** `open -a Washi notes.md folder/` åbner filerne som faner og mappen i sidepanelet.

Hvis Washi skal åbne `.md`-filer ved dobbeltklik, så klik på **Gør til standard** i bjælken, der spørger »Åbn Markdown-filer i Washi som standard?«, eller brug Indstillinger → Filer → Markdown-filer. **Ikke nu** skjuler bjælken for altid; knappen i Indstillinger bliver.

## Skriv {#write}

Tryk på <kbd>cmd-n</kbd> for en ny fane, og begynd at skrive. Markdown bliver til formatering, mens du skriver:

```markdown
# Indkøbsliste

- [ ] Brød
- [x] **Frisk** mælk
```

Her bliver `# ` til en overskrift, `- [ ] ` til et afkrydsningsfelt og `**Frisk**` til fed tekst. Filen beholder Markdown, så enhver anden editor kan læse den. Se [Skriv i Markdown](/docs/writing/) for alt, du kan skrive.

## Gem {#save}

- <kbd>cmd-s</kbd> gemmer. Første gang spørger Washi om et navn og en mappe.
- <kbd>cmd-shift-s</kbd> gemmer en kopi under et andet navn.
- Statuslinjen viser **ændret**, mens en note har ikke-gemte ændringer, og **gemt**, når den ligger på disken.

Du kan ikke miste ikke-gemt tekst ved at afslutte. Ikke-gemte faner bevares og kommer tilbage ved næste start, også efter et nedbrud.

Når du gemmer, skriver Washi kun de dele tilbage, du har ændret. Blokke, du ikke har redigeret, forbliver præcis som før, byte for byte, så en fil skrevet i en anden editor beholder sin stil.

Hvis en note ændres på disken, mens den har ikke-gemte ændringer i Washi, spørger en bjælke, hvilken version du vil beholde: **Indlæs fra disk** eller **Behold min version**.

## Find en note {#find-a-note}

- **Hurtig åbning** (<kbd>cmd-p</kbd>): skriv en del af notens navn, og tryk på <kbd>enter</kbd>.
- **Søg i mappe** (<kbd>cmd-shift-f</kbd>): finder tekst i alle noter i mappen i sidepanelet.
- **Find i noten** (<kbd>cmd-f</kbd>): fremhæver alle forekomster, mens du skriver.

## Faner {#tabs}

- Hver note åbnes i sin egen fane. <kbd>cmd-w</kbd> lukker den.
- <kbd>ctrl-tab</kbd> og <kbd>ctrl-shift-tab</kbd> eller <kbd>cmd-shift-]</kbd> og <kbd>cmd-shift-[</kbd> skifter mellem faner.
- Højreklik på en fane, eller brug menuen Vindue, for at lukke andre faner, faner til højre eller venstre eller alle faner.

## Næste skridt {#next}

- [Tastaturgenveje](/docs/shortcuts/)
- [Indstillinger](/docs/settings/)
- [Spørgsmål og svar](/docs/faq/)
