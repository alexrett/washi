---
title: Informazioni su Washi: editor Markdown gratuito ovunque
description: Perché esiste Washi, cosa promette, com'è fatto in Rust con GPUI e cosa verrà dopo. Gratuito su cinque piattaforme, open source, nessun tracciamento.
nav: Informazioni
h1: Informazioni su Washi
lead: Un editor Markdown che volevo per me, su tutti i miei dispositivi, gratuito e senza registrazione.
---

## Perché l'ho fatto {#why}

Ho usato Typora per anni e ne ero quasi sempre contento. Poi mi sono chiesto se mi desse tutto quello che mi serviva, e la risposta è stata no, due volte.

- Volevo lo stesso editor sul telefono, e Typora non ha un'app mobile.
- Una licenza vale per tre dispositivi. Per aggiungerne uno nuovo bisogna rinunciare a uno dei tre. E poi, perché un editor di testo dovrebbe costare?

Ci sono altri editor, certo. Obsidian è un buon editor, ma la sincronizzazione e la pubblicazione sono [servizi a pagamento](/obsidian-alternative/). Ormai sembra che tutti abbiano scritto il proprio editor, ma quelli che ho provato erano a pagamento oppure mancava qualcosa che uso ogni giorno.

Così ho scritto Washi. Adesso è l'editor in cui scrivo ogni giorno.

## Cosa promette Washi {#promises}

- **Gratuito, su ogni piattaforma.** Mac, Windows, Linux, iPhone e iPad, e Android. Nessuna prova, nessuna versione a pagamento, nessuna chiave di licenza. Non diventerà un prodotto commerciale.
- **Le tue note sono semplici file.** Ogni nota è un file `.md` in una cartella che scegli tu. Qualsiasi altro editor le apre, oggi e fra vent'anni.
- **Nessun account, nessun tracciamento.** Niente telemetria, niente statistiche, niente pubblicità. L'app si collega alla rete solo quando glielo chiedi: per sincronizzare con Git, mostrare un'immagine dal web a cui rimanda una nota o scaricare Pandoc.
- **Nessun aggiornamento automatico.** Le nuove versioni arrivano dallo store, da Homebrew o da GitHub quando decidi di installarle.
- **Open source.** Il codice è su [GitHub](https://github.com/alexrett/washi). Se non ti fidi di una build, compilala da te.

## Cosa sa fare {#features}

- Markdown che appare come il testo finito mentre scrivi: tabelle, elenchi di attività, codice evidenziato, note a piè di pagina, link tra le note. Un tasto passa al sorgente.
- Formule in LaTeX e diagrammi Mermaid disegnati direttamente nella nota.
- Esportazione in PDF, Word, HTML, EPUB e LaTeX.
- Il controllo ortografico del tuo sistema, nelle tue lingue.
- Semplici diapositive scritte in Markdown, nello stile di [Marp](https://marp.app/).
- Un assistente che usa lo strumento di IA che hai già, come Claude Code, Codex, Gemini CLI o Ollama, direttamente nell'app desktop. Washi non ha un proprio servizio di IA.
- Poche distrazioni: quasi tutto ha un'abbreviazione da tastiera, c'è la modalità concentrazione e la modalità macchina da scrivere, e la dimensione del testo cambia con un tasto.
- Temi chiaro e scuro, e temi personalizzati.
- Niente da salvare a mano. Inizia a scrivere e la nota è già conservata nell'app finché non le dai un posto sul disco, come fa Sublime Text.
- Tre modi per avere le note su più dispositivi:
  - inviare una nota tramite qualsiasi app del dispositivo;
  - tenere la cartella in iCloud Drive, Dropbox, OneDrive o qualsiasi altro servizio di sincronizzazione di cartelle;
  - sincronizzare con Git. Git è integrato nelle app per telefono e tablet. Sul computer Washi usa il Git che hai già, con un aiuto nell'app.
- In lavorazione: un layout per l'iPhone Duo pieghevole.

Tutto è descritto passo per passo nella [guida](/docs/).

## Com'è fatto {#how}

Washi è scritto in Rust e disegna da sé la propria interfaccia con [GPUI](https://www.gpui.rs/), il framework dietro l'editor [Zed](https://zed.dev/). Dentro non c'è nessuna pagina web: si avvia in fretta e resta leggero.

Un'unica base di codice serve tutte e cinque le piattaforme. GPUI gira su Mac, Windows e Linux; per iPhone, iPad e Android Washi porta con sé i propri port. L'interfaccia è tradotta in 34 lingue, e così questo sito.

La prima riga è stata scritta il 29 novembre 2026, e la versione 1.0 è uscita lo stesso giorno. Nella prima settimana Washi ha avuto 14 versioni. Gran parte del codice è stata scritta insieme a un assistente di programmazione basato sull'IA: ogni sviluppatore che si rispetti prima o poi deve scrivere un editor di testo, e questo è il mio.

Ogni versione viene compilata per tutte e cinque le piattaforme sulle macchine di build gratuite di GitHub. Ci vuole tempo, quindi le versioni usciranno ogni due-quattro settimane.

## Cosa verrà dopo {#next}

- App più piccole: le build contengono ancora molte informazioni di debug.
- Apertura più veloce dei file grandi.
- Rifiniture su ogni piattaforma. Faccio la maggior parte dei test su Mac e iPhone; Windows, Linux e Android funzionano, ma hanno bisogno di più attenzione.
- Una sensazione d'uso migliore, nei piccoli dettagli.
- Più test automatici su ogni piattaforma.

## Grazie {#thanks}

Washi non esisterebbe senza il team e la comunità di Zed e il loro GPUI. Si basa anche su [Typst](https://typst.app/) per PDF e diapositive, RaTeX per le formule, merman per Mermaid, cosmic-text per il testo, syntect e tree-sitter per l'evidenziazione del codice, libgit2 per Git sui telefoni, [Pandoc](https://pandoc.org/) per EPUB e LaTeX, e molti altri progetti open source.

## Partecipa {#join}

Se questo modo di fare ti somiglia, benvenuto. Usa Washi, [segnala problemi e idee](https://github.com/alexrett/washi/issues) e invia modifiche su [GitHub](https://github.com/alexrett/washi). Scrivere dovrebbe essere comodo, su qualsiasi dispositivo, e gratuito.
