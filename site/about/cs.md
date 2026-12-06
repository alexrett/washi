---
title: O Washi – bezplatný editor Markdownu pro všechna zařízení
description: Proč Washi vznikl, co slibuje, jak je postavený v Rustu na GPUI a co přijde dál. Zdarma na pěti platformách, otevřený kód, žádné sledování.
nav: O projektu
h1: O Washi
lead: Editor Markdownu, jaký jsem chtěl pro sebe: na všech mých zařízeních, zdarma a bez jakékoli registrace.
---

## Proč jsem ho udělal {#why}

Roky jsem používal Typoru a byl jsem s ní většinou spokojený. Pak jsem se sám sebe zeptal, jestli mi dává všechno, co potřebuji, a odpověď byla „ne“, a to dvakrát.

- Chtěl jsem stejný editor v telefonu, a Typora mobilní aplikaci nemá.
- Licence platí na třech zařízeních. Když chcete přidat nové, musíte se jednoho z nich vzdát. A proč by vůbec měl textový editor něco stát?

Jiné editory samozřejmě existují. Obsidian je dobrý, ale synchronizace a publikování jsou [placené služby](/obsidian-alternative/). Zdá se, že už každý napsal vlastní editor, ale ty, které jsem zkoušel, byly buď placené, nebo jim chybělo něco, co používám každý den.

Tak jsem napsal Washi. Je to editor, ve kterém teď píšu každý den.

## Co Washi slibuje {#promises}

- **Zdarma, na všech platformách.** Mac, Windows, Linux, iPhone a iPad a Android. Žádná zkušební doba, žádný placený tarif, žádné licenční klíče. Komerčním produktem se nestane.
- **Vaše poznámky jsou obyčejné soubory.** Každá poznámka je soubor `.md` ve složce, kterou si vyberete. Otevře je jakýkoli jiný editor, dnes i za dvacet let.
- **Žádný účet, žádné sledování.** Žádná telemetrie, analytika ani reklamy. Aplikace se připojuje k síti, jen když ji o to požádáte: aby synchronizovala přes Git, zobrazila obrázek z webu, na který poznámka odkazuje, nebo stáhla Pandoc.
- **Žádné automatické aktualizace.** Nové verze přicházejí z obchodu, z Homebrew nebo z GitHubu, až se je sami rozhodnete nainstalovat.
- **Otevřený kód.** Kód je na [GitHubu](https://github.com/alexrett/washi). Pokud sestavení nevěříte, sestavte si ho sami.

## Co umí {#features}

- Markdown, který už při psaní vypadá jako hotový text: tabulky, seznamy úkolů, kód se zvýrazněním, poznámky pod čarou, odkazy mezi poznámkami. Jedna klávesa přepne na zdrojový text.
- Vzorce v LaTeXu a diagramy Mermaid vykreslené přímo v poznámce.
- Export do PDF, Wordu, HTML, EPUB a LaTeXu.
- Kontrola pravopisu vašeho vlastního systému, ve vašich jazycích.
- Jednoduché prezentace psané v Markdownu, ve stylu [Marp](https://marp.app/).
- Asistent, který používá AI nástroj, jaký už máte, třeba Claude Code, Codex, Gemini CLI nebo Ollama, přímo v desktopové aplikaci. Washi žádnou vlastní AI službu nemá.
- Málo rozptýlení: téměř všechno má klávesovou zkratku, je tu režim soustředění a režim psacího stroje a velikost textu se mění jedním stiskem.
- Světlé a tmavé barevné schéma a vlastní motivy.
- Nic není třeba ukládat ručně. Začněte psát a poznámka je už uložená v aplikaci, dokud jí nedáte místo na disku, stejně jako v Sublime Text.
- Tři způsoby, jak mít poznámky na více zařízeních:
  - poslat poznámku přes libovolnou aplikaci v zařízení;
  - mít složku v iCloud Drive, Dropboxu, OneDrive nebo jiné synchronizaci složek;
  - synchronizovat přes Git. Git je vestavěný v aplikacích pro telefon a tablet. Na počítači Washi používá Git, který máte, s pomocníkem v aplikaci.
- Rozpracováno: rozvržení pro skládací iPhone Duo.

Vše je krok za krokem popsáno v [uživatelské příručce](/docs/).

## Jak je postavený {#how}

Washi je napsaný v Rustu a své rozhraní kreslí sám pomocí [GPUI](https://www.gpui.rs/), frameworku, na kterém stojí editor [Zed](https://zed.dev/). Uvnitř není žádná webová stránka: startuje rychle a zůstává lehký.

Jeden kód slouží všem pěti platformám. GPUI běží na Macu, Windows a Linuxu; pro iPhone, iPad a Android má Washi vlastní porty. Rozhraní je přeložené do 34 jazyků, stejně jako tento web.

První řádek vznikl 29. listopadu 2026 a verze 1.0 vyšla týž den. Za první týden měl Washi 14 vydání. Většinu kódu jsem napsal spolu s AI asistentem pro programování: každý vývojář, který něco dá sám na sebe, musí jednou napsat textový editor, a tohle je ten můj.

Každé vydání se sestavuje pro všech pět platforem na bezplatných strojích GitHubu. To chvíli trvá, takže vydání budou vycházet jednou za dva až čtyři týdny.

## Co přijde dál {#next}

- Menší aplikace: sestavení zatím obsahují spoustu ladicích informací.
- Rychlejší otevírání velkých souborů.
- Vyladění na všech platformách. Nejvíc testuji na Macu a iPhonu; Windows, Linux a Android fungují, ale potřebují víc pozornosti.
- Celkově lepší dojem, v drobnostech.
- Víc automatických testů na všech platformách.

## Poděkování {#thanks}

Washi by nevznikl bez týmu a komunity Zed a jejich GPUI. Stojí také na [Typst](https://typst.app/) pro PDF a prezentace, RaTeX pro vzorce, merman pro Mermaid, cosmic-text pro text, syntect a tree-sitter pro zvýrazňování kódu, libgit2 pro Git v telefonech, [Pandoc](https://pandoc.org/) pro EPUB a LaTeX a mnoha dalších open source projektech.

## Přidejte se {#join}

Pokud je vám takový přístup blízký, vítejte. Používejte Washi, [hlaste problémy a nápady](https://github.com/alexrett/washi/issues) a posílejte změny na [GitHub](https://github.com/alexrett/washi). Psaní textu má být pohodlné, na jakémkoli zařízení, a zdarma.
