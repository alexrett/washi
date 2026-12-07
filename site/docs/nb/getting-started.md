---
title: Kom i gang med Washi: installer, åpne, skriv, lagre
description: Installer Washi på Mac, Windows eller Linux, åpne en mappe med Markdown-notater, skriv ditt første notat og lær hvordan lagring, faner og Hurtigåpne virker.
nav: Kom i gang
h1: Kom i gang
lead: Installer Washi, åpne en mappe med notater og skriv det første på noen få minutter.
---

## Installer {#install}

| System | Slik gjør du |
|---|---|
| macOS 13 eller nyere | Last ned DMG-filen, eller kjør `brew install --cask alexrett/tap/washi`. Se [Washi til Mac](/mac/). |
| Windows 10 eller nyere, 64-bit | Installer den fra [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), kjør installasjonsprogrammet eller den portable `washi.exe`. Se [Washi til Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 eller nyere) | Installer `.deb`- eller `.rpm`-pakken, eller pakk ut arkivfilen. Se [Washi til Linux](/linux/). |
| iPhone og iPad, iOS 17 eller nyere | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 eller nyere | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi er gratis på alle plattformer. Ingen konto, ingen reklame og ingen sporing.

## Åpne notatene dine {#open-your-notes}

Washi jobber med filer som allerede ligger på disken. Det finnes ikke noe bibliotek å importere til.

- **En mappe.** Arkiv → Åpne mappe (<kbd>cmd-shift-o</kbd>) viser mappen i sidepanelet. Klikk på et notat for å åpne det.
- **Én enkelt fil.** Arkiv → Åpne (<kbd>cmd-o</kbd>), eller dra en fil til vinduet.
- **En nylig brukt fil eller mappe.** Arkiv → Åpne nylig brukte.
- **Fra en terminal på Mac.** `open -a Washi notes.md folder/` åpner filene som faner og mappen i sidepanelet.

Vil du at Washi skal åpne `.md`-filer når du dobbeltklikker, klikker du på **Gjør til standard** i linjen som spør «Åpne Markdown-filer i Washi som standard?», eller bruker Innstillinger → Filer → Markdown-filer. **Ikke nå** skjuler linjen for godt; knappen i Innstillinger blir værende.

## Skriv {#write}

Trykk på <kbd>cmd-n</kbd> for en ny fane og begynn å skrive. Markdown blir til formatering mens du skriver:

```markdown
# Handleliste

- [ ] Brød
- [x] **Fersk** melk
```

Her blir `# ` en overskrift, `- [ ] ` en avkrysningsboks og `**Fersk**` fet tekst. Filen beholder Markdown-koden, så alle andre redigeringsprogrammer kan lese den. Se [Skrive i Markdown](/docs/writing/) for alt du kan skrive.

## Lagre {#save}

- <kbd>cmd-s</kbd> lagrer. Første gang ber Washi om et navn og en mappe.
- <kbd>cmd-shift-s</kbd> lagrer en kopi under et annet navn.
- Statuslinjen viser **endret** når et notat har ulagrede endringer, og **lagret** når det ligger på disken.

Du mister ikke ulagret tekst når du avslutter. Ulagrede faner tas vare på og kommer tilbake neste gang du starter appen, også etter et krasj.

Når du lagrer, skriver Washi bare tilbake de delene du har endret. Blokker du ikke har redigert, forblir nøyaktig som de var, byte for byte, så en fil skrevet i et annet program beholder stilen sin.

Hvis et notat endres på disken mens det har ulagrede endringer i Washi, spør en linje hvilken versjon du vil beholde: **Last inn fra disk** eller **Behold min versjon**.

## Finn et notat {#find-a-note}

- **Hurtigåpne** (<kbd>cmd-p</kbd>): skriv en del av notatets navn og trykk på <kbd>enter</kbd>.
- **Søk i mappe** (<kbd>cmd-shift-f</kbd>): finner tekst i alle notatene i mappen i sidepanelet.
- **Finn i notatet** (<kbd>cmd-f</kbd>): uthever alle treff mens du skriver.

## Faner {#tabs}

- Hvert notat åpnes i sin egen fane. <kbd>cmd-w</kbd> lukker den.
- <kbd>ctrl-tab</kbd> og <kbd>ctrl-shift-tab</kbd>, eller <kbd>cmd-shift-]</kbd> og <kbd>cmd-shift-[</kbd>, flytter mellom fanene.
- Høyreklikk på en fane, eller bruk Vindu-menyen, for å lukke andre faner, faner til høyre eller venstre, eller alle faner.

## Neste {#next}

- [Hurtigtaster](/docs/shortcuts/)
- [Innstillinger](/docs/settings/)
- [Spørsmål og svar](/docs/faq/)
