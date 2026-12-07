---
title: Primers passos amb el Washi: instal·la, obre, escriu, desa
description: Instal·la el Washi al Mac, Windows o Linux, obre una carpeta de notes Markdown, escriu la primera nota i descobreix el desat, les pestanyes i l'obertura ràpida.
nav: Primers passos
h1: Primers passos
lead: Instal·la el Washi, obre una carpeta de notes i escriu la primera en pocs minuts.
---

## Instal·lació {#install}

| Sistema | Com |
|---|---|
| macOS 13 o posterior | Baixa el DMG, o executa `brew install --cask alexrett/tap/washi`. Consulta [Washi per a Mac](/mac/). |
| Windows 10 o posterior, 64 bits | Instal·la'l des de la [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), executa l'instal·lador o el `washi.exe` portàtil. Consulta [Washi per a Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 o posterior) | Instal·la el paquet `.deb` o `.rpm`, o descomprimeix l'arxiu. Consulta [Washi per a Linux](/linux/). |
| iPhone i iPad, iOS 17 o posterior | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 o posterior | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

El Washi és gratuït a totes les plataformes. No té compte, ni anuncis, ni rastreig.

## Obre les teves notes {#open-your-notes}

El Washi treballa amb els fitxers que ja tens al disc. No hi ha cap biblioteca on importar-los.

- **Una carpeta.** Arxiu → Obre una carpeta… (<kbd>cmd-shift-o</kbd>) mostra la carpeta a la barra lateral. Fes clic en una nota per obrir-la.
- **Un sol fitxer.** Arxiu → Obre… (<kbd>cmd-o</kbd>), o arrossega un fitxer a la finestra.
- **Un fitxer o una carpeta recents.** Arxiu → Obre els recents.
- **Des d'un terminal al Mac.** `open -a Washi notes.md folder/` obre els fitxers en pestanyes i la carpeta a la barra lateral.

Perquè el Washi obri els fitxers `.md` amb un doble clic, fes clic a **Fes-la per defecte** a la barra que pregunta «Vols obrir els fitxers Markdown amb el Washi per defecte?», o ves a Configuració → Arxius → Fitxers Markdown. **Ara no** amaga la barra per sempre; el botó de la configuració hi continua.

## Escriu {#write}

Prem <kbd>cmd-n</kbd> per obrir una pestanya nova i comença a escriure. El Markdown es converteix en format mentre escrius:

```markdown
# Llista de la compra

- [ ] Pa
- [x] Llet **fresca**
```

Aquí `# ` es converteix en un títol, `- [ ] ` en una casella i `**fresca**` en text en negreta. El fitxer conserva el Markdown, de manera que qualsevol altre editor el pot llegir. Consulta [Escriure en Markdown](/docs/writing/) per veure tot el que pots escriure.

## Desa {#save}

- <kbd>cmd-s</kbd> desa. La primera vegada, el Washi et demana un nom i una carpeta.
- <kbd>cmd-shift-s</kbd> desa una còpia amb un altre nom.
- La barra d'estat diu **editat** mentre una nota té canvis sense desar, i **desat** quan ja és al disc.

No pots perdre text sense desar en sortir de l'app. Les pestanyes sense desar es conserven i tornen a aparèixer en el següent inici, fins i tot després d'una fallada.

Quan deses, el Washi només reescriu les parts que has canviat. Els blocs que no has editat es queden exactament com eren, byte a byte, de manera que un fitxer escrit en un altre editor conserva el seu estil.

Si una nota canvia al disc mentre té canvis sense desar al Washi, una barra et pregunta quina versió vols conservar: **Carrega des del disc** o **Conserva la meva versió**.

## Troba una nota {#find-a-note}

- **Obertura ràpida** (<kbd>cmd-p</kbd>): escriu una part del nom d'una nota i prem <kbd>enter</kbd>.
- **Cerca a la carpeta** (<kbd>cmd-shift-f</kbd>): troba text a totes les notes de la carpeta de la barra lateral.
- **Cerca a la nota** (<kbd>cmd-f</kbd>): ressalta totes les coincidències mentre escrius.

## Pestanyes {#tabs}

- Cada nota s'obre en la seva pròpia pestanya. <kbd>cmd-w</kbd> la tanca.
- <kbd>ctrl-tab</kbd> i <kbd>ctrl-shift-tab</kbd>, o <kbd>cmd-shift-]</kbd> i <kbd>cmd-shift-[</kbd>, passen d'una pestanya a una altra.
- Fes clic amb el botó dret en una pestanya, o fes servir el menú Finestra, per tancar les altres pestanyes, les pestanyes de la dreta o de l'esquerra, o totes les pestanyes.

## I ara què {#next}

- [Dreceres de teclat](/docs/shortcuts/)
- [Configuració](/docs/settings/)
- [Preguntes i respostes](/docs/faq/)
