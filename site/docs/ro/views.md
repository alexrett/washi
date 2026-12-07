---
title: Afișare în Washi: sursă, concentrare, mașină de scris, teme
description: Cum funcționează în Washi modul sursă, modul concentrare, modul mașină de scris, bara laterală, zoomul și bara de stare, și cum creezi o temă de culori proprie.
nav: Moduri de afișare și teme
h1: Moduri de afișare și teme
lead: Feluri de a privi o notiță: formatată sau brută, cu tot ce e în jur sau fără nimic, luminoasă sau întunecată.
---

## Fereastra {#the-window}

- **Filele**, sus: câte una pentru fiecare notiță deschisă.
- **Bara laterală**, în stânga, cu trei file: **Fișiere** (<kbd>cmd-shift-1</kbd>), **Structură** (<kbd>cmd-shift-2</kbd>) și **Caută** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> o afișează sau o ascunde. Trage de marginea ei ca să-i schimbi lățimea.
- **Notița**, la mijloc, într-o coloană cât de lată spune configurarea [Lățime coloană](/docs/settings/#text).
- **Bara de stare**, jos: dacă notița e salvată, numărul de cuvinte, caractere și propoziții, timpul de citire și butoane pentru modul sursă, modul mașină de scris, temă și asistent.
- **Asistentul**, în dreapta, când este deschis (<kbd>cmd-shift-a</kbd>).

## Modul sursă {#source-mode}

<kbd>cmd-/</kbd> arată notița ca Markdown brut, cu fiecare `#`, `*` și `|` la vedere. Apasă din nou ca să revii la afișarea formatată. Cât timp e activ, bara de stare arată **sursă**.

Modul sursă ține de filă: celelalte notițe rămân formatate. Scurtăturile de formatare și meniul Format funcționează doar în afișarea formatată.

Fișierele care nu sunt Markdown, cum ar fi HTML, JSON sau codul sursă, se deschid întotdeauna în modul sursă. Washi nu le rescrie niciodată ca Markdown.

## Modul mașină de scris {#typewriter-mode}

<kbd>f9</kbd> pornește și oprește modul mașină de scris. Îl găsești și în Vizualizare → Mod mașină de scris și ca buton în bara de stare.

În modul mașină de scris:

- rândul pe care scrii rămâne în mijlocul ferestrei, ca la o mașină de scris;
- filele, bara laterală, bara de stare și asistentul sunt ascunse, ca să rămână doar textul.

> **Ca să readuci totul, apasă Esc** (sau din nou F9). Poți și să dai clic pe butonul discret din colțul din dreapta sus al ferestrei sau să dai clic dreapta pe pagină și să alegi **Ieși din modul mașină de scris**.

## Modul concentrare {#focus-mode}

<kbd>f8</kbd> estompează toate paragrafele în afară de cel în care scrii. Apasă din nou ca să readuci restul. Îl găsești și în Vizualizare → Mod concentrare.

Modul concentrare și modul mașină de scris merg împreună: pornește-le pe amândouă pentru o pagină cu un singur paragraf luminos la mijloc și nimic altceva.

## Zoom {#zoom}

| Acțiune | Scurtătură |
|---|---|
| Mărește | <kbd>cmd-=</kbd> |
| Micșorează | <kbd>cmd--</kbd> |
| Dimensiune reală | <kbd>cmd-0</kbd> |

Zoomul schimbă doar notița: filele și bara laterală își păstrează dimensiunea. Pentru o schimbare de durată, setează [Dimensiune text](/docs/settings/#text).

## Luminos și întunecat {#light-and-dark}

<kbd>cmd-shift-l</kbd> sau butonul cu soare și lună din bara de stare comută între tema luminoasă și cea întunecată. Ca să urmezi sistemul sau să folosești mereu una dintre ele, alege în Configurări → Temă.

## Teme personalizate {#custom-themes}

O temă este un fișier JSON din dosarul `themes` al [dosarului de date](/docs/settings/#data-folder). Washi citește dosarul cât timp rulează: salvează un fișier acolo și temele lui apar în Configurări → Temă.

Pornește de la exemplul din codul sursă, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Un fișier conține un set de teme:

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

- `mode` este `light` sau `dark`.
- `colors` primește culori hex; o culoare cu opt cifre, ca `#C2410C33`, este parțial transparentă.
- Culorile pe care nu le specifici le primesc pe cele implicite pentru mod.
- Fișierul exemplu enumeră toate numele de culori, de la `title_bar.background` la `primary.background`.

## Ortografie {#spelling}

Cuvintele scrise greșit primesc puncte roșii. Dă clic dreapta pe unul pentru sugestii, **Învață ortografia** sau **Ignoră ortografia**. Ca s-o dezactivezi, folosește Configurări → [Verifică ortografia](/docs/settings/#typing).
