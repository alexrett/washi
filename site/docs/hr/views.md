---
title: Prikazi u Washiju: izvorni kod, fokus, pisaći stroj, teme
description: Kako u Washiju rade način izvornog koda, način fokusa, način pisaćeg stroja, rubni stupac, zumiranje i traka stanja te kako izraditi vlastitu temu boja.
nav: Prikazi i teme
h1: Prikazi i teme
lead: Načini gledanja bilješke: oblikovano ili sirovo, sa svime oko nje ili bez ičega, svijetlo ili tamno.
---

## Prozor {#the-window}

- **Kartice** uz gornji rub: jedna za svaku otvorenu bilješku.
- **Rubni stupac** lijevo, s tri kartice: **Datoteke** (<kbd>cmd-shift-1</kbd>), **Struktura** (<kbd>cmd-shift-2</kbd>) i **Traži** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> ga prikazuje ili skriva. Povucite njegov rub da promijenite širinu.
- **Bilješka** u sredini, u stupcu širokom koliko je postavljeno u [Širini stupca](/docs/settings/#text).
- **Traka stanja** na dnu: je li bilješka spremljena, broj riječi, znakova i rečenica, vrijeme čitanja te gumbi za način izvornog koda, način pisaćeg stroja, temu i asistenta.
- **Asistent** desno, kad je otvoren (<kbd>cmd-shift-a</kbd>).

## Način izvornog koda {#source-mode}

<kbd>cmd-/</kbd> prikazuje bilješku kao sirovi Markdown, sa svim vidljivim znakovima `#`, `*` i `|`. Pritisnite ponovno za povratak u oblikovani prikaz. Dok je način uključen, traka stanja prikazuje **izvorni kod**.

Način izvornog koda vrijedi za pojedinu karticu: ostale bilješke ostaju oblikovane. Prečaci za oblikovanje i izbornik Format rade samo u oblikovanom prikazu.

Datoteke koje nisu Markdown, poput HTML-a, JSON-a ili izvornog koda, uvijek se otvaraju u načinu izvornog koda. Washi ih nikad ne prepisuje kao Markdown.

## Način pisaćeg stroja {#typewriter-mode}

<kbd>f9</kbd> uključuje i isključuje način pisaćeg stroja. Nalazi se i u Prikaz → Način pisaćeg stroja te na gumbu u traci stanja.

U načinu pisaćeg stroja:

- redak u kojem pišete ostaje u sredini prozora, kao na pisaćem stroju;
- kartice, rubni stupac, traka stanja i asistent skriveni su, pa ostaje samo tekst.

> **Da vratite sve, pritisnite Esc** (ili ponovno F9). Možete i kliknuti diskretan gumb u gornjem desnom kutu prozora ili desnom tipkom kliknuti stranicu i odabrati **Izađi iz načina pisaćeg stroja**.

## Način fokusa {#focus-mode}

<kbd>f8</kbd> zatamnjuje sve odlomke osim onoga koji pišete. Pritisnite ponovno da vratite ostatak. Nalazi se i u Prikaz → Način fokusa.

Način fokusa i način pisaćeg stroja rade zajedno: uključite oba i dobit ćete stranicu s jednim svijetlim odlomkom u sredini i ničim drugim.

## Zumiranje {#zoom}

| Radnja | Prečac |
|---|---|
| Povećaj | <kbd>cmd-=</kbd> |
| Smanji | <kbd>cmd--</kbd> |
| Stvarna veličina | <kbd>cmd-0</kbd> |

Zumiranje mijenja samo bilješku: kartice i rubni stupac zadržavaju svoju veličinu. Za trajnu promjenu postavite [Veličinu teksta](/docs/settings/#text).

## Svijetlo i tamno {#light-and-dark}

<kbd>cmd-shift-l</kbd> ili gumb sa suncem i mjesecom u traci stanja prebacuje između svijetle i tamne teme. Da biste pratili sustav ili uvijek koristili jednu temu, odaberite u Postavke → Tema.

## Vlastite teme {#custom-themes}

Tema je JSON datoteka u mapi `themes` unutar [podatkovne mape](/docs/settings/#data-folder). Washi čita tu mapu dok radi: spremite datoteku u nju i njezine se teme pojavljuju u Postavke → Tema.

Krenite od primjera u izvornom kodu, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Jedna datoteka sadrži skup tema:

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

- `mode` je `light` ili `dark`.
- `colors` prima heksadecimalne boje; osmeroznamenkasta boja poput `#C2410C33` djelomično je prozirna.
- Boje koje izostavite dobivaju zadane vrijednosti za taj način.
- Datoteka s primjerom navodi sve nazive boja, od `title_bar.background` do `primary.background`.

## Pravopis {#spelling}

Pogrešno napisane riječi dobivaju crvene točkice. Kliknite riječ desnom tipkom za prijedloge, **Nauči pravopis** ili **Zanemari pravopis**. Za isključivanje upotrijebite Postavke → [Provjeravaj pravopis](/docs/settings/#typing).
