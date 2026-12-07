---
title: Nézetek a Washiban: forrás-, fókusz- és írógépmód, témák
description: Hogyan működik a Washiban a forrásmód, a fókuszmód, az írógépmód, az oldalsáv, a nagyítás és az állapotsor, és hogyan készíthet egyéni színtémát.
nav: Nézetek és témák
h1: Nézetek és témák
lead: Többféleképpen nézhet egy jegyzetet: formázva vagy nyersen, mindennel körülötte vagy semmivel, világosan vagy sötéten.
---

## Az ablak {#the-window}

- **Lapok** felül: minden megnyitott jegyzetnek egy.
- **Az oldalsáv** balra, három lappal: **Fájlok** (<kbd>cmd-shift-1</kbd>), **Vázlat** (<kbd>cmd-shift-2</kbd>) és **Keresés** (<kbd>cmd-shift-f</kbd>). A <kbd>cmd-\</kbd> megjeleníti vagy elrejti. A szélét húzva módosíthatja a szélességét.
- **A jegyzet** középen, a [Hasábszélesség](/docs/settings/#text) beállításnak megfelelő szélességű hasábban.
- **Az állapotsor** alul: mentve van-e a jegyzet, a szavai, karakterei, mondatai és az olvasási idő, valamint gombok a forrásmódhoz, az írógépmódhoz, a témához és az asszisztenshez.
- **Az asszisztens** jobbra, ha meg van nyitva (<kbd>cmd-shift-a</kbd>).

## Forrásmód {#source-mode}

A <kbd>cmd-/</kbd> nyers Markdownként mutatja a jegyzetet, minden `#`, `*` és `|` jellel együtt. Nyomja meg újra a formázott nézethez való visszatéréshez. Amíg be van kapcsolva, az állapotsoron **forrás** látható.

A forrásmód laponként működik: a többi jegyzet formázott marad. A formázási billentyűparancsok és a Formátum menü csak formázott nézetben működik.

A nem Markdown-fájlok, például a HTML, a JSON vagy a forráskód, mindig forrásmódban nyílnak meg. A Washi sosem írja át őket Markdownná.

## Írógépmód {#typewriter-mode}

Az <kbd>f9</kbd> be- és kikapcsolja az írógépmódot. A Nézet → Írógépmód menüpontban és az állapotsor egyik gombján is elérhető.

Írógépmódban:

- az a sor, amelyben gépel, az ablak közepén marad, mint egy írógépen;
- a lapok, az oldalsáv, az állapotsor és az asszisztens rejtve van, így csak a szöveg marad.

> **Ha mindent vissza szeretne kapni, nyomja meg az Esc billentyűt** (vagy újra az F9-et). Kattinthat az ablak jobb felső sarkában lévő halvány gombra is, vagy az oldalra jobb gombbal kattintva választhatja a **Kilépés az írógépmódból** parancsot.

## Fókuszmód {#focus-mode}

Az <kbd>f8</kbd> az éppen írt bekezdés kivételével minden bekezdést elhalványít. Nyomja meg újra, hogy a többi is visszatérjen. A Nézet → Fókuszmód menüpontban is elérhető.

A fókuszmód és az írógépmód együtt is működik: kapcsolja be mindkettőt, és egyetlen világos bekezdés marad középen, semmi más.

## Nagyítás {#zoom}

| Művelet | Billentyűparancs |
|---|---|
| Nagyítás | <kbd>cmd-=</kbd> |
| Kicsinyítés | <kbd>cmd--</kbd> |
| Tényleges méret | <kbd>cmd-0</kbd> |

A nagyítás csak a jegyzetet érinti: a lapok és az oldalsáv mérete nem változik. Tartós módosításhoz állítsa be a [Szövegméretet](/docs/settings/#text).

## Világos és sötét {#light-and-dark}

A <kbd>cmd-shift-l</kbd> vagy az állapotsor nap és hold gombja vált a világos és a sötét téma között. Ha a rendszert szeretné követni, vagy mindig ugyanazt a témát használná, válasszon a Beállítások → Téma lehetőségnél.

## Egyéni témák {#custom-themes}

A téma egy JSON-fájl az [adatmappa](/docs/settings/#data-folder) `themes` mappájában. A Washi futás közben figyeli a mappát: ha ott elment egy fájlt, a témái megjelennek a Beállítások → Téma listában.

Induljon ki a forráskódban lévő példából: [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Egy fájl több témát is tartalmazhat:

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

- A `mode` értéke `light` vagy `dark`.
- A `colors` hexadecimális színeket vár; egy nyolcjegyű szín, például a `#C2410C33`, részben átlátszó.
- A kihagyott színek a módnak megfelelő alapértelmezett színt kapják.
- A példafájl minden színnevet felsorol, a `title_bar.background`-tól a `primary.background`-ig.

## Helyesírás {#spelling}

A hibásan írt szavakat piros pontok jelzik. Jobb kattintásra javaslatok, valamint a **Helyesírás megtanulása** és a **Helyesírás figyelmen kívül hagyása** jelenik meg. Kikapcsolásához használja a Beállítások → [Helyesírás-ellenőrzés](/docs/settings/#typing) lehetőséget.
