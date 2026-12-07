---
title: Psaní v Markdownu ve Washi: syntaxe s příklady
description: Co ve Washi napsat pro nadpisy, seznamy, úkoly, tabulky, kód, vzorce, diagramy, odkazy, wiki odkazy, obrázky, poznámky pod čarou a upozornění.
nav: Psaní v Markdownu
h1: Psaní v Markdownu
lead: Pište Markdown a Washi ho průběžně formátuje. Soubor si Markdown ponechá, takže ho přečte každá jiná aplikace.
---

## Jak to funguje {#how-it-works}

Washi nemá samostatný náhled. Když na začátek řádku napíšete `## `, řádek se okamžitě změní v nadpis. Když uzavřete `**tučné**`, hvězdičky zmizí a slovo se zobrazí tučně. Pokud jste hvězdičky chtěli, jedno <kbd>cmd-z</kbd> vrátí doslovný text.

Formátovat můžete i zkratkami a nabídkou Formát, aniž byste psali Markdown. Chcete-li vidět a upravovat surový Markdown, stiskněte <kbd>cmd-/</kbd> pro [režim zdroje](/docs/views/#source-mode).

## Text {#text}

| Napíšete | Dostanete | Nebo stiskněte |
|---|---|---|
| `**bold**` | **tučné** | <kbd>cmd-b</kbd> |
| `*italic*` | *kurzíva* | <kbd>cmd-i</kbd> |
| `~~struck~~` | přeškrtnutí | <kbd>cmd-shift-x</kbd> |
| zpětný apostrof z každé strany | `kód` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | zvýraznění | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (horní index) | |
| `H~2~O` | H₂O (dolní index, pokud je zapnutý v Nastavení) | |
| `[Washi](https://washi.malikov.tech)` | odkaz | <kbd>cmd-k</kbd> |

Když je vybraný text, napsáním `*`, `` ` `` nebo `~` ho touto značkou obalíte. Závorky a uvozovky výběr také obalí.

<kbd>shift-enter</kbd> začne nový řádek v rámci téhož odstavce.

## Nadpisy {#headings}

Na začátek řádku napište jeden až šest znaků `#` a mezeru:

```markdown
# Nadpis 1
## Nadpis 2
### Nadpis 3
```

Nebo stiskněte <kbd>cmd-1</kbd> až <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> změní nadpis zpět na běžný text. Nadpisy se zobrazují v Osnově bočního panelu (<kbd>cmd-shift-2</kbd>); kliknutím na nadpis na něj přejdete.

## Seznamy a úkoly {#lists-and-tasks}

| Na začátek řádku napíšete | Dostanete |
|---|---|
| `- ` nebo `* ` nebo `+ ` | seznam s odrážkami |
| `1. ` | číslovaný seznam |
| `[ ] ` nebo `- [ ] ` | nesplněný úkol |
| `[x] ` | splněný úkol |
| `> ` | citaci |
| `---` a <kbd>enter</kbd> | vodorovnou čáru |

- <kbd>tab</kbd> položku seznamu odsadí, <kbd>shift-tab</kbd> ji vrátí zpět.
- <kbd>enter</kbd> na prázdné položce seznam ukončí.
- Kliknutím na zaškrtávací políčko úkol zaškrtnete.
- Zkratky z nabídky Formát: seznam s odrážkami <kbd>cmd-alt-u</kbd>, číslovaný seznam <kbd>cmd-alt-o</kbd>, seznam úkolů <kbd>cmd-alt-x</kbd>, citace <kbd>cmd-alt-q</kbd>.

## Upozornění {#alerts}

Upozornění ve stylu GitHubu jsou citace se štítkem na prvním řádku:

```markdown
> [!TIP]
> Režim psacího stroje opustíte klávesou Esc.
```

Štítky jsou `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` a `[!CAUTION]`. Každý má vlastní barvu.

## Tabulky {#tables}

Napište řádek záhlaví a stiskněte <kbd>enter</kbd>:

```markdown
| Název | Cena |
```

Washi vytvoří tabulku s tímto záhlavím a jedním prázdným řádkem. Tabulku můžete vložit i zkratkou <kbd>cmd-alt-t</kbd>. Potom:

- <kbd>tab</kbd> a <kbd>shift-tab</kbd> přecházejí mezi buňkami. <kbd>tab</kbd> v poslední buňce přidá řádek.
- <kbd>cmd-alt-up</kbd> a <kbd>cmd-alt-down</kbd> vloží řádek nad nebo pod.
- <kbd>cmd-alt-left</kbd> a <kbd>cmd-alt-right</kbd> vloží sloupec vlevo nebo vpravo.
- <kbd>cmd-alt-backspace</kbd> smaže řádek nebo sloupec.
- Úchyt vedle řádku nebo nad sloupcem otevře nabídku: vložení, mazání a zarovnání sloupce.
- <kbd>cmd-enter</kbd> opustí tabulku a přejde na řádek za ní.

Buňky zkopírované z Excelu, Numbers nebo Google Sheets se vloží jako tabulka.

## Kód {#code}

Napište tři zpětné apostrofy a jazyk, pak <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Nebo stiskněte <kbd>cmd-alt-c</kbd>. Kód se obarví podle svého jazyka. Když je kurzor v bloku kódu, v jeho rohu se objeví tlačítko jazyka. Čísla řádků zapnete v [Nastavení](/docs/settings/#typing).

Blok kódu opustíte klávesou <kbd>enter</kbd> na jeho prázdném posledním řádku, nebo šipkou dolů na konci poznámky.

## Vzorce {#math}

Vzorce používají syntaxi LaTeXu a vykresluje je KaTeX:

```markdown
V textu: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> vloží blok vzorce. Chemie funguje přes `\ce{…}`, například `$\ce{H2O}$`.

## Diagramy {#diagrams}

Bloky kódu Mermaid se vykreslí jako diagramy:

````markdown
```mermaid
graph LR
  Nápad --> Koncept --> Hotovo
```
````

Fungují vývojové diagramy, sekvenční diagramy, Ganttovy diagramy, koláčové grafy i další typy Mermaid.

## Odkazy {#links}

- Vyberte text a stiskněte <kbd>cmd-k</kbd>, tím přidáte odkaz. Když je kurzor v odkazu, malý panel ukáže jeho adresu; <kbd>cmd-k</kbd> ho otevře k úpravám.
- Odkaz otevřete kliknutím se stisknutou klávesou <kbd>cmd|ctrl</kbd>, nebo do něj umístěte kurzor a stiskněte <kbd>cmd-enter</kbd>.
- Odkazy na jiné poznámky jsou relativní vůči poznámce: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` otevře poznámku na daném nadpisu. `[Ideas](ideas)` najde `ideas.md`.
- `[Up](#top)` přejde na nadpis v téže poznámce.
- Odkazy na jiné soubory je otevřou v jejich vlastních aplikacích.

### Wiki odkazy {#wiki-links}

Název poznámky ve dvojitých hranatých závorkách na ni odkáže, ať je ve složce kdekoli:

```markdown
Viz [[Plán]], [[Plán#Krok 2]] nebo [[Plán|plán]].
```

Po napsání `[[` se zobrazí seznam poznámek ve složce. Pokud poznámka s tímto názvem neexistuje, otevřením odkazu se vytvoří. Při exportu se wiki odkazy změní v běžné odkazy.

## Obrázky {#pictures}

```markdown
![Kočka na klávesnici](assets/cat.jpg)
```

- Přetáhněte obrázek do poznámky: zkopíruje se do složky `assets` vedle poznámky a vloží se na něj odkaz.
- Nebo obrázek vyberte přes Formát → Obrázek…: vloží se na místo kurzoru a stejně se zkopíruje do `assets`.
- Kliknutím na obrázek nastavíte jeho velikost (Původní, nebo 25 až 100 % sloupce) a popis.
- Obrázek z webu můžete tlačítkem **Uložit do assets** uložit do složky `assets`, aby poznámka fungovala i offline.

## Poznámky pod čarou a obsah {#footnotes-and-contents}

```markdown
Washi ukládá obyčejné soubory.[^1]

[^1]: Přesněji řečeno Markdown.
```

Řádek s `[TOC]` zobrazí obsah sestavený z nadpisů.

## HTML {#html}

HTML, které používají soubory README, se vykreslí jako na GitHubu: `<p align="center">`, `<img width="200">`, `<details>` a `<summary>`, `<kbd>`, `<b>`, `<br>`, odkazy a tabulky. `<video>`, `<audio>` a `<iframe>` se zobrazí jako karty, které se otevřou kliknutím. Kliknutím na blok HTML upravíte jeho zdroj.

## Pomoc při psaní {#typing-help}

Každou z těchto funkcí můžete vypnout v [Nastavení](/docs/settings/#typing).

| Funkce | Příklad |
|---|---|
| Uzavírat závorky a uvozovky | `(` přidá `)`; `"` přidá uzavírací uvozovku |
| Chytrá interpunkce | z `--` se stane —, z `...` …, z `"text"` „text“ |
| Kódy emoji | z `:smile:` se stane 😄; po napsání `:sm` se nabídne seznam |
| Pravopis | slova s chybou dostanou červené tečky; návrhy zobrazíte pravým tlačítkem |

Chytrá interpunkce nikdy nemění text uvnitř kódu.

## Nabídka pravého tlačítka {#right-click-menu}

Klikněte pravým tlačítkem kamkoli na stránku a dostanete příkazy, které při psaní potřebujete:

- na slově s chybou nejdřív návrhy oprav, pak **Naučit pravopis** a **Ignorovat pravopis**;
- Vyjmout, Kopírovat, Vložit a Vložit jako prostý text;
- **Formát**: tučné, kurzíva, přeškrtnutí, zvýraznění, kód v textu a odkaz;
- **Styl odstavce**: běžný text, nadpisy 1 až 6, citace a seznamy;
- **Vložení**: tabulka, obrázek, blok kódu, blok vzorce a vodorovná čára;
- **Tabulka**, uvnitř tabulky: přidání řádků a sloupců, nebo smazání řádku či sloupce, ve kterém je kurzor.

Kliknutí pravým tlačítkem kurzor nepřesune: příkaz pracuje s výběrem, nebo vkládá na místo kurzoru.

## Vkládání {#pasting}

- Text zkopírovaný z Wordu, Google Docs, Pages nebo webové stránky se vloží jako čistý Markdown.
- <kbd>cmd-shift-v</kbd> vloží prostý text bez formátování.
- Při kopírování z Washi dostanou ostatní aplikace formátovaný text.
