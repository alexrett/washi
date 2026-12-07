---
title: Vistes del Washi: codi font, concentració i temes
description: Com funcionen els modes de codi font, de concentració i màquina d'escriure, la barra lateral, el zoom i la barra d'estat, i com crear un tema de colors.
nav: Vistes i temes
h1: Vistes i temes
lead: Maneres de veure una nota: amb format o en brut, amb tot el que l'envolta o sense res, en clar o en fosc.
---

## La finestra {#the-window}

- **Les pestanyes**, a la part superior: una per cada nota oberta.
- **La barra lateral**, a l'esquerra, amb tres pestanyes: **Arxius** (<kbd>cmd-shift-1</kbd>), **Esquema** (<kbd>cmd-shift-2</kbd>) i **Cerca** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> la mostra o l'amaga. Arrossega'n la vora per canviar-ne l'amplada.
- **La nota**, al mig, en una columna tan ampla com indica l'opció [Amplada de columna](/docs/settings/#text).
- **La barra d'estat**, a la part inferior: si la nota està desada, les paraules, els caràcters, les frases i el temps de lectura, i botons per al mode de codi font, el mode màquina d'escriure, el tema i l'assistent.
- **L'assistent**, a la dreta, quan està obert (<kbd>cmd-shift-a</kbd>).

## Mode de codi font {#source-mode}

<kbd>cmd-/</kbd> mostra la nota com a Markdown en brut, amb tots els `#`, `*` i `|` visibles. Torna a prémer-ho per tornar a la vista amb format. Mentre està activat, la barra d'estat diu **codi font**.

El mode de codi font és per pestanya: les altres notes continuen amb format. Les dreceres de format i el menú Format només funcionen a la vista amb format.

Els fitxers que no són Markdown, com ara HTML, JSON o codi font, sempre s'obren en mode de codi font. El Washi mai no els reescriu com a Markdown.

## Mode màquina d'escriure {#typewriter-mode}

<kbd>f9</kbd> activa i desactiva el mode màquina d'escriure. També és a Visualització → Mode màquina d’escriure, i en un botó de la barra d'estat.

En mode màquina d'escriure:

- la línia on escrius es queda al mig de la finestra, com en una màquina d'escriure;
- les pestanyes, la barra lateral, la barra d'estat i l'assistent s'amaguen, i només queda el text.

> **Per recuperar-ho tot, prem Esc** (o torna a prémer F9). També pots fer clic al botó discret de la part superior dreta de la finestra, o fer clic amb el botó dret a la pàgina i triar **Surt del mode màquina d’escriure**.

## Mode de concentració {#focus-mode}

<kbd>f8</kbd> enfosqueix tots els paràgrafs menys el que estàs escrivint. Torna a prémer-ho per recuperar la resta. També és a Visualització → Mode de concentració.

El mode de concentració i el mode màquina d'escriure funcionen junts: activa'ls tots dos per tenir una pàgina amb un sol paràgraf ben visible al mig i res més.

## Zoom {#zoom}

| Acció | Drecera |
|---|---|
| Amplia | <kbd>cmd-=</kbd> |
| Redueix | <kbd>cmd--</kbd> |
| Mida real | <kbd>cmd-0</kbd> |

El zoom només canvia la nota: les pestanyes i la barra lateral mantenen la mida. Per a un canvi permanent, defineix la [Mida del text](/docs/settings/#text).

## Clar i fosc {#light-and-dark}

<kbd>cmd-shift-l</kbd>, o el botó del sol i la lluna de la barra d'estat, canvia entre el tema clar i el fosc. Per seguir el sistema, o per fer servir sempre un dels dos, tria-ho a Configuració → Tema.

## Temes personalitzats {#custom-themes}

Un tema és un fitxer JSON a la carpeta `themes` de la [carpeta de dades](/docs/settings/#data-folder). El Washi llegeix la carpeta mentre s'executa: desa-hi un fitxer i els seus temes apareixeran a Configuració → Tema.

Comença a partir de l'exemple del codi font, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Un fitxer conté un conjunt de temes:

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

- `mode` és `light` o `dark`.
- `colors` admet colors hexadecimals; un color de vuit dígits com `#C2410C33` és parcialment transparent.
- Els colors que no indiquis prenen els valors per defecte del mode.
- El fitxer d'exemple inclou tots els noms de color, des de `title_bar.background` fins a `primary.background`.

## Ortografia {#spelling}

Les paraules amb errors es marquen amb punts vermells. Fes clic amb el botó dret en una per veure suggeriments, **Aprèn l’ortografia** o **Ignora l’ortografia**. Per desactivar-ho, ves a Configuració → [Comprova l’ortografia](/docs/settings/#typing).
