---
title: Skriva Markdown i Washi: syntax med exempel
description: Vad du skriver i Washi för rubriker, listor, uppgifter, tabeller, kod, formler, diagram, länkar, wikilänkar, bilder, fotnoter och notiser, med exempel.
nav: Skriva i Markdown
h1: Skriva i Markdown
lead: Skriv Markdown så formaterar Washi texten medan du skriver. Filen behåller sin Markdown, så alla andra appar kan läsa den.
---

## Så fungerar det {#how-it-works}

Washi har ingen separat förhandsvisning. När du skriver `## ` i början av en rad blir raden genast en rubrik. När du stänger `**fet**` försvinner asteriskerna och ordet blir fetstilt. Ett enda <kbd>cmd-z</kbd> ger tillbaka den bokstavliga texten om du ville ha kvar asteriskerna.

Du kan också formatera med kortkommandon och menyn Format, utan att skriva någon Markdown. Om du vill se och redigera den råa Markdown-texten trycker du på <kbd>cmd-/</kbd> för [källkodsläge](/docs/views/#source-mode).

## Text {#text}

| Du skriver | Du får | Eller tryck på |
|---|---|---|
| `**bold**` | **fet** | <kbd>cmd-b</kbd> |
| `*italic*` | *kursiv* | <kbd>cmd-i</kbd> |
| `~~struck~~` | genomstruken | <kbd>cmd-shift-x</kbd> |
| en grav accent på varje sida | `kod` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | överstrykning | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (upphöjd) | |
| `H~2~O` | H₂O (nedsänkt, när det är påslaget i Inställningar) | |
| `[Washi](https://washi.malikov.tech)` | en länk | <kbd>cmd-k</kbd> |

Om du har markerat text och skriver `*`, `` ` `` eller `~` omsluts markeringen av tecknet. Parenteser och citattecken omsluter också en markering.

<kbd>shift-enter</kbd> börjar en ny rad i samma stycke.

## Rubriker {#headings}

Skriv ett till sex `#` och ett mellanslag i början av en rad:

```markdown
# Rubrik 1
## Rubrik 2
### Rubrik 3
```

Eller tryck på <kbd>cmd-1</kbd> till <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> gör om en rubrik till vanlig text. Rubrikerna visas under Disposition i sidofältet (<kbd>cmd-shift-2</kbd>); klicka på en för att hoppa dit.

## Listor och uppgifter {#lists-and-tasks}

| Du skriver i början av en rad | Du får |
|---|---|
| `- ` eller `* ` eller `+ ` | en punktlista |
| `1. ` | en numrerad lista |
| `[ ] ` eller `- [ ] ` | en uppgift som inte är avbockad |
| `[x] ` | en avbockad uppgift |
| `> ` | ett citat |
| `---` och <kbd>enter</kbd> | en horisontell linje |

- <kbd>tab</kbd> drar in en listpunkt, <kbd>shift-tab</kbd> flyttar ut den igen.
- <kbd>enter</kbd> på en tom punkt avslutar listan.
- Klicka på en kryssruta för att bocka av den.
- Kortkommandon i menyn Format: punktlista <kbd>cmd-alt-u</kbd>, numrerad lista <kbd>cmd-alt-o</kbd>, checklista <kbd>cmd-alt-x</kbd>, citat <kbd>cmd-alt-q</kbd>.

## Notiser {#alerts}

Notiser i GitHub-stil är citat med en etikett på första raden:

```markdown
> [!TIP]
> Tryck på Esc för att lämna skrivmaskinsläget.
```

Etiketterna är `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` och `[!CAUTION]`. Var och en visas i sin egen färg.

## Tabeller {#tables}

Skriv en rubrikrad och tryck på <kbd>enter</kbd>:

```markdown
| Namn | Pris |
```

Washi skapar en tabell med den rubrikraden och en tom rad. Du kan också infoga en med <kbd>cmd-alt-t</kbd>. Sedan:

- <kbd>tab</kbd> och <kbd>shift-tab</kbd> flyttar mellan celler. <kbd>tab</kbd> i sista cellen lägger till en rad.
- <kbd>cmd-alt-up</kbd> och <kbd>cmd-alt-down</kbd> infogar en rad ovanför eller nedanför.
- <kbd>cmd-alt-left</kbd> och <kbd>cmd-alt-right</kbd> infogar en kolumn till vänster eller höger.
- <kbd>cmd-alt-backspace</kbd> raderar raden eller kolumnen.
- Handtaget bredvid en rad eller ovanför en kolumn öppnar en meny: infoga, radera och justering av kolumnen.
- <kbd>cmd-enter</kbd> lämnar tabellen och går till raden efter den.

Celler som kopierats från Excel, Numbers eller Google Sheets klistras in som en tabell.

## Kod {#code}

Skriv tre grava accenter och språket, och sedan <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Eller tryck på <kbd>cmd-alt-c</kbd>. Koden färgas efter sitt språk. När markören står i ett kodblock visas en språkknapp i hörnet. Radnummer kan slås på i [Inställningar](/docs/settings/#typing).

Du lämnar ett kodblock genom att trycka på <kbd>enter</kbd> på dess tomma sista rad, eller på nedåtpilen i slutet av en anteckning.

## Formler {#math}

Formler skrivs med LaTeX-syntax och ritas med KaTeX:

```markdown
I texten: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> infogar ett formelblock. Kemi fungerar med `\ce{…}`, till exempel `$\ce{H2O}$`.

## Diagram {#diagrams}

Mermaid-kodblock ritas som diagram:

````markdown
```mermaid
graph LR
  Idé --> Utkast --> Klart
```
````

Flödesscheman, sekvensdiagram, Gantt-scheman, cirkeldiagram och Mermaids övriga typer fungerar.

## Länkar {#links}

- Markera text och tryck på <kbd>cmd-k</kbd> för att lägga till en länk. När markören står i en länk visar en liten panel adressen; <kbd>cmd-k</kbd> öppnar den för redigering.
- <kbd>cmd|ctrl</kbd>-klicka på en länk, eller placera markören i den och tryck på <kbd>cmd-enter</kbd>, för att följa den.
- Länkar till andra anteckningar är relativa till anteckningen: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` öppnar anteckningen vid den rubriken. `[Ideas](ideas)` hittar `ideas.md`.
- `[Up](#top)` hoppar till en rubrik i samma anteckning.
- Länkar till andra filer öppnar dem i deras egna appar.

### Wikilänkar {#wiki-links}

Skriv en antecknings namn inom dubbla hakparenteser för att länka till den var som helst i mappen:

```markdown
Se [[Plan]], [[Plan#Steg 2]] eller [[Plan|planen]].
```

När du skriver `[[` visas anteckningarna i mappen. Om ingen anteckning har det namnet skapas den när du följer länken. Vid export blir wikilänkar vanliga länkar.

## Bilder {#pictures}

```markdown
![En katt på tangentbordet](assets/cat.jpg)
```

- Släpp en bild på en anteckning: den kopieras till en `assets`-mapp bredvid anteckningen och länkas.
- Eller välj Format → Bild… för att välja en: den infogas vid markören och kopieras till `assets` på samma sätt.
- Klicka på en bild för att ställa in storleken (Original, eller 25 till 100 % av spalten) och beskrivningen.
- En bild från webben kan sparas i `assets` med **Spara i assets**, så att anteckningen fungerar offline.

## Fotnoter och innehållsförteckning {#footnotes-and-contents}

```markdown
Washi sparar vanliga filer.[^1]

[^1]: Markdown, för att vara exakt.
```

En rad med `[TOC]` visar en innehållsförteckning som byggs av rubrikerna.

## HTML {#html}

Den HTML som README-filer använder visas som på GitHub: `<p align="center">`, `<img width="200">`, `<details>` och `<summary>`, `<kbd>`, `<b>`, `<br>`, länkar och tabeller. `<video>`, `<audio>` och `<iframe>` visas som kort som öppnas med ett klick. Klicka på ett HTML-block för att redigera källkoden.

## Skrivhjälp {#typing-help}

Allt detta kan stängas av i [Inställningar](/docs/settings/#typing).

| Funktion | Exempel |
|---|---|
| Stäng parenteser och citattecken | `(` lägger till `)`; `"` lägger till det avslutande citattecknet |
| Smart interpunktion | `--` blir —, `...` blir …, `"text"` blir ”text” |
| Emojikoder | `:smile:` blir 😄; när du skriver `:sm` visas en lista |
| Stavning | felstavade ord får röda prickar; högerklicka för förslag |

Smart interpunktion ändrar aldrig text i kod.

## Högerklicksmeny {#right-click-menu}

Högerklicka var som helst på sidan för de kommandon du behöver medan du skriver:

- på ett felstavat ord först stavningsförslag, sedan **Lär in stavning** och **Ignorera stavning**;
- Klipp ut, Kopiera, Klistra in och Klistra in som ren text;
- **Format**: fet, kursiv, genomstruken, överstrykning, kod i text och länk;
- **Styckeformat**: vanlig text, rubriker 1 till 6, citat och listor;
- **Infoga**: tabell, bild, kodblock, formelblock och horisontell linje;
- **Tabell**, inuti en tabell: lägg till rader och kolumner, eller radera raden eller kolumnen där markören står.

Ett högerklick flyttar inte markören: kommandot verkar på markeringen eller infogar vid markören.

## Klistra in {#pasting}

- Text som kopierats från Word, Google Docs, Pages eller en webbsida klistras in som ren Markdown.
- <kbd>cmd-shift-v</kbd> klistrar in som ren text, utan formatering.
- När du kopierar från Washi får andra appar formaterad text.
