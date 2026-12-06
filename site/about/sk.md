---
title: O Washi – bezplatný editor Markdownu pre všetky zariadenia
description: Prečo Washi vznikol, čo sľubuje, ako je postavený v Ruste na GPUI a čo príde ďalej. Zadarmo na piatich platformách, otvorený kód, žiadne sledovanie.
nav: O projekte
h1: O Washi
lead: Editor Markdownu, aký som chcel pre seba: na všetkých mojich zariadeniach, zadarmo a bez akejkoľvek registrácie.
---

## Prečo som ho urobil {#why}

Roky som používal Typoru a bol som s ňou väčšinou spokojný. Potom som sa sám seba spýtal, či mi dáva všetko, čo potrebujem, a odpoveď bola „nie“, a to dvakrát.

- Chcel som rovnaký editor v telefóne, a Typora mobilnú aplikáciu nemá.
- Licencia platí na troch zariadeniach. Ak chcete pridať nové, musíte sa jedného z nich vzdať. A prečo by vôbec mal textový editor niečo stáť?

Iné editory, samozrejme, existujú. Obsidian je dobrý, ale synchronizácia a publikovanie sú [platené služby](/obsidian-alternative/). Zdá sa, že už každý napísal vlastný editor, ale tie, ktoré som skúšal, boli buď platené, alebo im chýbalo niečo, čo používam každý deň.

Tak som napísal Washi. Je to editor, v ktorom teraz píšem každý deň.

## Čo Washi sľubuje {#promises}

- **Zadarmo, na všetkých platformách.** Mac, Windows, Linux, iPhone a iPad a Android. Žiadna skúšobná doba, žiadny platený program, žiadne licenčné kľúče. Komerčným produktom sa nestane.
- **Vaše poznámky sú obyčajné súbory.** Každá poznámka je súbor `.md` v priečinku, ktorý si vyberiete. Otvorí ich akýkoľvek iný editor, dnes aj o dvadsať rokov.
- **Žiadny účet, žiadne sledovanie.** Žiadna telemetria, analytika ani reklamy. Aplikácia sa pripája k sieti, len keď ju o to požiadate: aby synchronizovala cez Git, zobrazila obrázok z webu, na ktorý poznámka odkazuje, alebo stiahla Pandoc.
- **Žiadne automatické aktualizácie.** Nové verzie prichádzajú z obchodu, z Homebrew alebo z GitHubu, keď sa ich sami rozhodnete nainštalovať.
- **Otvorený kód.** Kód je na [GitHube](https://github.com/alexrett/washi). Ak zostaveniu neveríte, zostavte si ho sami.

## Čo dokáže {#features}

- Markdown, ktorý už pri písaní vyzerá ako hotový text: tabuľky, zoznamy úloh, kód so zvýraznením, poznámky pod čiarou, odkazy medzi poznámkami. Jeden kláves prepne na zdrojový text.
- Vzorce v LaTeXe a diagramy Mermaid vykreslené priamo v poznámke.
- Export do PDF, Wordu, HTML, EPUB a LaTeXu.
- Kontrola pravopisu vášho vlastného systému, vo vašich jazykoch.
- Jednoduché prezentácie písané v Markdowne, v štýle [Marp](https://marp.app/).
- Asistent, ktorý používa AI nástroj, aký už máte, napríklad Claude Code, Codex, Gemini CLI alebo Ollama, priamo v desktopovej aplikácii. Washi nemá vlastnú AI službu.
- Málo rozptýlenia: takmer všetko má klávesovú skratku, je tu režim sústredenia a režim písacieho stroja a veľkosť textu sa mení jedným stlačením.
- Svetlá a tmavá farebná schéma a vlastné motívy.
- Nič netreba ukladať ručne. Začnite písať a poznámka je už uložená v aplikácii, kým jej nedáte miesto na disku, rovnako ako v Sublime Text.
- Tri spôsoby, ako mať poznámky na viacerých zariadeniach:
  - poslať poznámku cez ľubovoľnú aplikáciu v zariadení;
  - mať priečinok v iCloud Drive, Dropboxe, OneDrive alebo inej synchronizácii priečinkov;
  - synchronizovať cez Git. Git je zabudovaný v aplikáciách pre telefón a tablet. Na počítači Washi používa Git, ktorý máte, s pomocníkom v aplikácii.
- Rozpracované: rozloženie pre skladací iPhone Duo.

Všetko je krok za krokom opísané v [používateľskej príručke](/docs/).

## Ako je postavený {#how}

Washi je napísaný v Ruste a svoje rozhranie kreslí sám pomocou [GPUI](https://www.gpui.rs/), frameworku, na ktorom stojí editor [Zed](https://zed.dev/). Vnútri nie je žiadna webová stránka: štartuje rýchlo a zostáva ľahký.

Jeden kód slúži všetkým piatim platformám. GPUI beží na Macu, Windows a Linuxe; pre iPhone, iPad a Android má Washi vlastné porty. Rozhranie je preložené do 34 jazykov, rovnako ako tento web.

Prvý riadok vznikol 29. novembra 2026 a verzia 1.0 vyšla v ten istý deň. Za prvý týždeň mal Washi 14 vydaní. Väčšinu kódu som napísal spolu s AI asistentom na programovanie: každý vývojár, ktorý niečo dá sám na seba, musí raz napísať textový editor, a toto je ten môj.

Každé vydanie sa zostavuje pre všetkých päť platforiem na bezplatných strojoch GitHubu. To chvíľu trvá, takže vydania budú vychádzať raz za dva až štyri týždne.

## Čo príde ďalej {#next}

- Menšie aplikácie: zostavenia zatiaľ obsahujú veľa ladiacich informácií.
- Rýchlejšie otváranie veľkých súborov.
- Doladenie na všetkých platformách. Najviac testujem na Macu a iPhone; Windows, Linux a Android fungujú, ale potrebujú viac pozornosti.
- Celkovo lepší dojem, v drobnostiach.
- Viac automatických testov na všetkých platformách.

## Poďakovanie {#thanks}

Washi by nevznikol bez tímu a komunity Zed a ich GPUI. Stojí aj na [Typst](https://typst.app/) pre PDF a prezentácie, RaTeX pre vzorce, merman pre Mermaid, cosmic-text pre text, syntect a tree-sitter pre zvýrazňovanie kódu, libgit2 pre Git v telefónoch, [Pandoc](https://pandoc.org/) pre EPUB a LaTeX a mnohých ďalších open source projektoch.

## Pridajte sa {#join}

Ak je vám takýto prístup blízky, vitajte. Používajte Washi, [hláste problémy a nápady](https://github.com/alexrett/washi/issues) a posielajte zmeny na [GitHub](https://github.com/alexrett/washi). Písanie textu má byť pohodlné, na akomkoľvek zariadení, a zadarmo.
