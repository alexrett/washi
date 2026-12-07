---
title: Scrisul în Markdown cu Washi: sintaxă și exemple
description: Ce tastezi în Washi pentru titluri, liste, sarcini, tabele, cod, formule, diagrame, linkuri, linkuri wiki, imagini, note de subsol și alerte, cu exemple.
nav: Scrisul în Markdown
h1: Scrisul în Markdown
lead: Tastezi Markdown, iar Washi îl formatează pe loc. Fișierul păstrează Markdown-ul, așa că orice altă aplicație îl poate citi.
---

## Cum funcționează {#how-it-works}

Washi nu are o previzualizare separată. Când tastezi `## ` la începutul unui rând, rândul devine imediat titlu. Când închizi `**bold**`, asteriscurile dispar și cuvântul devine aldin. Un singur <kbd>cmd-z</kbd> readuce textul exact cum l-ai tastat, dacă voiai asteriscurile.

Poți formata și cu scurtături sau din meniul Format, fără să tastezi Markdown. Ca să vezi și să editezi Markdown-ul brut, apasă <kbd>cmd-/</kbd> pentru [modul sursă](/docs/views/#source-mode).

## Text {#text}

| Tastezi | Obții | Sau apeși |
|---|---|---|
| `**bold**` | **aldin** | <kbd>cmd-b</kbd> |
| `*italic*` | *cursiv* | <kbd>cmd-i</kbd> |
| `~~struck~~` | tăiat | <kbd>cmd-shift-x</kbd> |
| câte un backtick de fiecare parte | `cod` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | evidențiat | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (exponent) | |
| `H~2~O` | H₂O (indice, când e activat în Configurări) | |
| `[Washi](https://washi.malikov.tech)` | un link | <kbd>cmd-k</kbd> |

Cu text selectat, tastarea lui `*`, `` ` `` sau `~` încadrează selecția în acel marcaj. Parantezele și ghilimelele încadrează și ele selecția.

<kbd>shift-enter</kbd> începe un rând nou în același paragraf.

## Titluri {#headings}

Tastează între unu și șase `#` și un spațiu la începutul rândului:

```markdown
# Titlu 1
## Titlu 2
### Titlu 3
```

Sau apasă <kbd>cmd-1</kbd> până la <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> transformă un titlu înapoi în text normal. Titlurile apar în Structura din bara laterală (<kbd>cmd-shift-2</kbd>); dă clic pe unul ca să sari acolo.

## Liste și sarcini {#lists-and-tasks}

| Tastezi la începutul rândului | Obții |
|---|---|
| `- ` sau `* ` sau `+ ` | o listă cu buline |
| `1. ` | o listă numerotată |
| `[ ] ` sau `- [ ] ` | o sarcină nebifată |
| `[x] ` | o sarcină bifată |
| `> ` | un citat |
| `---` și <kbd>enter</kbd> | o linie orizontală |

- <kbd>tab</kbd> indentează un element de listă, <kbd>shift-tab</kbd> îl mută înapoi.
- <kbd>enter</kbd> pe un element gol încheie lista.
- Dă clic pe o casetă ca s-o bifezi.
- Scurtături din meniul Format: listă cu buline <kbd>cmd-alt-u</kbd>, listă numerotată <kbd>cmd-alt-o</kbd>, listă de sarcini <kbd>cmd-alt-x</kbd>, citat <kbd>cmd-alt-q</kbd>.

## Alerte {#alerts}

Alertele în stil GitHub sunt citate cu o etichetă pe primul rând:

```markdown
> [!TIP]
> Apasă Esc ca să ieși din modul mașină de scris.
```

Etichetele sunt `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` și `[!CAUTION]`. Fiecare are culoarea ei.

## Tabele {#tables}

Tastează un rând de antet și apasă <kbd>enter</kbd>:

```markdown
| Nume | Preț |
```

Washi face un tabel cu acel antet și un rând gol. Sau inserează unul cu <kbd>cmd-alt-t</kbd>. Apoi:

- <kbd>tab</kbd> și <kbd>shift-tab</kbd> te mută între celule. <kbd>tab</kbd> în ultima celulă adaugă un rând.
- <kbd>cmd-alt-up</kbd> și <kbd>cmd-alt-down</kbd> inserează un rând deasupra sau dedesubt.
- <kbd>cmd-alt-left</kbd> și <kbd>cmd-alt-right</kbd> inserează o coloană la stânga sau la dreapta.
- <kbd>cmd-alt-backspace</kbd> șterge rândul sau coloana.
- Mânerul de lângă un rând sau de deasupra unei coloane deschide un meniu: inserare, ștergere și alinierea coloanei.
- <kbd>cmd-enter</kbd> iese din tabel pe rândul de după el.

Celulele copiate din Excel, Numbers sau Google Sheets se lipesc ca tabel.

## Cod {#code}

Tastează trei backtickuri și limbajul, apoi <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Sau apasă <kbd>cmd-alt-c</kbd>. Codul este colorat după limbaj. Cu cursorul într-un bloc de cod, în colțul lui apare un buton pentru limbaj. Numerele de linie se pot activa în [Configurări](/docs/settings/#typing).

Ca să ieși dintr-un bloc de cod, apasă <kbd>enter</kbd> pe ultimul lui rând gol sau săgeata în jos la sfârșitul notiței.

## Formule {#math}

Formulele folosesc sintaxa LaTeX și sunt desenate cu KaTeX:

```markdown
În linie: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> inserează un bloc matematic. Chimia funcționează cu `\ce{…}`, de exemplu `$\ce{H2O}$`.

## Diagrame {#diagrams}

Blocurile de cod Mermaid sunt desenate ca diagrame:

````markdown
```mermaid
graph LR
  Idee --> Ciornă --> Gata
```
````

Funcționează schemele logice, diagramele de secvență, diagramele Gantt, diagramele circulare și celelalte tipuri Mermaid.

## Linkuri {#links}

- Selectează text și apasă <kbd>cmd-k</kbd> ca să adaugi un link. Cu cursorul într-un link, un mic panou îi arată adresa; <kbd>cmd-k</kbd> îl deschide pentru editare.
- <kbd>cmd|ctrl</kbd>-clic pe un link sau pune cursorul în el și apasă <kbd>cmd-enter</kbd> ca să-l urmezi.
- Linkurile către alte notițe sunt relative la notiță: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` deschide notița la acel titlu. `[Ideas](ideas)` găsește `ideas.md`.
- `[Up](#top)` sare la un titlu din aceeași notiță.
- Linkurile către alte fișiere le deschid în aplicațiile lor.

### Linkuri wiki {#wiki-links}

Scrie numele unei notițe între paranteze pătrate duble ca să faci link către ea oriunde în dosar:

```markdown
Vezi [[Plan]], [[Plan#Pasul 2]] sau [[Plan|planul]].
```

Când tastezi `[[`, apare lista notițelor din dosar. Dacă nicio notiță nu are acel nume, urmarea linkului o creează. La export, linkurile wiki devin linkuri obișnuite.

## Imagini {#pictures}

```markdown
![O pisică pe tastatură](assets/cat.jpg)
```

- Trage o imagine pe o notiță: este copiată într-un dosar `assets` de lângă notiță și legată.
- Sau alege Format → Imagine… ca să selectezi una: apare la cursor și e copiată la fel în `assets`.
- Dă clic pe o imagine ca să-i setezi dimensiunea (Originală sau între 25 și 100% din coloană) și descrierea.
- O imagine de pe web poate fi salvată în `assets` cu **Salvează în assets**, ca notița să funcționeze offline.

## Note de subsol și cuprins {#footnotes-and-contents}

```markdown
Washi salvează fișiere simple.[^1]

[^1]: Markdown, mai exact.
```

Un rând cu `[TOC]` afișează un cuprins construit din titluri.

## HTML {#html}

HTML-ul folosit în fișierele README este desenat ca pe GitHub: `<p align="center">`, `<img width="200">`, `<details>` și `<summary>`, `<kbd>`, `<b>`, `<br>`, linkuri și tabele. `<video>`, `<audio>` și `<iframe>` apar ca niște carduri care se deschid la clic. Dă clic pe un bloc HTML ca să-i editezi sursa.

## Ajutor la tastare {#typing-help}

Fiecare dintre acestea se poate dezactiva în [Configurări](/docs/settings/#typing).

| Funcție | Exemplu |
|---|---|
| Închide parantezele și ghilimelele | `(` adaugă `)`; `"` adaugă ghilimelele de închidere |
| Punctuație inteligentă | `--` devine —, `...` devine …, `"text"` devine „text“ |
| Coduri scurte emoji | `:smile:` devine 😄; la tastarea `:sm` apare o listă |
| Ortografie | cuvintele greșite primesc puncte roșii; clic dreapta pentru sugestii |

Punctuația inteligentă nu modifică niciodată textul din cod.

## Meniul de clic dreapta {#right-click-menu}

Dă clic dreapta oriunde în pagină pentru comenzile de care ai nevoie când scrii:

- pe un cuvânt scris greșit, mai întâi sugestii de ortografie, apoi **Învață ortografia** și **Ignoră ortografia**;
- Taie, Copiază, Lipește și Lipește ca text simplu;
- **Format**: aldin, cursiv, tăiat, evidențiere, cod în linie și link;
- **Stil paragraf**: text normal, titluri de la 1 la 6, citat și liste;
- **Inserează**: tabel, imagine, bloc de cod, bloc matematic și linie orizontală;
- **Tabel**, într-un tabel: adaugă rânduri și coloane sau șterge rândul ori coloana de la cursor.

Un clic dreapta nu mută cursorul: comanda lucrează pe selecție sau inserează la cursor.

## Lipire {#pasting}

- Textul copiat din Word, Google Docs, Pages sau dintr-o pagină web se lipește ca Markdown curat.
- <kbd>cmd-shift-v</kbd> lipește ca text simplu, fără formatare.
- Când copiezi din Washi, celelalte aplicații primesc text formatat.
