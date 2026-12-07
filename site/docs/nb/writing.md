---
title: Skrive Markdown i Washi: syntaks med eksempler
description: Hva du skriver i Washi for overskrifter, lister, oppgaver, tabeller, kode, formler, diagrammer, lenker, wikilenker, bilder, fotnoter og varsler.
nav: Skrive i Markdown
h1: Skrive i Markdown
lead: Skriv Markdown, så formaterer Washi teksten underveis. Filen beholder Markdown-koden, så alle andre apper kan lese den.
---

## Slik virker det {#how-it-works}

Washi har ingen egen forhåndsvisning. Når du skriver `## ` først på en linje, blir linjen straks en overskrift. Når du lukker `**bold**`, forsvinner stjernene og ordet blir fett. Ett <kbd>cmd-z</kbd> henter tilbake den bokstavelige teksten hvis du ville ha stjernene.

Du kan også formatere med hurtigtaster og Format-menyen uten å skrive Markdown. Vil du se og redigere den rå Markdown-koden, trykker du på <kbd>cmd-/</kbd> for [kildemodus](/docs/views/#source-mode).

## Tekst {#text}

| Du skriver | Du får | Eller trykk |
|---|---|---|
| `**bold**` | **fet** | <kbd>cmd-b</kbd> |
| `*italic*` | *kursiv* | <kbd>cmd-i</kbd> |
| `~~struck~~` | gjennomstreket | <kbd>cmd-shift-x</kbd> |
| en bakover-apostrof på hver side | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | uthevet | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (hevet skrift) | |
| `H~2~O` | H₂O (senket skrift, når det er slått på i Innstillinger) | |
| `[Washi](https://washi.malikov.tech)` | en lenke | <kbd>cmd-k</kbd> |

Er tekst markert, omslutter `*`, `` ` `` eller `~` markeringen med det tegnet. Parenteser og anførselstegn omslutter også en markering.

<kbd>shift-enter</kbd> begynner en ny linje i samme avsnitt.

## Overskrifter {#headings}

Skriv én til seks `#` og et mellomrom først på en linje:

```markdown
# Overskrift 1
## Overskrift 2
### Overskrift 3
```

Eller trykk på <kbd>cmd-1</kbd> til <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> gjør en overskrift om til vanlig tekst igjen. Overskriftene vises i Disposisjon i sidepanelet (<kbd>cmd-shift-2</kbd>); klikk på en for å hoppe dit.

## Lister og oppgaver {#lists-and-tasks}

| Du skriver først på en linje | Du får |
|---|---|
| `- ` eller `* ` eller `+ ` | en punktliste |
| `1. ` | en nummerert liste |
| `[ ] ` eller `- [ ] ` | en uavkrysset oppgave |
| `[x] ` | en avkrysset oppgave |
| `> ` | et sitat |
| `---` og <kbd>enter</kbd> | en vannrett linje |

- <kbd>tab</kbd> rykker inn et listepunkt, <kbd>shift-tab</kbd> flytter det ut igjen.
- <kbd>enter</kbd> på et tomt punkt avslutter listen.
- Klikk på en avkrysningsboks for å krysse av.
- Hurtigtaster i Format-menyen: punktliste <kbd>cmd-alt-u</kbd>, nummerert liste <kbd>cmd-alt-o</kbd>, sjekkliste <kbd>cmd-alt-x</kbd>, sitat <kbd>cmd-alt-q</kbd>.

## Varsler {#alerts}

Varsler i GitHub-stil er sitater med en etikett på første linje:

```markdown
> [!TIP]
> Trykk på Esc for å gå ut av skrivemaskinmodus.
```

Etikettene er `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` og `[!CAUTION]`. Hver av dem vises i sin egen farge.

## Tabeller {#tables}

Skriv en overskriftsrad og trykk på <kbd>enter</kbd>:

```markdown
| Navn | Pris |
```

Washi lager en tabell med den overskriften og en tom rad. Du kan også sette inn en tabell med <kbd>cmd-alt-t</kbd>. Deretter:

- <kbd>tab</kbd> og <kbd>shift-tab</kbd> flytter mellom cellene. <kbd>tab</kbd> i den siste cellen legger til en rad.
- <kbd>cmd-alt-up</kbd> og <kbd>cmd-alt-down</kbd> setter inn en rad over eller under.
- <kbd>cmd-alt-left</kbd> og <kbd>cmd-alt-right</kbd> setter inn en kolonne til venstre eller høyre.
- <kbd>cmd-alt-backspace</kbd> sletter raden eller kolonnen.
- Håndtaket ved siden av en rad eller over en kolonne åpner en meny: sett inn, slett og kolonnejustering.
- <kbd>cmd-enter</kbd> går ut av tabellen til linjen etter den.

Celler kopiert fra Excel, Numbers eller Google Sheets limes inn som en tabell.

## Kode {#code}

Skriv tre bakover-apostrofer og språket, og trykk deretter på <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Eller trykk på <kbd>cmd-alt-c</kbd>. Koden fargelegges etter språket. Når markøren står i en kodeblokk, vises en språkknapp i hjørnet. Linjenumre kan slås på i [Innstillinger](/docs/settings/#typing).

For å gå ut av en kodeblokk trykker du på <kbd>enter</kbd> på den tomme siste linjen, eller på pil ned på slutten av et notat.

## Formler {#math}

Formler bruker LaTeX-syntaks og tegnes med KaTeX:

```markdown
I teksten: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> setter inn en formelblokk. Kjemi virker med `\ce{…}`, for eksempel `$\ce{H2O}$`.

## Diagrammer {#diagrams}

Mermaid-kodeblokker tegnes som diagrammer:

````markdown
```mermaid
graph LR
  Idé --> Utkast --> Ferdig
```
````

Flytdiagrammer, sekvensdiagrammer, Gantt-diagrammer, sektordiagrammer og de andre Mermaid-typene virker.

## Lenker {#links}

- Marker tekst og trykk på <kbd>cmd-k</kbd> for å legge til en lenke. Når markøren står i en lenke, viser et lite panel adressen; <kbd>cmd-k</kbd> åpner den for redigering.
- <kbd>cmd|ctrl</kbd>-klikk på en lenke, eller sett markøren i den og trykk på <kbd>cmd-enter</kbd>, for å følge den.
- Lenker til andre notater er relative til notatet: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` åpner notatet ved den overskriften. `[Ideas](ideas)` finner `ideas.md`.
- `[Up](#top)` hopper til en overskrift i samme notat.
- Lenker til andre filer åpner dem i sine egne apper.

### Wikilenker {#wiki-links}

Skriv navnet på et notat i doble hakeparenteser for å lenke til det hvor som helst i mappen:

```markdown
Se [[Plan]], [[Plan#Steg 2]] eller [[Plan|planen]].
```

Når du skriver `[[`, vises notatene i mappen. Finnes det ikke noe notat med det navnet, opprettes det når du følger lenken. Ved eksport blir wikilenker til vanlige lenker.

## Bilder {#pictures}

```markdown
![En katt på tastaturet](assets/cat.jpg)
```

- Slipp et bilde i et notat: det kopieres til en `assets`-mappe ved siden av notatet og lenkes inn.
- Eller velg Format → Bilde… for å velge et: det settes inn ved markøren og kopieres til `assets` på samme måte.
- Klikk på et bilde for å angi størrelsen (Original, eller 25 til 100 % av spalten) og beskrivelsen.
- Et bilde fra nettet kan lagres i `assets` med **Lagre i assets**, så notatet virker uten nett.

## Fotnoter og innholdsfortegnelse {#footnotes-and-contents}

```markdown
Washi lagrer vanlige filer.[^1]

[^1]: Markdown, for å være nøyaktig.
```

En linje med `[TOC]` viser en innholdsfortegnelse laget ut fra overskriftene.

## HTML {#html}

HTML-en som README-filer bruker, vises som på GitHub: `<p align="center">`, `<img width="200">`, `<details>` og `<summary>`, `<kbd>`, `<b>`, `<br>`, lenker og tabeller. `<video>`, `<audio>` og `<iframe>` vises som kort som åpnes når du klikker. Klikk på en HTML-blokk for å redigere kildekoden.

## Skrivehjelp {#typing-help}

Hver av disse kan slås av i [Innstillinger](/docs/settings/#typing).

| Funksjon | Eksempel |
|---|---|
| Lukk parenteser og anførselstegn | `(` legger til `)`; `"` legger til det avsluttende anførselstegnet |
| Smart tegnsetting | `--` blir til —, `...` blir til …, `"text"` blir til «text» |
| Emoji-koder | `:smile:` blir til 😄; når du skriver `:sm`, vises en liste |
| Stavekontroll | feilstavede ord får røde prikker; høyreklikk for forslag |

Smart tegnsetting endrer aldri tekst i kode.

## Høyreklikkmeny {#right-click-menu}

Høyreklikk hvor som helst på siden for kommandoene du trenger mens du skriver:

- på et feilstavet ord først staveforslag, deretter **Lær stavemåte** og **Ignorer stavemåte**;
- Klipp ut, Kopier, Lim inn og Lim inn som ren tekst;
- **Format**: fet, kursiv, gjennomstreking, utheving, kode i tekst og lenke;
- **Avsnittsstil**: vanlig tekst, overskrifter 1 til 6, sitat og lister;
- **Sett inn**: tabell, bilde, kodeblokk, formelblokk og vannrett linje;
- **Tabell**, inne i en tabell: legg til rader og kolonner, eller slett raden eller kolonnen markøren står i.

Et høyreklikk flytter ikke markøren: kommandoen virker på markeringen, eller setter inn ved markøren.

## Innliming {#pasting}

- Tekst kopiert fra Word, Google Docs, Pages eller en nettside limes inn som ren Markdown.
- <kbd>cmd-shift-v</kbd> limer inn som ren tekst, uten formatering.
- Når du kopierer fra Washi, får andre apper formatert tekst.
