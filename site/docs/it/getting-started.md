---
title: Primi passi con Washi: installa, apri, scrivi, salva
description: Installa Washi su Mac, Windows o Linux, apri una cartella di note Markdown, scrivi la prima nota e scopri come funzionano salvataggio, schede e Apertura rapida.
nav: Primi passi
h1: Primi passi
lead: Installa Washi, apri una cartella di note e scrivi la prima in pochi minuti.
---

## Installazione {#install}

| Sistema | Come |
|---|---|
| macOS 13 o successivo | Scarica il DMG oppure esegui `brew install --cask alexrett/tap/washi`. Vedi [Washi per Mac](/mac/). |
| Windows 10 o successivo, 64 bit | Installalo da [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), esegui il programma di installazione oppure la versione portatile `washi.exe`. Vedi [Washi per Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 o successivi) | Installa il pacchetto `.deb` o `.rpm`, oppure estrai l'archivio. Vedi [Washi per Linux](/linux/). |
| iPhone e iPad, iOS 17 o successivo | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 o successivo | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi è gratuito su ogni piattaforma. Non richiede un account e non ha pubblicità né tracciamento.

## Aprire le note {#open-your-notes}

Washi lavora con i file che hai già sul disco. Non c'è nessuna libreria in cui importarli.

- **Una cartella.** Archivio → Apri cartella (<kbd>cmd-shift-o</kbd>) mostra la cartella nella barra laterale. Fai clic su una nota per aprirla.
- **Un singolo file.** Archivio → Apri (<kbd>cmd-o</kbd>), oppure trascina un file sulla finestra.
- **Un file o una cartella recente.** Archivio → Apri recenti.
- **Dal Terminale su Mac.** `open -a Washi notes.md folder/` apre i file come schede e la cartella nella barra laterale.

Per far sì che Washi apra i file `.md` con un doppio clic, fai clic su **Imposta come predefinita** nella barra che chiede “Aprire i file Markdown con Washi per impostazione predefinita?”, oppure usa Impostazioni → File → File Markdown. **Non ora** nasconde la barra per sempre; il pulsante nelle Impostazioni resta.

## Scrivere {#write}

Premi <kbd>cmd-n</kbd> per una nuova scheda e inizia a scrivere. Il Markdown diventa formattazione mentre digiti:

```markdown
# Lista della spesa

- [ ] Pane
- [x] Latte **fresco**
```

Qui `# ` diventa un titolo, `- [ ] ` una casella di controllo e `**fresco**` testo in grassetto. Il file conserva il Markdown, così qualsiasi altro editor può leggerlo. Vedi [Scrivere in Markdown](/docs/writing/) per tutto ciò che puoi digitare.

## Salvare {#save}

- <kbd>cmd-s</kbd> salva. La prima volta Washi chiede un nome e una cartella.
- <kbd>cmd-shift-s</kbd> salva una copia con un altro nome.
- La barra di stato indica **modificato** quando una nota ha modifiche non salvate e **salvato** quando è sul disco.

Non puoi perdere il testo non salvato chiudendo l'app. Le schede non salvate vengono conservate e ricompaiono all'avvio successivo, anche dopo un crash.

Quando salvi, Washi riscrive solo le parti che hai modificato. I blocchi che non hai toccato restano esattamente com'erano, byte per byte, così un file scritto con un altro editor mantiene il suo stile.

Se una nota cambia sul disco mentre in Washi ha modifiche non salvate, una barra ti chiede quale versione tenere: **Carica dal disco** o **Mantieni la mia versione**.

## Trovare una nota {#find-a-note}

- **Apertura rapida** (<kbd>cmd-p</kbd>): digita parte del nome di una nota e premi <kbd>enter</kbd>.
- **Cerca nella cartella** (<kbd>cmd-shift-f</kbd>): trova il testo in tutte le note della cartella nella barra laterale.
- **Trova nella nota** (<kbd>cmd-f</kbd>): evidenzia ogni corrispondenza mentre digiti.

## Schede {#tabs}

- Ogni nota si apre nella propria scheda. <kbd>cmd-w</kbd> la chiude.
- <kbd>ctrl-tab</kbd> e <kbd>ctrl-shift-tab</kbd>, oppure <kbd>cmd-shift-]</kbd> e <kbd>cmd-shift-[</kbd>, passano da una scheda all'altra.
- Fai clic destro su una scheda, oppure usa il menu Finestra, per chiudere le altre schede, le schede a destra o a sinistra, oppure tutte le schede.

## E poi {#next}

- [Abbreviazioni da tastiera](/docs/shortcuts/)
- [Impostazioni](/docs/settings/)
- [Domande e risposte](/docs/faq/)
