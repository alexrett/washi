---
title: Kom igång med Washi: installera, öppna, skriv, spara
description: Installera Washi på Mac, Windows eller Linux, öppna en mapp med Markdown-anteckningar, skriv din första anteckning och lär dig spara, flikar och Snabböppna.
nav: Kom igång
h1: Kom igång
lead: Installera Washi, öppna en mapp med anteckningar och skriv din första på några minuter.
---

## Installera {#install}

| System | Så gör du |
|---|---|
| macOS 13 eller senare | Hämta DMG-filen eller kör `brew install --cask alexrett/tap/washi`. Se [Washi för Mac](/mac/). |
| Windows 10 eller senare, 64 bitar | Installera den från [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), kör installationsprogrammet eller den portabla `washi.exe`. Se [Washi för Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 eller senare) | Installera paketet `.deb` eller `.rpm`, eller packa upp arkivfilen. Se [Washi för Linux](/linux/). |
| iPhone och iPad, iOS 17 eller senare | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 eller senare | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi är gratis på alla plattformar. Inget konto, ingen reklam och ingen spårning.

## Öppna dina anteckningar {#open-your-notes}

Washi arbetar med filer som redan finns på disken. Det finns inget bibliotek att importera till.

- **En mapp.** Arkiv → Öppna mapp (<kbd>cmd-shift-o</kbd>) visar mappen i sidofältet. Klicka på en anteckning för att öppna den.
- **En enskild fil.** Arkiv → Öppna (<kbd>cmd-o</kbd>), eller dra en fil till fönstret.
- **En nyligen använd fil eller mapp.** Arkiv → Öppna senaste.
- **Från en terminal på Mac.** `open -a Washi notes.md folder/` öppnar filerna som flikar och mappen i sidofältet.

Om du vill att Washi ska öppna `.md`-filer vid dubbelklick klickar du på **Gör till standard** i fältet som frågar ”Öppna Markdown-filer i Washi som standard?”, eller använder Inställningar → Filer → Markdown-filer. **Inte nu** döljer fältet för gott; knappen i Inställningar finns kvar.

## Skriv {#write}

Tryck på <kbd>cmd-n</kbd> för en ny flik och börja skriva. Markdown blir formatering medan du skriver:

```markdown
# Inköpslista

- [ ] Bröd
- [x] **Färsk** mjölk
```

Här blir `# ` en rubrik, `- [ ] ` en kryssruta och `**Färsk**` fet text. Filen behåller sin Markdown, så alla andra redigerare kan läsa den. I [Skriva i Markdown](/docs/writing/) finns allt du kan skriva.

## Spara {#save}

- <kbd>cmd-s</kbd> sparar. Första gången frågar Washi efter ett namn och en mapp.
- <kbd>cmd-shift-s</kbd> sparar en kopia med ett annat namn.
- Statusfältet visar **ändrad** medan en anteckning har osparade ändringar och **sparad** när den finns på disken.

Du kan inte förlora osparad text genom att avsluta. Osparade flikar sparas och kommer tillbaka nästa gång du startar, även efter en krasch.

När du sparar skriver Washi bara tillbaka de delar du har ändrat. Block som du inte har redigerat förblir exakt som de var, byte för byte, så en fil som skrivits i en annan redigerare behåller sin stil.

Om en anteckning ändras på disken medan den har osparade ändringar i Washi frågar ett fält vilken version du vill behålla: **Läs in från disk** eller **Behåll min version**.

## Hitta en anteckning {#find-a-note}

- **Snabböppna** (<kbd>cmd-p</kbd>): skriv en del av anteckningens namn och tryck på <kbd>enter</kbd>.
- **Sök i mapp** (<kbd>cmd-shift-f</kbd>): hittar text i alla anteckningar i mappen i sidofältet.
- **Sök i anteckningen** (<kbd>cmd-f</kbd>): markerar varje träff medan du skriver.

## Flikar {#tabs}

- Varje anteckning öppnas i en egen flik. <kbd>cmd-w</kbd> stänger den.
- <kbd>ctrl-tab</kbd> och <kbd>ctrl-shift-tab</kbd>, eller <kbd>cmd-shift-]</kbd> och <kbd>cmd-shift-[</kbd>, växlar mellan flikar.
- Högerklicka på en flik, eller använd menyn Fönster, för att stänga andra flikar, flikar till höger eller vänster, eller alla flikar.

## Nästa steg {#next}

- [Kortkommandon](/docs/shortcuts/)
- [Inställningar](/docs/settings/)
- [Frågor och svar](/docs/faq/)
