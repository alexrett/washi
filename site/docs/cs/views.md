---
title: Zobrazení ve Washi: režim zdroje, soustředění, motivy
description: Jak ve Washi fungují režim zdroje, režim soustředění, režim psacího stroje, boční panel, zvětšení a stavový řádek a jak vytvořit vlastní barevný motiv.
nav: Zobrazení a motivy
h1: Zobrazení a motivy
lead: Různé pohledy na poznámku: formátovaná nebo surová, se vším kolem, nebo úplně bez rušení, světlá nebo tmavá.
---

## Okno {#the-window}

- **Karty** nahoře: jedna pro každou otevřenou poznámku.
- **Boční panel** vlevo se třemi záložkami: **Soubory** (<kbd>cmd-shift-1</kbd>), **Osnova** (<kbd>cmd-shift-2</kbd>) a **Hledat** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> ho zobrazí nebo skryje. Šířku změníte přetažením jeho okraje.
- **Poznámka** uprostřed, ve sloupci širokém podle nastavení [Šířka sloupce](/docs/settings/#text).
- **Stavový řádek** dole: zda je poznámka uložená, počet slov, znaků a vět, doba čtení a tlačítka pro režim zdroje, režim psacího stroje, motiv a asistenta.
- **Asistent** vpravo, když je otevřený (<kbd>cmd-shift-a</kbd>).

## Režim zdroje {#source-mode}

<kbd>cmd-/</kbd> zobrazí poznámku jako surový Markdown, se všemi znaky `#`, `*` a `|`. Dalším stisknutím se vrátíte do formátovaného zobrazení. Když je režim zapnutý, stavový řádek ukazuje **zdroj**.

Režim zdroje platí pro jednu kartu: ostatní poznámky zůstanou formátované. Zkratky pro formátování a nabídka Formát fungují jen ve formátovaném zobrazení.

Soubory, které nejsou Markdown, například HTML, JSON nebo zdrojový kód, se vždy otevřou v režimu zdroje. Washi je nikdy nepřepíše jako Markdown.

## Režim psacího stroje {#typewriter-mode}

<kbd>f9</kbd> zapíná a vypíná režim psacího stroje. Najdete ho také v nabídce Zobrazení → Režim psacího stroje a jako tlačítko ve stavovém řádku.

V režimu psacího stroje:

- řádek, na kterém píšete, zůstává uprostřed okna jako u psacího stroje;
- karty, boční panel, stavový řádek a asistent jsou skryté, takže zbude jen text.

> **Vše vrátíte stisknutím Esc** (nebo dalším stisknutím F9). Můžete také kliknout na nenápadné tlačítko vpravo nahoře v okně, nebo kliknout pravým tlačítkem na stránku a zvolit **Ukončit režim psacího stroje**.

## Režim soustředění {#focus-mode}

<kbd>f8</kbd> ztlumí všechny odstavce kromě toho, který právě píšete. Dalším stisknutím zbytek vrátíte. Najdete ho také v nabídce Zobrazení → Režim soustředění.

Režim soustředění a režim psacího stroje fungují společně: zapněte oba a dostanete stránku s jediným jasným odstavcem uprostřed a ničím jiným.

## Zvětšení {#zoom}

| Akce | Zkratka |
|---|---|
| Zvětšit | <kbd>cmd-=</kbd> |
| Zmenšit | <kbd>cmd--</kbd> |
| Skutečná velikost | <kbd>cmd-0</kbd> |

Zvětšení mění jen poznámku: karty a boční panel si velikost ponechají. Pro trvalou změnu nastavte [Velikost textu](/docs/settings/#text).

## Světlý a tmavý {#light-and-dark}

<kbd>cmd-shift-l</kbd>, nebo tlačítko se sluncem a měsícem ve stavovém řádku, přepíná mezi světlým a tmavým motivem. Chcete-li se řídit systémem, nebo používat vždy jeden motiv, vyberte v Nastavení → Motiv.

## Vlastní motivy {#custom-themes}

Motiv je soubor JSON ve složce `themes` ve [složce s daty](/docs/settings/#data-folder). Washi složku čte za běhu: uložte do ní soubor a jeho motivy se objeví v Nastavení → Motiv.

Vyjděte z příkladu ve zdrojovém kódu, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Jeden soubor obsahuje sadu motivů:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` je `light` nebo `dark`.
- `colors` přijímá barvy v šestnáctkovém zápisu; osmimístná barva jako `#C2410C33` je částečně průhledná.
- Barvy, které vynecháte, dostanou výchozí hodnoty pro daný režim.
- Ukázkový soubor uvádí všechny názvy barev, od `title_bar.background` po `primary.background`.

## Pravopis {#spelling}

Slova s chybou dostanou červené tečky. Pravým tlačítkem na slovo zobrazíte návrhy, **Naučit pravopis** nebo **Ignorovat pravopis**. Vypnete ho v Nastavení → [Kontrolovat pravopis](/docs/settings/#typing).
