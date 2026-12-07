---
title: Escriure Markdown al Washi: sintaxi amb exemples
description: Què cal escriure al Washi per a títols, llistes, tasques, taules, codi, fórmules, diagrames, enllaços, enllaços wiki, imatges, notes al peu i avisos.
nav: Escriure en Markdown
h1: Escriure en Markdown
lead: Escriu en Markdown i el Washi hi aplica el format sobre la marxa. El fitxer conserva el Markdown, de manera que qualsevol altra app el pot llegir.
---

## Com funciona {#how-it-works}

El Washi no té una previsualització separada. Quan escrius `## ` a l'inici d'una línia, la línia es converteix de seguida en un títol. Quan tanques `**negreta**`, els asteriscs desapareixen i la paraula passa a negreta. Un sol <kbd>cmd-z</kbd> recupera el text literal si volies els asteriscs.

També pots donar format amb dreceres i amb el menú Format, sense escriure gens de Markdown. Per veure i editar el Markdown en brut, prem <kbd>cmd-/</kbd> per passar al [mode de codi font](/docs/views/#source-mode).

## Text {#text}

| Escrius | Obtens | O prems |
|---|---|---|
| `**bold**` | **negreta** | <kbd>cmd-b</kbd> |
| `*italic*` | *cursiva* | <kbd>cmd-i</kbd> |
| `~~struck~~` | ratllat | <kbd>cmd-shift-x</kbd> |
| un accent greu a cada banda | `codi` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | ressaltat | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (superíndex) | |
| `H~2~O` | H₂O (subíndex, si l'actives a la configuració) | |
| `[Washi](https://washi.malikov.tech)` | un enllaç | <kbd>cmd-k</kbd> |

Amb text seleccionat, si escrius `*`, `` ` `` o `~`, la selecció queda envoltada amb aquest signe. Els parèntesis i les cometes també envolten la selecció.

<kbd>shift-enter</kbd> comença una línia nova dins del mateix paràgraf.

## Títols {#headings}

Escriu d'un a sis `#` i un espai a l'inici d'una línia:

```markdown
# Títol 1
## Títol 2
### Títol 3
```

O prem de <kbd>cmd-1</kbd> a <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> torna a convertir un títol en text normal. Els títols apareixen a l'Esquema de la barra lateral (<kbd>cmd-shift-2</kbd>); fes clic en un per anar-hi.

## Llistes i tasques {#lists-and-tasks}

| Escrius a l'inici d'una línia | Obtens |
|---|---|
| `- ` o `* ` o `+ ` | una llista amb pics |
| `1. ` | una llista numerada |
| `[ ] ` o `- [ ] ` | una tasca sense marcar |
| `[x] ` | una tasca marcada |
| `> ` | una cita |
| `---` i <kbd>enter</kbd> | una línia horitzontal |

- <kbd>tab</kbd> sagna un element de la llista, <kbd>shift-tab</kbd> el torna enrere.
- <kbd>enter</kbd> en un element buit acaba la llista.
- Fes clic en una casella per marcar-la.
- Dreceres del menú Format: llista amb pics <kbd>cmd-alt-u</kbd>, llista numerada <kbd>cmd-alt-o</kbd>, llista de tasques <kbd>cmd-alt-x</kbd>, cita <kbd>cmd-alt-q</kbd>.

## Avisos {#alerts}

Els avisos a l'estil de GitHub són cites amb una etiqueta a la primera línia:

```markdown
> [!TIP]
> Prem Esc per sortir del mode màquina d'escriure.
```

Les etiquetes són `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` i `[!CAUTION]`. Cadascuna es mostra amb el seu propi color.

## Taules {#tables}

Escriu una fila de capçalera i prem <kbd>enter</kbd>:

```markdown
| Nom | Preu |
```

El Washi crea una taula amb aquesta capçalera i una fila buida. També en pots inserir una amb <kbd>cmd-alt-t</kbd>. Després:

- <kbd>tab</kbd> i <kbd>shift-tab</kbd> passen d'una cel·la a una altra. <kbd>tab</kbd> a l'última cel·la afegeix una fila.
- <kbd>cmd-alt-up</kbd> i <kbd>cmd-alt-down</kbd> insereixen una fila a sobre o a sota.
- <kbd>cmd-alt-left</kbd> i <kbd>cmd-alt-right</kbd> insereixen una columna a l'esquerra o a la dreta.
- <kbd>cmd-alt-backspace</kbd> elimina la fila o la columna.
- La nansa que hi ha al costat d'una fila o damunt d'una columna obre un menú: inserir, eliminar i alineació de la columna.
- <kbd>cmd-enter</kbd> surt de la taula cap a la línia següent.

Les cel·les copiades d'Excel, Numbers o Google Sheets s'enganxen com a taula.

## Codi {#code}

Escriu tres accents greus i el llenguatge, i després <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

O prem <kbd>cmd-alt-c</kbd>. El codi es ressalta segons el llenguatge. Amb el cursor dins d'un bloc de codi, a la cantonada apareix un botó de llenguatge. Els números de línia es poden activar a la [configuració](/docs/settings/#typing).

Per sortir d'un bloc de codi, prem <kbd>enter</kbd> a la seva última línia buida, o la fletxa avall al final d'una nota.

## Fórmules {#math}

Les fórmules fan servir la sintaxi de LaTeX i es dibuixen amb KaTeX:

```markdown
En línia: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> insereix un bloc matemàtic. La química funciona amb `\ce{…}`, per exemple `$\ce{H2O}$`.

## Diagrames {#diagrams}

Els blocs de codi Mermaid es dibuixen com a diagrames:

````markdown
```mermaid
graph LR
  Idea --> Esborrany --> Fet
```
````

Funcionen els diagrames de flux, de seqüència, de Gantt, de sectors i la resta de tipus de Mermaid.

## Enllaços {#links}

- Selecciona text i prem <kbd>cmd-k</kbd> per afegir-hi un enllaç. Amb el cursor dins d'un enllaç, un petit panell en mostra l'adreça; <kbd>cmd-k</kbd> l'obre per editar-la.
- Fes <kbd>cmd|ctrl</kbd>-clic en un enllaç, o posa-hi el cursor i prem <kbd>cmd-enter</kbd>, per seguir-lo.
- Els enllaços a altres notes són relatius a la nota: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` obre la nota en aquest títol. `[Ideas](ideas)` troba `ideas.md`.
- `[Up](#top)` salta a un títol de la mateixa nota.
- Els enllaços a altres fitxers els obren amb les seves pròpies apps.

### Enllaços wiki {#wiki-links}

Escriu el nom d'una nota entre claudàtors dobles per enllaçar-hi des de qualsevol lloc de la carpeta:

```markdown
Mira [[Pla]], [[Pla#Pas 2]] o [[Pla|el pla]].
```

En escriure `[[` apareix la llista de notes de la carpeta. Si cap nota no té aquest nom, en seguir l'enllaç es crea. En exportar, els enllaços wiki es converteixen en enllaços normals.

## Imatges {#pictures}

```markdown
![Un gat damunt del teclat](assets/cat.jpg)
```

- Deixa anar una imatge en una nota: es copia a una carpeta `assets` al costat de la nota i s'hi enllaça.
- O fes servir Format → Imatge… per escollir-ne una: s'insereix a la posició del cursor i es copia a `assets` de la mateixa manera.
- Fes clic en una imatge per definir-ne la mida (Original, o del 25 al 100% de la columna) i la descripció.
- Una imatge del web es pot desar a `assets` amb **Desa a assets**, perquè la nota funcioni sense connexió.

## Notes al peu i índex {#footnotes-and-contents}

```markdown
El Washi desa fitxers senzills.[^1]

[^1]: En Markdown, per ser exactes.
```

Una línia amb `[TOC]` mostra un índex creat a partir dels títols.

## HTML {#html}

L'HTML que fan servir els fitxers README es mostra com a GitHub: `<p align="center">`, `<img width="200">`, `<details>` i `<summary>`, `<kbd>`, `<b>`, `<br>`, enllaços i taules. `<video>`, `<audio>` i `<iframe>` es mostren com a targetes que s'obren amb un clic. Fes clic en un bloc HTML per editar-ne el codi font.

## Ajuda a l'escriptura {#typing-help}

Cadascuna d'aquestes funcions es pot desactivar a la [configuració](/docs/settings/#typing).

| Funció | Exemple |
|---|---|
| Tancar parèntesis i cometes | `(` afegeix `)`; `"` afegeix la cometa de tancament |
| Puntuació intel·ligent | `--` es converteix en —, `...` en …, `"text"` en “text” |
| Codis curts d’emoji | `:smile:` es converteix en 😄; en escriure `:sm` apareix una llista |
| Ortografia | les paraules amb errors es marquen amb punts vermells; fes clic amb el botó dret per veure suggeriments |

La puntuació intel·ligent no canvia mai el text dins del codi.

## Menú contextual {#right-click-menu}

Fes clic amb el botó dret a qualsevol lloc de la pàgina per tenir a mà les ordres que necessites mentre escrius:

- en una paraula amb errors, primer els suggeriments d'ortografia i després **Aprèn l’ortografia** i **Ignora l’ortografia**;
- Retalla, Copia, Enganxa i Enganxa com a text sense format;
- **Format**: negreta, cursiva, ratllat, ressaltat, codi en línia i enllaç;
- **Estil de paràgraf**: text normal, títols de l'1 al 6, cita i llistes;
- **Insereix**: taula, imatge, bloc de codi, bloc matemàtic i línia horitzontal;
- **Taula**, dins d'una taula: afegir files i columnes, o eliminar la fila o la columna on hi ha el cursor.

Un clic amb el botó dret no mou el cursor: l'ordre s'aplica a la selecció o insereix a la posició del cursor.

## Enganxar {#pasting}

- El text copiat de Word, Google Docs, Pages o una pàgina web s'enganxa com a Markdown net.
- <kbd>cmd-shift-v</kbd> enganxa com a text sense format.
- En copiar des del Washi, les altres apps reben text amb format.
