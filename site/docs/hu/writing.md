---
title: Markdown-írás a Washiban: szintaxis példákkal
description: Mit gépeljen a Washiban címsorokhoz, listákhoz, feladatokhoz, táblázatokhoz, kódhoz, képletekhez, diagramokhoz, hivatkozásokhoz, képekhez és lábjegyzetekhez.
nav: Írás Markdownban
h1: Írás Markdownban
lead: Gépeljen Markdownt, és a Washi menet közben formázza. A fájlban a Markdown marad, így minden más alkalmazás is olvashatja.
---

## Hogyan működik {#how-it-works}

A Washiban nincs külön előnézet. Ha egy sor elején begépeli a `## ` jelet, a sor azonnal címsorrá válik. Ha lezárja a `**félkövér**` jelölést, a csillagok eltűnnek, és a szó félkövér lesz. Egyetlen <kbd>cmd-z</kbd> visszahozza a begépelt szöveget, ha a csillagokat szerette volna megtartani.

Billentyűparancsokkal és a Formátum menüvel is formázhat, Markdown begépelése nélkül. A nyers Markdown megtekintéséhez és szerkesztéséhez nyomja meg a <kbd>cmd-/</kbd> billentyűparancsot a [forrásmódhoz](/docs/views/#source-mode).

## Szöveg {#text}

| Ezt gépeli | Ezt kapja | Vagy nyomja meg |
|---|---|---|
| `**félkövér**` | **félkövér** | <kbd>cmd-b</kbd> |
| `*dőlt*` | *dőlt* | <kbd>cmd-i</kbd> |
| `~~áthúzott~~` | áthúzott szöveg | <kbd>cmd-shift-x</kbd> |
| egy-egy fordított aposztróf mindkét oldalon | `kód` | <kbd>cmd-e</kbd> |
| `<mark>kiemelt</mark>` | kiemelt szöveg | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (felső index) | |
| `H~2~O` | H₂O (alsó index, ha be van kapcsolva a Beállításokban) | |
| `[Washi](https://washi.malikov.tech)` | hivatkozás | <kbd>cmd-k</kbd> |

Kijelölt szövegnél a `*`, a `` ` `` vagy a `~` begépelése körbeveszi a kijelölést az adott jellel. A zárójelek és az idézőjelek szintén körbeveszik a kijelölést.

A <kbd>shift-enter</kbd> új sort kezd ugyanabban a bekezdésben.

## Címsorok {#headings}

Gépeljen egy–hat `#` jelet és egy szóközt a sor elejére:

```markdown
# 1. címsor
## 2. címsor
### 3. címsor
```

Vagy nyomja meg a <kbd>cmd-1</kbd>–<kbd>cmd-6</kbd> billentyűparancsok egyikét. A <kbd>cmd-alt-0</kbd> a címsort visszaalakítja normál szöveggé. A címsorok az oldalsáv Vázlat lapján jelennek meg (<kbd>cmd-shift-2</kbd>); kattintson egyre, hogy odaugorjon.

## Listák és feladatok {#lists-and-tasks}

| Ezt gépeli a sor elejére | Ezt kapja |
|---|---|
| `- ` vagy `* ` vagy `+ ` | felsorolás |
| `1. ` | számozott lista |
| `[ ] ` vagy `- [ ] ` | elvégzetlen feladat |
| `[x] ` | elvégzett feladat |
| `> ` | idézet |
| `---` és <kbd>enter</kbd> | vízszintes vonal |

- A <kbd>tab</kbd> beljebb húzza a listaelemet, a <kbd>shift-tab</kbd> visszahúzza.
- Az <kbd>enter</kbd> egy üres elemen befejezi a listát.
- A jelölőnégyzetre kattintva kipipálhatja.
- A Formátum menü billentyűparancsai: felsorolás <kbd>cmd-alt-u</kbd>, számozott lista <kbd>cmd-alt-o</kbd>, feladatlista <kbd>cmd-alt-x</kbd>, idézet <kbd>cmd-alt-q</kbd>.

## Kiemelt dobozok {#alerts}

A GitHub-stílusú kiemelt dobozok (alerts) olyan idézetek, amelyek első sorában egy címke áll:

```markdown
> [!TIP]
> Az írógépmódból az Esc billentyűvel léphet ki.
```

A címkék: `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` és `[!CAUTION]`. Mindegyik saját színnel jelenik meg.

## Táblázatok {#tables}

Gépeljen be egy fejlécsort, és nyomja meg az <kbd>enter</kbd> billentyűt:

```markdown
| Név | Ár |
```

A Washi táblázatot készít ezzel a fejléccel és egy üres sorral. Táblázatot a <kbd>cmd-alt-t</kbd> billentyűparanccsal is beszúrhat. Ezután:

- A <kbd>tab</kbd> és a <kbd>shift-tab</kbd> a cellák között lép. Az utolsó cellában a <kbd>tab</kbd> új sort ad hozzá.
- A <kbd>cmd-alt-up</kbd> és a <kbd>cmd-alt-down</kbd> sort szúr be fölé vagy alá.
- A <kbd>cmd-alt-left</kbd> és a <kbd>cmd-alt-right</kbd> oszlopot szúr be balra vagy jobbra.
- A <kbd>cmd-alt-backspace</kbd> törli a sort vagy az oszlopot.
- A sor melletti vagy az oszlop fölötti fogantyú menüt nyit: beszúrás, törlés és az oszlop igazítása.
- A <kbd>cmd-enter</kbd> kilép a táblázatból az utána következő sorba.

Az Excelből, a Numbersből vagy a Google Táblázatokból másolt cellák táblázatként illeszthetők be.

## Kód {#code}

Gépeljen be három fordított aposztrófot és a nyelv nevét, majd nyomja meg az <kbd>enter</kbd> billentyűt:

````markdown
```python
print("hello")
```
````

Vagy nyomja meg a <kbd>cmd-alt-c</kbd> billentyűparancsot. A kód a nyelvének megfelelő színkiemelést kap. Ha a kurzor egy kódblokkban van, a sarkában megjelenik egy nyelvválasztó gomb. A sorszámokat a [Beállításokban](/docs/settings/#typing) kapcsolhatja be.

A kódblokkból az utolsó, üres sorában megnyomott <kbd>enter</kbd> billentyűvel léphet ki, a jegyzet végén pedig a lefelé nyíllal.

## Képletek {#math}

A képletek LaTeX-szintaxist használnak, és a KaTeX rajzolja meg őket:

```markdown
Soron belül: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

A <kbd>cmd-alt-b</kbd> képletblokkot szúr be. Kémiai képletekhez a `\ce{…}` használható, például `$\ce{H2O}$`.

## Diagramok {#diagrams}

A Mermaid-kódblokkok diagramként jelennek meg:

````markdown
```mermaid
graph LR
  Ötlet --> Vázlat --> Kész
```
````

A folyamatábrák, szekvenciadiagramok, Gantt-diagramok, kördiagramok és a többi Mermaid-típus is működik.

## Hivatkozások {#links}

- Jelöljön ki szöveget, és nyomja meg a <kbd>cmd-k</kbd> billentyűparancsot a hivatkozás hozzáadásához. Ha a kurzor egy hivatkozásban van, egy kis panel mutatja a címét; a <kbd>cmd-k</kbd> megnyitja szerkesztésre.
- Hivatkozás követéséhez kattintson rá a <kbd>cmd|ctrl</kbd> billentyűt nyomva tartva, vagy helyezze bele a kurzort, és nyomja meg a <kbd>cmd-enter</kbd> billentyűparancsot.
- A más jegyzetekre mutató hivatkozások a jegyzethez képest relatívak: `[Terv](notes/plan.md)`. A `[Terv](notes/plan.md#step-2)` az adott címsornál nyitja meg a jegyzetet. Az `[Ötletek](ideas)` megtalálja az `ideas.md` fájlt.
- Az `[Fel](#top)` egy címsorra ugrik ugyanabban a jegyzetben.
- A más fájlokra mutató hivatkozások a saját alkalmazásukban nyitják meg a fájlt.

### Wikihivatkozások {#wiki-links}

Írja egy jegyzet nevét dupla szögletes zárójelbe, és a mappa bármely pontjáról hivatkozhat rá:

```markdown
Lásd: [[Plan]], [[Plan#Step 2]] vagy [[Plan|a terv]].
```

A `[[` begépelésekor megjelenik a mappa jegyzeteinek listája. Ha nincs ilyen nevű jegyzet, a hivatkozás követése létrehozza. Exportáláskor a wikihivatkozások közönséges hivatkozásokká válnak.

## Képek {#pictures}

```markdown
![Egy macska a billentyűzeten](assets/cat.jpg)
```

- Húzzon egy képet a jegyzetre: a kép a jegyzet melletti `assets` mappába másolódik, és hivatkozás kerül rá a jegyzetbe.
- Vagy válasszon képet a Formátum → Kép… menüponttal: a kurzorhoz kerül, és ugyanígy az `assets` mappába másolódik.
- Kattintson egy képre a méretének (Eredeti, vagy a hasáb 25–100%-a) és a leírásának beállításához.
- A webes képek a **Mentés az assets mappába** gombbal menthetők az `assets` mappába, így a jegyzet offline is működik.

## Lábjegyzetek és tartalomjegyzék {#footnotes-and-contents}

```markdown
A Washi egyszerű fájlokat ment.[^1]

[^1]: Pontosabban Markdownt.
```

Egy `[TOC]` tartalmú sor a címsorokból összeállított tartalomjegyzéket jelenít meg.

## HTML {#html}

A README-fájlokban használt HTML úgy jelenik meg, mint a GitHubon: `<p align="center">`, `<img width="200">`, `<details>` és `<summary>`, `<kbd>`, `<b>`, `<br>`, hivatkozások és táblázatok. A `<video>`, az `<audio>` és az `<iframe>` kártyaként jelenik meg, amely kattintásra megnyílik. Egy HTML-blokk forrásának szerkesztéséhez kattintson a blokkra.

## Gépelési segítség {#typing-help}

Ezek mindegyike kikapcsolható a [Beállításokban](/docs/settings/#typing).

| Funkció | Példa |
|---|---|
| Zárójelek és idézőjelek bezárása | a `(` mellé `)` kerül; a `"` mellé a záró idézőjel |
| Intelligens írásjelek | a `--` helyett —, a `...` helyett … lesz, a `"szöveg"` pedig „szöveg” lesz |
| Emoji-rövidkódok | a `:smile:` 😄 lesz; a `:sm` beírásakor lista jelenik meg |
| Helyesírás | a hibásan írt szavakat piros pontok jelzik; jobb kattintásra javaslatok jelennek meg |

Az intelligens írásjelek a kódban lévő szöveget sosem módosítják.

## Jobb gombos menü {#right-click-menu}

Az oldalon bárhol a jobb gombbal kattintva megjelennek az íráshoz szükséges parancsok:

- hibásan írt szón először a helyesírási javaslatok, majd a **Helyesírás megtanulása** és a **Helyesírás figyelmen kívül hagyása**;
- Kivágás, Másolás, Beillesztés és Beillesztés egyszerű szövegként;
- **Formátum**: félkövér, dőlt, áthúzott, kiemelés, soron belüli kód és hivatkozás;
- **Bekezdésstílus**: normál szöveg, 1–6. szintű címsorok, idézet és listák;
- **Beszúrás**: táblázat, kép, kódblokk, képletblokk és vízszintes vonal;
- **Táblázat**, táblázaton belül: sorok és oszlopok hozzáadása, illetve a kurzornál lévő sor vagy oszlop törlése.

A jobb kattintás nem mozgatja a kurzort: a parancs a kijelölésre vonatkozik, vagy a kurzorhoz szúr be.

## Beillesztés {#pasting}

- A Wordből, a Google Dokumentumokból, a Pagesből vagy weboldalról másolt szöveg tiszta Markdownként illeszthető be.
- A <kbd>cmd-shift-v</kbd> egyszerű szövegként, formázás nélkül illeszt be.
- A Washiból másolt szöveg más alkalmazásokban formázott szövegként jelenik meg.
