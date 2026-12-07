---
title: Első lépések a Washiban: telepítés, megnyitás, írás, mentés
description: Telepítse a Washit Macre, Windowsra vagy Linuxra, nyisson meg egy Markdown-jegyzetmappát, írja meg az első jegyzetét, és ismerje meg a mentést és a lapokat.
nav: Első lépések
h1: Első lépések
lead: Telepítse a Washit, nyisson meg egy jegyzetmappát, és néhány perc alatt megírhatja az első jegyzetét.
---

## Telepítés {#install}

| Rendszer | Hogyan |
|---|---|
| macOS 13 vagy újabb | Töltse le a DMG-t, vagy futtassa: `brew install --cask alexrett/tap/washi`. Lásd: [Washi Macre](/mac/). |
| Windows 10 vagy újabb, 64 bites | Telepítse a [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0) áruházból, futtassa a telepítőt, vagy a hordozható `washi.exe` fájlt. Lásd: [Washi Windowsra](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 vagy újabb) | Telepítse a `.deb` vagy `.rpm` csomagot, vagy csomagolja ki az archívumot. Lásd: [Washi Linuxra](/linux/). |
| iPhone és iPad, iOS 17 vagy újabb | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 vagy újabb | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

A Washi minden platformon ingyenes. Nincs fiók, nincs reklám, nincs követés.

## A jegyzetek megnyitása {#open-your-notes}

A Washi a lemezen már meglévő fájlokkal dolgozik. Nincs könyvtár, amelybe importálni kellene őket.

- **Egy mappa.** A Fájl → Mappa megnyitása (<kbd>cmd-shift-o</kbd>) megjeleníti a mappát az oldalsávon. Kattintson egy jegyzetre a megnyitásához.
- **Egyetlen fájl.** Fájl → Megnyitás (<kbd>cmd-o</kbd>), vagy húzza a fájlt az ablakra.
- **Egy legutóbbi fájl vagy mappa.** Fájl → Legutóbbiak megnyitása.
- **Macen terminálból.** Az `open -a Washi notes.md folder/` lapokon nyitja meg a fájlokat, a mappát pedig az oldalsávon.

Ha azt szeretné, hogy dupla kattintásra a Washi nyissa meg a `.md` fájlokat, kattintson a **Legyen alapértelmezett** gombra az „Alapértelmezés szerint a Washi nyissa meg a Markdown-fájlokat?” sávon, vagy használja a Beállítások → Fájlok → Markdown-fájlok lehetőséget. A **Most nem** végleg elrejti a sávot; a Beállítások gombja megmarad.

## Írás {#write}

Nyomja meg a <kbd>cmd-n</kbd> billentyűparancsot egy új laphoz, és kezdjen el gépelni. A Markdown gépelés közben formázássá alakul:

```markdown
# Bevásárlólista

- [ ] Kenyér
- [x] **Friss** tej
```

Itt a `# ` címsorrá, a `- [ ] ` jelölőnégyzetté, a `**Friss**` pedig félkövér szöveggé válik. A fájlban a Markdown marad, így bármely más szerkesztő is olvashatja. Hogy mi mindent írhat, azt az [Írás Markdownban](/docs/writing/) oldal mutatja be.

## Mentés {#save}

- A <kbd>cmd-s</kbd> ment. Első alkalommal a Washi nevet és mappát kér.
- A <kbd>cmd-shift-s</kbd> másolatot ment más néven.
- Az állapotsoron **módosítva** látható, amíg a jegyzetben mentetlen módosítások vannak, és **mentve**, ha a lemezen van.

A kilépéssel nem veszíthet el mentetlen szöveget. A mentetlen lapok megmaradnak, és a következő indításkor visszatérnek, még összeomlás után is.

Mentéskor a Washi csak a módosított részeket írja vissza. A nem szerkesztett blokkok bájtra pontosan változatlanok maradnak, így a más szerkesztőben írt fájlok megőrzik a stílusukat.

Ha egy jegyzet megváltozik a lemezen, miközben a Washiban mentetlen módosításai vannak, egy sáv megkérdezi, melyik változatot tartsa meg: **Betöltés lemezről** vagy **Saját verzió megtartása**.

## Jegyzet keresése {#find-a-note}

- **Gyors megnyitás** (<kbd>cmd-p</kbd>): írja be a jegyzet nevének egy részét, és nyomja meg az <kbd>enter</kbd> billentyűt.
- **Keresés a mappában** (<kbd>cmd-shift-f</kbd>): szöveget keres az oldalsávon megnyitott mappa összes jegyzetében.
- **Keresés a jegyzetben** (<kbd>cmd-f</kbd>): gépelés közben kiemeli az összes találatot.

## Lapok {#tabs}

- Minden jegyzet külön lapon nyílik meg. A <kbd>cmd-w</kbd> bezárja.
- A <kbd>ctrl-tab</kbd> és a <kbd>ctrl-shift-tab</kbd>, illetve a <kbd>cmd-shift-]</kbd> és a <kbd>cmd-shift-[</kbd> vált a lapok között.
- Kattintson jobb gombbal egy lapra, vagy használja az Ablak menüt a többi lap, a jobbra vagy balra lévő lapok vagy az összes lap bezárásához.

## Tovább {#next}

- [Billentyűparancsok](/docs/shortcuts/)
- [Beállítások](/docs/settings/)
- [Kérdések és válaszok](/docs/faq/)
