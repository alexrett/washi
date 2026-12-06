---
title: A Washiról – ingyenes Markdown-szerkesztő minden eszközre
description: Miért született a Washi, mit ígér, hogyan készül Rustban a GPUI-ra építve, és mi jön ezután. Ingyenes öt platformon, nyílt forráskódú, nem követ.
nav: Névjegy
h1: A Washiról
lead: Egy Markdown-szerkesztő, amilyet magamnak szerettem volna: minden eszközömön, ingyen és regisztráció nélkül.
---

## Miért készítettem {#why}

Évekig a Typorát használtam, és nagyjából elégedett is voltam vele. Aztán megkérdeztem magamtól, megad-e mindent, amire szükségem van, és a válasz kétszer is nem volt.

- Ugyanezt a szerkesztőt szerettem volna a telefonomon is, a Typorának viszont nincs mobilappja.
- Egy licenc három eszközön működik. Ha újat adok hozzá, az egyikről le kell mondanom. És egyáltalán, miért kerülne pénzbe egy szövegszerkesztő?

Persze vannak más szerkesztők is. Az Obsidian jó, de a szinkron és a közzététel [fizetős szolgáltatás](/obsidian-alternative/). Úgy tűnik, mára már mindenki írt saját szerkesztőt, de amelyeket kipróbáltam, azok vagy fizetősek voltak, vagy hiányzott belőlük valami, amit nap mint nap használok.

Így hát megírtam a Washit. Ma már minden nap ebben írok.

## Mit ígér a Washi {#promises}

- **Ingyenes, minden platformon.** Mac, Windows, Linux, iPhone és iPad, valamint Android. Nincs próbaidőszak, fizetős csomag vagy licenckulcs. Ebből nem lesz kereskedelmi termék.
- **A jegyzetek egyszerű fájlok.** Minden jegyzet egy `.md` fájl az Ön által választott mappában. Bármely más szerkesztő megnyitja őket, ma és húsz év múlva is.
- **Nincs fiók, nincs követés.** Nincs telemetria, analitika és reklám. Az app csak akkor fordul a hálózathoz, ha Ön kéri: Git-szinkronhoz, egy jegyzetben hivatkozott webes kép megjelenítéséhez vagy a Pandoc letöltéséhez.
- **Nincs automatikus frissítés.** Az új verziók az áruházból, a Homebrew-ból vagy a GitHubról érkeznek, amikor Ön úgy dönt, hogy telepíti őket.
- **Nyílt forráskód.** A kód a [GitHubon](https://github.com/alexrett/washi) van. Ha nem bízik egy buildben, fordítsa le saját maga.

## Mit tud {#features}

- Markdown, amely gépelés közben is kész szövegnek látszik: táblázatok, feladatlisták, kiemelt kód, lábjegyzetek, jegyzetek közötti hivatkozások. Egyetlen billentyű, és előttünk a forrás.
- LaTeX-képletek és Mermaid-diagramok közvetlenül a jegyzetben.
- Exportálás PDF-be, Wordbe, HTML-be, EPUB-ba és LaTeX-be.
- A saját rendszere helyesírás-ellenőrzője, a saját nyelvein.
- Egyszerű diák Markdownban, a [Marp](https://marp.app/) stílusában.
- Asszisztens, amely a már meglévő AI-eszközét használja – például a Claude Code-ot, a Codexet, a Gemini CLI-t vagy az Ollamát –, közvetlenül az asztali appban. A Washinak nincs saját AI-szolgáltatása.
- Kevés zavaró elem: szinte mindenhez van billentyűparancs, van fókuszmód és írógépmód, a betűméret pedig egy billentyűvel változik.
- Világos és sötét színséma, valamint saját témák.
- Semmit sem kell kézzel menteni. Kezdjen el gépelni, és a jegyzetet az app már megőrzi, amíg Ön helyet nem ad neki a lemezen – ahogy a Sublime Text is teszi.
- Háromféleképpen lehetnek meg a jegyzetei több eszközön:
  - küldjön el egy jegyzetet az eszköz bármely appján keresztül;
  - tartsa a mappát iCloud Drive-ban, Dropboxban, OneDrive-ban vagy más mappaszinkronban;
  - szinkronizáljon Gittel. A Git be van építve a telefonos és tabletes appokba. Számítógépen a Washi a meglévő Gitet használja, az appban található segítővel.
- Fejlesztés alatt: elrendezés az összehajtható iPhone Duóhoz.

Minden lépésről lépésre le van írva a [kézikönyvben](/docs/).

## Hogyan készül {#how}

A Washi Rustban íródott, és a felületét maga rajzolja a [GPUI](https://www.gpui.rs/) segítségével, amely a [Zed](https://zed.dev/) szerkesztő keretrendszere. Nincs benne weboldal: gyorsan indul, és könnyű marad.

Egyetlen kódbázis szolgálja ki mind az öt platformot. A GPUI Macen, Windowson és Linuxon fut; iPhone-ra, iPadre és Androidra a Washi saját portokat visz magával. A felület 34 nyelvre van lefordítva, ahogy ez a webhely is.

Az első sor 2026. november 29-én készült, és az 1.0-s verzió ugyanazon a napon megjelent. Az első héten a Washinak 14 kiadása volt. A kód nagy részét egy AI-alapú programozási asszisztenssel együtt írtam: minden magára valamit adó fejlesztőnek egyszer meg kell írnia a saját szövegszerkesztőjét, és ez az enyém.

Minden kiadás mind az öt platformra a GitHub ingyenes buildgépein készül. Ez időbe telik, ezért kéthetente-négyhetente jelennek meg kiadások.

## Mi jön ezután {#next}

- Kisebb appok: a buildek még sok hibakeresési információt tartalmaznak.
- A nagy fájlok gyorsabb megnyitása.
- Csiszolás minden platformon. Leginkább Macen és iPhone-on tesztelek; a Windows, a Linux és az Android működik, de több figyelmet érdemel.
- Összességében kellemesebb használat, apró részletekben.
- Több automatikus teszt minden platformon.

## Köszönet {#thanks}

A Washi nem létezne a Zed csapata és közössége, valamint a GPUI nélkül. Emellett a Washi épít a [Typst](https://typst.app/)-re a PDF-hez és a diákhoz, a RaTeX-re a képletekhez, a mermanre a Mermaidhez, a cosmic-textre a szöveghez, a syntectre és a tree-sitterre a kódkiemeléshez, a libgit2-re a telefonos Githez, a [Pandoc](https://pandoc.org/)-ra az EPUB-hoz és a LaTeX-hez, és sok más nyílt forráskódú projektre.

## Csatlakozzon {#join}

Ha közel áll Önhöz ez a szemlélet, legyen üdvözölve. Használja a Washit, [jelezze a problémákat és ötleteket](https://github.com/alexrett/washi/issues), és küldjön változtatásokat a [GitHubon](https://github.com/alexrett/washi). Szöveget írni kényelmesen kell tudni, bármilyen eszközön, ingyen.
