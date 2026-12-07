---
title: Písanie v Markdowne vo Washi: syntax s príkladmi
description: Čo písať vo Washi pre nadpisy, zoznamy, úlohy, tabuľky, kód, matematiku, diagramy, odkazy, wiki odkazy, obrázky, poznámky pod čiarou a upozornenia.
nav: Písanie v Markdowne
h1: Písanie v Markdowne
lead: Píšte v Markdowne a Washi text priebežne formátuje. Súbor si Markdown ponechá, takže ho prečíta každá iná aplikácia.
---

## Ako to funguje {#how-it-works}

Washi nemá samostatný náhľad. Keď na začiatok riadka napíšete `## `, riadok sa hneď zmení na nadpis. Keď uzavriete `**bold**`, hviezdičky zmiznú a slovo zhrubne. Jedno <kbd>cmd-z</kbd> vráti doslovný text, ak ste hviezdičky chceli.

Formátovať môžete aj skratkami a ponukou Formát, bez písania Markdownu. Ak chcete vidieť a upravovať surový Markdown, stlačte <kbd>cmd-/</kbd> pre [režim zdroja](/docs/views/#source-mode).

## Text {#text}

| Napíšete | Dostanete | Alebo stlačte |
|---|---|---|
| `**bold**` | **tučné** | <kbd>cmd-b</kbd> |
| `*italic*` | *kurzíva* | <kbd>cmd-i</kbd> |
| `~~struck~~` | prečiarknuté | <kbd>cmd-shift-x</kbd> |
| spätný apostrof na každej strane | `kód` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | zvýraznené | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (horný index) | |
| `H~2~O` | H₂O (dolný index, ak ho zapnete v Nastaveniach) | |
| `[Washi](https://washi.malikov.tech)` | odkaz | <kbd>cmd-k</kbd> |

Ak je vybraný text, napísaním `*`, `` ` `` alebo `~` ho touto značkou obalíte. Výber obalia aj zátvorky a úvodzovky.

<kbd>shift-enter</kbd> začne nový riadok v tom istom odseku.

## Nadpisy {#headings}

Na začiatok riadka napíšte jeden až šesť znakov `#` a medzeru:

```markdown
# Nadpis 1
## Nadpis 2
### Nadpis 3
```

Alebo stlačte <kbd>cmd-1</kbd> až <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> zmení nadpis späť na bežný text. Nadpisy sa zobrazujú v Osnove na bočnom paneli (<kbd>cmd-shift-2</kbd>); kliknutím na nadpis naň prejdete.

## Zoznamy a úlohy {#lists-and-tasks}

| Na začiatok riadka napíšete | Dostanete |
|---|---|
| `- ` alebo `* ` alebo `+ ` | zoznam s odrážkami |
| `1. ` | číslovaný zoznam |
| `[ ] ` alebo `- [ ] ` | nesplnenú úlohu |
| `[x] ` | splnenú úlohu |
| `> ` | citát |
| `---` a <kbd>enter</kbd> | vodorovnú čiaru |

- <kbd>tab</kbd> odsadí položku zoznamu, <kbd>shift-tab</kbd> ju vráti späť.
- <kbd>enter</kbd> na prázdnej položke zoznam ukončí.
- Kliknutím na začiarkavacie políčko úlohu označíte.
- Skratky z ponuky Formát: zoznam s odrážkami <kbd>cmd-alt-u</kbd>, číslovaný zoznam <kbd>cmd-alt-o</kbd>, zoznam úloh <kbd>cmd-alt-x</kbd>, citát <kbd>cmd-alt-q</kbd>.

## Upozornenia {#alerts}

Upozornenia v štýle GitHubu sú citáty so štítkom v prvom riadku:

```markdown
> [!TIP]
> Stlačením Esc opustíte režim písacieho stroja.
```

Štítky sú `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` a `[!CAUTION]`. Každý má vlastnú farbu.

## Tabuľky {#tables}

Napíšte riadok hlavičky a stlačte <kbd>enter</kbd>:

```markdown
| Názov | Cena |
```

Washi vytvorí tabuľku s touto hlavičkou a jedným prázdnym riadkom. Tabuľku môžete vložiť aj skratkou <kbd>cmd-alt-t</kbd>. Potom:

- <kbd>tab</kbd> a <kbd>shift-tab</kbd> presúvajú medzi bunkami. <kbd>tab</kbd> v poslednej bunke pridá riadok.
- <kbd>cmd-alt-up</kbd> a <kbd>cmd-alt-down</kbd> vložia riadok nad alebo pod.
- <kbd>cmd-alt-left</kbd> a <kbd>cmd-alt-right</kbd> vložia stĺpec vľavo alebo vpravo.
- <kbd>cmd-alt-backspace</kbd> vymaže riadok alebo stĺpec.
- Úchyt vedľa riadka alebo nad stĺpcom otvorí ponuku: vloženie, vymazanie a zarovnanie stĺpca.
- <kbd>cmd-enter</kbd> opustí tabuľku a presunie vás na riadok za ňou.

Bunky skopírované z Excelu, Numbers alebo Google Sheets sa vložia ako tabuľka.

## Kód {#code}

Napíšte tri spätné apostrofy a názov jazyka, potom <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Alebo stlačte <kbd>cmd-alt-c</kbd>. Kód sa zafarbí podľa svojho jazyka. Keď je kurzor v bloku kódu, v jeho rohu sa objaví tlačidlo jazyka. Čísla riadkov môžete zapnúť v [Nastaveniach](/docs/settings/#typing).

Blok kódu opustíte stlačením <kbd>enter</kbd> na jeho prázdnom poslednom riadku alebo šípkou nadol na konci poznámky.

## Matematika {#math}

Vzorce používajú syntax LaTeXu a vykresľuje ich KaTeX:

```markdown
V texte: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> vloží blok vzorca. Chémia funguje cez `\ce{…}`, napríklad `$\ce{H2O}$`.

## Diagramy {#diagrams}

Bloky kódu Mermaid sa vykreslia ako diagramy:

````markdown
```mermaid
graph LR
  Nápad --> Koncept --> Hotovo
```
````

Fungujú vývojové diagramy, sekvenčné diagramy, Ganttove diagramy, koláčové grafy aj ďalšie typy Mermaid.

## Odkazy {#links}

- Vyberte text a stlačením <kbd>cmd-k</kbd> pridajte odkaz. Keď je kurzor v odkaze, malý panel ukáže jeho adresu; <kbd>cmd-k</kbd> ho otvorí na úpravu.
- Odkaz otvoríte kliknutím s <kbd>cmd|ctrl</kbd>, alebo umiestnite doň kurzor a stlačte <kbd>cmd-enter</kbd>.
- Odkazy na iné poznámky sú relatívne voči poznámke: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` otvorí poznámku na danom nadpise. `[Ideas](ideas)` nájde `ideas.md`.
- `[Up](#top)` preskočí na nadpis v tej istej poznámke.
- Odkazy na iné súbory ich otvoria v ich vlastných aplikáciách.

### Wiki odkazy {#wiki-links}

Ak napíšete názov poznámky do dvojitých hranatých zátvoriek, odkážete na ňu odkiaľkoľvek v priečinku:

```markdown
Pozrite [[Plan]], [[Plan#Step 2]] alebo [[Plan|plán]].
```

Po napísaní `[[` sa zobrazí zoznam poznámok v priečinku. Ak žiadna poznámka s takým názvom neexistuje, otvorením odkazu sa vytvorí. Pri exporte sa wiki odkazy zmenia na bežné odkazy.

## Obrázky {#pictures}

```markdown
![Mačka na klávesnici](assets/cat.jpg)
```

- Presuňte obrázok do poznámky: skopíruje sa do priečinka `assets` vedľa poznámky a prepojí sa.
- Alebo obrázok vyberte cez Formát → Obrázok…: vloží sa na miesto kurzora a rovnako sa skopíruje do `assets`.
- Kliknutím na obrázok nastavíte jeho veľkosť (Pôvodná alebo 25 až 100 % stĺpca) a popis.
- Obrázok z webu môžete tlačidlom **Uložiť do assets** uložiť do `assets`, aby poznámka fungovala aj offline.

## Poznámky pod čiarou a obsah {#footnotes-and-contents}

```markdown
Washi ukladá obyčajné súbory.[^1]

[^1]: Presnejšie Markdown.
```

Riadok s `[TOC]` zobrazí obsah zostavený z nadpisov.

## HTML {#html}

HTML, ktoré používajú súbory README, sa vykreslí ako na GitHube: `<p align="center">`, `<img width="200">`, `<details>` a `<summary>`, `<kbd>`, `<b>`, `<br>`, odkazy a tabuľky. `<video>`, `<audio>` a `<iframe>` sa zobrazia ako karty, ktoré sa otvoria kliknutím. Kliknutím na blok HTML upravíte jeho zdrojový kód.

## Pomoc pri písaní {#typing-help}

Každú z týchto funkcií môžete vypnúť v [Nastaveniach](/docs/settings/#typing).

| Funkcia | Príklad |
|---|---|
| Uzatvárať zátvorky a úvodzovky | `(` pridá `)`; `"` pridá uzatváracie úvodzovky |
| Inteligentná interpunkcia | z `--` bude —, z `...` bude …, z `"text"` bude „text“ |
| Kódy emoji | z `:smile:` bude 😄; po napísaní `:sm` sa ponúkne zoznam |
| Pravopis | slová s chybami majú červené bodky; návrhy zobrazíte kliknutím pravým tlačidlom |

Inteligentná interpunkcia nikdy nemení text v kóde.

## Ponuka pravého tlačidla {#right-click-menu}

Kliknite pravým tlačidlom kamkoľvek na stránku a dostanete príkazy, ktoré pri písaní potrebujete:

- na slove s chybou najprv návrhy opráv, potom **Naučiť pravopis** a **Ignorovať pravopis**;
- Vystrihnúť, Kopírovať, Vložiť a Vložiť ako obyčajný text;
- **Formát**: tučné, kurzíva, prečiarknutie, zvýraznenie, kód v texte a odkaz;
- **Štýl odseku**: bežný text, nadpisy 1 až 6, citát a zoznamy;
- **Vloženie**: tabuľka, obrázok, blok kódu, blok vzorca a vodorovná čiara;
- **Tabuľka**, vnútri tabuľky: pridanie riadkov a stĺpcov alebo odstránenie riadka či stĺpca, v ktorom je kurzor.

Kliknutie pravým tlačidlom kurzor nepresunie: príkaz pracuje s výberom alebo vkladá na miesto kurzora.

## Vkladanie {#pasting}

- Text skopírovaný z Wordu, Google Docs, Pages alebo webovej stránky sa vloží ako čistý Markdown.
- <kbd>cmd-shift-v</kbd> vloží obyčajný text bez formátovania.
- Pri kopírovaní z Washi dostanú ostatné aplikácie formátovaný text.
