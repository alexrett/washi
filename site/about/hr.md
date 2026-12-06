---
title: O Washiju – besplatan Markdown uređivač za sve uređaje
description: Zašto Washi postoji, što obećava, kako je izrađen u Rustu na GPUI-ju i što slijedi. Besplatan na pet platformi, otvoreni kod, bez praćenja.
nav: O projektu
h1: O Washiju
lead: Markdown uređivač kakav sam želio za sebe: na svim svojim uređajima, besplatan i bez ikakve registracije.
---

## Zašto sam ga napravio {#why}

Godinama sam koristio Typoru i uglavnom sam bio zadovoljan. Onda sam se zapitao daje li mi sve što trebam, a odgovor je bio „ne”, i to dvaput.

- Htio sam isti uređivač na telefonu, a Typora nema mobilnu aplikaciju.
- Licenca vrijedi na tri uređaja. Da biste dodali novi, morate se odreći jednog od njih. I zašto bi uređivač teksta uopće trebao stajati novca?

Drugih uređivača naravno ima. Obsidian je dobar, ali sinkronizacija i objavljivanje su [plaćene usluge](/obsidian-alternative/). Čini se da je dosad svatko napisao svoj uređivač, ali oni koje sam isprobao bili su ili plaćeni ili im je nedostajalo nešto što koristim svaki dan.

Pa sam napisao Washi. To je uređivač u kojem sada pišem svaki dan.

## Što Washi obećava {#promises}

- **Besplatno, na svim platformama.** Mac, Windows, Linux, iPhone i iPad te Android. Bez probnog razdoblja, bez plaćene razine, bez licencnih ključeva. Ovo neće postati komercijalni proizvod.
- **Vaše su bilješke obične datoteke.** Svaka je bilješka `.md` datoteka u mapi koju sami odaberete. Otvorit će ih bilo koji drugi uređivač, danas i za dvadeset godina.
- **Bez računa, bez praćenja.** Bez telemetrije, analitike i oglasa. Aplikacija se spaja na mrežu samo kad to od nje zatražite: za sinkronizaciju s Gitom, za prikaz slike s weba na koju bilješka upućuje ili za preuzimanje Pandoca.
- **Bez automatskih ažuriranja.** Nove verzije dolaze iz trgovine, Homebrewa ili GitHuba kad ih sami odlučite instalirati.
- **Otvoreni kod.** Kod je na [GitHubu](https://github.com/alexrett/washi). Ako ne vjerujete gotovoj verziji, izgradite je sami.

## Što može {#features}

- Markdown koji već dok tipkate izgleda kao gotov tekst: tablice, popisi zadataka, kod s isticanjem, fusnote, poveznice među bilješkama. Jedna tipka prebacuje na izvorni tekst.
- Formule u LaTeX-u i Mermaid dijagrami nacrtani izravno u bilješci.
- Izvoz u PDF, Word, HTML, EPUB i LaTeX.
- Provjera pravopisa vašeg sustava, na vašim jezicima.
- Jednostavni slajdovi pisani u Markdownu, u stilu [Marp](https://marp.app/).
- Asistent koji koristi AI alat koji već imate, poput Claude Code, Codex, Gemini CLI ili Ollama, izravno u aplikaciji za računalo. Washi nema vlastitu AI uslugu.
- Malo toga što ometa: gotovo sve ima prečac, postoje način fokusa i način pisaćeg stroja, a veličina teksta mijenja se jednim pritiskom tipke.
- Svijetla i tamna shema boja te vlastite teme.
- Ništa ne treba spremati ručno. Počnite pisati i bilješka je već spremljena u aplikaciji dok joj ne date mjesto na disku, kao u Sublime Textu.
- Tri načina da imate bilješke na više uređaja:
  - pošaljite bilješku putem bilo koje aplikacije na uređaju;
  - držite mapu u iCloud Driveu, Dropboxu, OneDriveu ili drugoj sinkronizaciji mapa;
  - sinkronizirajte s Gitom. Git je ugrađen u aplikacije za telefon i tablet. Na računalu Washi koristi Git koji imate, uz pomoćnika u aplikaciji.
- U izradi: raspored za sklopivi iPhone Duo.

Sve je opisano korak po korak u [korisničkom vodiču](/docs/).

## Kako je izrađen {#how}

Washi je napisan u Rustu i sam crta svoje sučelje pomoću [GPUI](https://www.gpui.rs/)-ja, okvira na kojem je izgrađen uređivač [Zed](https://zed.dev/). Unutra nema web-stranice: brzo se pokreće i ostaje lagan.

Jedan kod služi svih pet platformi. GPUI radi na Macu, Windowsima i Linuxu; za iPhone, iPad i Android Washi ima vlastite prilagodbe. Sučelje je prevedeno na 34 jezika, kao i ova stranica.

Prvi redak napisan je 29. studenoga 2026., a verzija 1.0 izašla je isti dan. U prvom tjednu Washi je imao 14 izdanja. Većina koda napisana je zajedno s AI asistentom za programiranje: svaki programer koji drži do sebe mora jednom napisati uređivač teksta, a ovo je moj.

Svako se izdanje gradi za svih pet platformi na besplatnim GitHubovim strojevima. To traje, pa će izdanja izlaziti svaka dva do četiri tjedna.

## Što slijedi {#next}

- Manje aplikacije: verzije još sadrže mnogo podataka za otklanjanje pogrešaka.
- Brže otvaranje velikih datoteka.
- Dorada na svim platformama. Najviše testiram na Macu i iPhoneu; Windows, Linux i Android rade, ali trebaju više pažnje.
- Općenito bolji osjećaj, u sitnim detaljima.
- Više automatskih testova na svim platformama.

## Zahvale {#thanks}

Washija ne bi bilo bez Zedova tima i zajednice i njihova GPUI-ja. Oslanja se i na [Typst](https://typst.app/) za PDF i slajdove, RaTeX za formule, merman za Mermaid, cosmic-text za tekst, syntect i tree-sitter za isticanje koda, libgit2 za Git na telefonima, [Pandoc](https://pandoc.org/) za EPUB i LaTeX te mnoge druge projekte otvorenog koda.

## Pridružite se {#join}

Ako vam je ovakav način rada blizak, dobro došli. Koristite Washi, [prijavljujte probleme i ideje](https://github.com/alexrett/washi/issues) i šaljite izmjene na [GitHubu](https://github.com/alexrett/washi). Pisanje teksta treba biti ugodno, na bilo kojem uređaju, i besplatno.
