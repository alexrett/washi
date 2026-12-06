---
title: Despre Washi – editor Markdown gratuit pe orice dispozitiv
description: De ce există Washi, ce promite, cum e construit în Rust pe GPUI și ce urmează. Gratuit pe cinci platforme, open source, fără urmărire.
nav: Despre
h1: Despre Washi
lead: Un editor Markdown pe care mi l-am dorit pentru mine, pe toate dispozitivele mele, gratuit și fără niciun cont de creat.
---

## De ce l-am făcut {#why}

Am folosit Typora ani la rând și, în mare, am fost mulțumit. Apoi m-am întrebat dacă îmi oferă tot ce am nevoie, iar răspunsul a fost „nu”, de două ori.

- Voiam același editor și pe telefon, iar Typora nu are aplicație mobilă.
- O licență merge pe trei dispozitive. Ca să adaugi unul nou, trebuie să renunți la altul. Și, la urma urmei, de ce ar costa bani un editor de text?

Există, desigur, și alte editoare. Obsidian e unul bun, dar sincronizarea și publicarea sunt [servicii plătite](/obsidian-alternative/). Pare că fiecare și-a scris deja propriul editor, dar cele pe care le-am încercat fie erau plătite, fie le lipsea ceva ce folosesc în fiecare zi.

Așa că am scris Washi. Acum e editorul în care scriu zilnic.

## Ce promite Washi {#promises}

- **Gratuit, pe orice platformă.** Mac, Windows, Linux, iPhone și iPad, plus Android. Fără perioadă de probă, fără variantă plătită, fără chei de licență. Nu va deveni un produs comercial.
- **Notițele tale sunt fișiere simple.** Fiecare notiță e un fișier `.md` într-un dosar ales de tine. Orice alt editor le deschide, azi și peste douăzeci de ani.
- **Fără cont, fără urmărire.** Fără telemetrie, fără statistici, fără reclame. Aplicația folosește rețeaua doar când îi ceri tu: ca să sincronizeze cu Git, să afișeze o imagine de pe web spre care trimite o notiță sau să descarce Pandoc.
- **Fără actualizări automate.** Versiunile noi vin din magazin, din Homebrew sau de pe GitHub, atunci când alegi tu să le instalezi.
- **Open source.** Codul e pe [GitHub](https://github.com/alexrett/washi). Dacă nu ai încredere într-o versiune compilată, compileaz-o singur.

## Ce poate face {#features}

- Markdown care arată ca textul final chiar în timp ce tastezi: tabele, liste de sarcini, cod evidențiat, note de subsol, legături între notițe. O singură tastă te duce la sursă.
- Formule în LaTeX și diagrame Mermaid desenate direct în notiță.
- Export în PDF, Word, HTML, EPUB și LaTeX.
- Verificarea ortografiei a propriului tău sistem, în limbile tale.
- Diapozitive simple scrise în Markdown, în stilul [Marp](https://marp.app/).
- Un asistent care folosește instrumentul AI pe care îl ai deja, precum Claude Code, Codex, Gemini CLI sau Ollama, direct în aplicația pentru desktop. Washi nu are un serviciu AI propriu.
- Puține lucruri care să te distragă: aproape totul are o scurtătură, există mod concentrare și mod mașină de scris, iar mărimea textului se schimbă dintr-o tastă.
- Scheme de culori luminoasă și întunecată, plus teme proprii.
- Nimic de salvat de mână. Începi să scrii și notița e deja păstrată în aplicație până îi dai un loc pe disc, cum face și Sublime Text.
- Trei moduri de a avea notițele pe mai multe dispozitive:
  - trimiți o notiță prin orice aplicație de pe dispozitiv;
  - ții dosarul în iCloud Drive, Dropbox, OneDrive sau orice altă sincronizare de dosare;
  - sincronizezi cu Git. Git e integrat în aplicațiile pentru telefon și tabletă. Pe calculator, Washi folosește Git-ul pe care îl ai, cu un ajutor în aplicație.
- În lucru: un aspect pentru pliabilul iPhone Duo.

Totul e descris pas cu pas în [ghid](/docs/).

## Cum e construit {#how}

Washi e scris în Rust și își desenează singur interfața cu [GPUI](https://www.gpui.rs/), framework-ul din spatele editorului [Zed](https://zed.dev/). Nu are nicio pagină web înăuntru: pornește repede și rămâne ușor.

O singură bază de cod servește toate cele cinci platforme. GPUI rulează pe Mac, Windows și Linux; pentru iPhone, iPad și Android, Washi are propriile porturi. Interfața e tradusă în 34 de limbi, la fel ca acest site.

Primul rând a fost scris pe 29 noiembrie 2026, iar versiunea 1.0 a apărut în aceeași zi. În prima săptămână, Washi a avut 14 versiuni. Cea mai mare parte a codului am scris-o împreună cu un asistent AI de programare: orice dezvoltator care se respectă trebuie să-și scrie la un moment dat propriul editor de text, iar acesta e al meu.

Fiecare versiune e compilată pentru toate cele cinci platforme pe mașinile gratuite de build ale GitHub. Asta durează, așa că versiunile noi vor apărea o dată la două–patru săptămâni.

## Ce urmează {#next}

- Aplicații mai mici: versiunile compilate conțin încă multe informații de depanare.
- Deschiderea mai rapidă a fișierelor mari.
- Finisaje pe toate platformele. Testez mai ales pe Mac și iPhone; Windows, Linux și Android funcționează, dar au nevoie de mai multă atenție.
- O senzație mai bună în ansamblu, în detalii mici.
- Mai multe teste automate pe toate platformele.

## Mulțumiri {#thanks}

Washi n-ar exista fără echipa și comunitatea Zed și GPUI-ul lor. Se sprijină și pe [Typst](https://typst.app/) pentru PDF și diapozitive, RaTeX pentru formule, merman pentru Mermaid, cosmic-text pentru text, syntect și tree-sitter pentru evidențierea codului, libgit2 pentru Git pe telefoane, [Pandoc](https://pandoc.org/) pentru EPUB și LaTeX și multe alte proiecte open source.

## Alătură-te {#join}

Dacă îți e apropiat felul acesta de a face lucrurile, bine ai venit. Folosește Washi, [semnalează probleme și idei](https://github.com/alexrett/washi/issues) și trimite modificări pe [GitHub](https://github.com/alexrett/washi). Scrisul ar trebui să fie comod, pe orice dispozitiv, și gratuit.
