---
title: Primii pași cu Washi: instalare, deschidere, scris, salvare
description: Instalează Washi pe Mac, Windows sau Linux, deschide un dosar de notițe Markdown, scrie prima notiță și află cum merg salvarea, filele și Deschiderea rapidă.
nav: Primii pași
h1: Primii pași
lead: Instalează Washi, deschide un dosar de notițe și scrie prima ta notiță în câteva minute.
---

## Instalare {#install}

| Sistem | Cum |
|---|---|
| macOS 13 sau mai nou | Descarcă DMG-ul sau rulează `brew install --cask alexrett/tap/washi`. Vezi [Washi pentru Mac](/mac/). |
| Windows 10 sau mai nou, pe 64 de biți | Instalează-l din [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), rulează programul de instalare sau varianta portabilă `washi.exe`. Vezi [Washi pentru Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 sau mai noi) | Instalează pachetul `.deb` sau `.rpm` ori dezarhivează arhiva. Vezi [Washi pentru Linux](/linux/). |
| iPhone și iPad, iOS 17 sau mai nou | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 sau mai nou | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi este gratuit pe toate platformele. Fără cont, fără reclame și fără urmărire.

## Deschide-ți notițele {#open-your-notes}

Washi lucrează cu fișierele care se află deja pe disc. Nu există nicio bibliotecă în care să imporți ceva.

- **Un dosar.** Fișier → Deschide dosarul (<kbd>cmd-shift-o</kbd>) afișează dosarul în bara laterală. Dă clic pe o notiță ca s-o deschizi.
- **Un singur fișier.** Fișier → Deschide (<kbd>cmd-o</kbd>) sau trage un fișier pe fereastră.
- **Un fișier sau un dosar recent.** Fișier → Deschide recente.
- **Din terminal, pe Mac.** `open -a Washi notes.md folder/` deschide fișierele în file și dosarul în bara laterală.

Ca Washi să deschidă fișierele `.md` la dublu clic, apasă **Setează ca implicită** în bara care întreabă „Deschizi fișierele Markdown implicit cu Washi?” sau folosește Configurări → Fișiere → Fișiere Markdown. **Nu acum** ascunde bara definitiv; butonul din Configurări rămâne.

## Scrie {#write}

Apasă <kbd>cmd-n</kbd> pentru o filă nouă și începe să tastezi. Markdown devine formatare pe măsură ce scrii:

```markdown
# Lista de cumpărături

- [ ] Pâine
- [x] Lapte **proaspăt**
```

Aici `# ` devine titlu, `- [ ] ` o casetă de bifat, iar `**proaspăt**` text aldin. Fișierul păstrează Markdown-ul, așa că orice alt editor îl poate citi. Vezi [Scrisul în Markdown](/docs/writing/) pentru tot ce poți tasta.

## Salvează {#save}

- <kbd>cmd-s</kbd> salvează. Prima dată, Washi îți cere un nume și un dosar.
- <kbd>cmd-shift-s</kbd> salvează o copie cu alt nume.
- Bara de stare arată **modificat** cât timp notița are modificări nesalvate și **salvat** când este pe disc.

Nu poți pierde text nesalvat închizând aplicația. Filele nesalvate sunt păstrate și revin la următoarea pornire, chiar și după o cădere.

La salvare, Washi rescrie doar părțile pe care le-ai schimbat. Blocurile pe care nu le-ai editat rămân exact cum erau, octet cu octet, așa că un fișier scris în alt editor își păstrează stilul.

Dacă o notiță se schimbă pe disc în timp ce are modificări nesalvate în Washi, o bară te întreabă ce versiune păstrezi: **Încarcă de pe disc** sau **Păstrează versiunea mea**.

## Găsește o notiță {#find-a-note}

- **Deschidere rapidă** (<kbd>cmd-p</kbd>): tastează o parte din numele notiței și apasă <kbd>enter</kbd>.
- **Caută în dosar** (<kbd>cmd-shift-f</kbd>): găsește text în toate notițele din dosarul afișat în bara laterală.
- **Căutare în notiță** (<kbd>cmd-f</kbd>): evidențiază fiecare potrivire pe măsură ce tastezi.

## File {#tabs}

- Fiecare notiță se deschide în propria filă. <kbd>cmd-w</kbd> o închide.
- <kbd>ctrl-tab</kbd> și <kbd>ctrl-shift-tab</kbd> sau <kbd>cmd-shift-]</kbd> și <kbd>cmd-shift-[</kbd> te mută de la o filă la alta.
- Dă clic dreapta pe o filă sau folosește meniul Fereastră ca să închizi celelalte file, filele din dreapta sau din stânga ori toate filele.

## Mai departe {#next}

- [Scurtături de la tastatură](/docs/shortcuts/)
- [Configurări](/docs/settings/)
- [Întrebări și răspunsuri](/docs/faq/)
