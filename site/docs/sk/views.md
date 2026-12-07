---
title: Zobrazenia vo Washi: režim zdroja, sústredenia, motívy
description: Ako vo Washi fungujú režim zdroja, režim sústredenia, režim písacieho stroja, bočný panel, zväčšenie a stavový riadok a ako vytvoriť vlastný farebný motív.
nav: Zobrazenia a motívy
h1: Zobrazenia a motívy
lead: Spôsoby, ako sa pozerať na poznámku: formátovanú alebo surovú, so všetkým okolo alebo úplne bez rušenia, svetlú alebo tmavú.
---

## Okno {#the-window}

- **Karty** hore: jedna pre každú otvorenú poznámku.
- **Bočný panel** vľavo s tromi kartami: **Súbory** (<kbd>cmd-shift-1</kbd>), **Osnova** (<kbd>cmd-shift-2</kbd>) a **Hľadať** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> ho zobrazí alebo skryje. Potiahnutím jeho okraja zmeníte šírku.
- **Poznámka** v strede, v stĺpci širokom podľa nastavenia [Šírka stĺpca](/docs/settings/#text).
- **Stavový riadok** dole: či je poznámka uložená, počet slov, znakov a viet, čas čítania a tlačidlá pre režim zdroja, režim písacieho stroja, motív a asistenta.
- **Asistent** vpravo, keď je otvorený (<kbd>cmd-shift-a</kbd>).

## Režim zdroja {#source-mode}

<kbd>cmd-/</kbd> zobrazí poznámku ako surový Markdown, so všetkými znakmi `#`, `*` a `|`. Ďalším stlačením sa vrátite do formátovaného zobrazenia. Kým je režim zapnutý, stavový riadok ukazuje **zdroj**.

Režim zdroja platí pre jednu kartu: ostatné poznámky zostanú formátované. Skratky formátovania a ponuka Formát fungujú len vo formátovanom zobrazení.

Súbory, ktoré nie sú v Markdowne, napríklad HTML, JSON alebo zdrojový kód, sa vždy otvoria v režime zdroja. Washi ich nikdy neprepíše ako Markdown.

## Režim písacieho stroja {#typewriter-mode}

<kbd>f9</kbd> zapína a vypína režim písacieho stroja. Nájdete ho aj v ponuke Zobraziť → Režim písacieho stroja a ako tlačidlo v stavovom riadku.

V režime písacieho stroja:

- riadok, na ktorom píšete, zostáva v strede okna ako na písacom stroji;
- karty, bočný panel, stavový riadok a asistent sú skryté, takže zostane len text.

> **Všetko vrátite stlačením Esc** (alebo ďalším stlačením F9). Môžete tiež kliknúť na nenápadné tlačidlo vpravo hore v okne alebo kliknúť pravým tlačidlom na stránku a zvoliť **Ukončiť režim písacieho stroja**.

## Režim sústredenia {#focus-mode}

<kbd>f8</kbd> stlmí všetky odseky okrem toho, ktorý práve píšete. Ďalším stlačením vrátite zvyšok. Nájdete ho aj v ponuke Zobraziť → Režim sústredenia.

Režim sústredenia a režim písacieho stroja fungujú spolu: zapnite oba a na stránke zostane len jeden jasný odsek v strede.

## Zväčšenie {#zoom}

| Akcia | Skratka |
|---|---|
| Zväčšiť | <kbd>cmd-=</kbd> |
| Zmenšiť | <kbd>cmd--</kbd> |
| Skutočná veľkosť | <kbd>cmd-0</kbd> |

Zväčšenie mení len poznámku: karty a bočný panel si zachovajú veľkosť. Na trvalú zmenu nastavte [Veľkosť textu](/docs/settings/#text).

## Svetlý a tmavý motív {#light-and-dark}

<kbd>cmd-shift-l</kbd> alebo tlačidlo so slnkom a mesiacom v stavovom riadku prepína medzi svetlým a tmavým motívom. Ak sa chcete riadiť systémom alebo vždy používať jeden motív, vyberte ho v Nastavenia → Motív.

## Vlastné motívy {#custom-themes}

Motív je súbor JSON v priečinku `themes` v [priečinku s dátami](/docs/settings/#data-folder). Washi tento priečinok sleduje počas behu: uložte doň súbor a jeho motívy sa objavia v Nastavenia → Motív.

Začnite od príkladu v zdrojovom kóde, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Jeden súbor obsahuje sadu motívov:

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

- `mode` je `light` alebo `dark`.
- `colors` prijíma farby v šestnástkovom zápise; osemmiestna farba ako `#C2410C33` je čiastočne priehľadná.
- Farby, ktoré vynecháte, dostanú predvolené hodnoty pre daný režim.
- Vzorový súbor uvádza všetky názvy farieb, od `title_bar.background` po `primary.background`.

## Pravopis {#spelling}

Slová s chybami majú červené bodky. Kliknutím pravým tlačidlom na slovo zobrazíte návrhy, **Naučiť pravopis** alebo **Ignorovať pravopis**. Kontrolu vypnete v Nastavenia → [Kontrolovať pravopis](/docs/settings/#typing).
