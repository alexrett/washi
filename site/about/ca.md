---
title: Sobre el Washi: editor Markdown gratuït a tots els aparells
description: Per què existeix el Washi, què promet, com està fet en Rust amb GPUI i què ve després. Gratuït en cinc plataformes, codi obert, sense rastreig.
nav: Quant a
h1: Sobre el Washi
lead: Un editor Markdown que volia per a mi, a tots els meus aparells, gratuït i sense haver-se de registrar.
---

## Per què el vaig fer {#why}

Vaig fer servir el Typora durant anys i, en general, n'estava content. Després em vaig preguntar si em donava tot el que necessitava, i la resposta va ser que no, dues vegades.

- Volia el mateix editor al mòbil, i el Typora no té app mòbil.
- Una llicència funciona en tres aparells. Per afegir-ne un de nou, n'has de deixar un. I per què hauria de costar diners un editor de text?

Hi ha altres editors, és clar. L'Obsidian n'és un de bo, però la sincronització i la publicació són [serveis de pagament](/obsidian-alternative/). Sembla que a hores d'ara tothom ha escrit el seu propi editor, però els que vaig provar o eren de pagament o els faltava alguna cosa que faig servir cada dia.

Així que vaig escriure el Washi. Ara és l'editor on escric cada dia.

## Què promet el Washi {#promises}

- **Gratuït, a totes les plataformes.** Mac, Windows, Linux, iPhone i iPad, i Android. Sense prova, sense versió de pagament, sense claus de llicència. No es convertirà en un producte comercial.
- **Les teves notes són fitxers normals.** Cada nota és un fitxer `.md` en una carpeta que tries tu. Qualsevol altre editor les obre, avui i d'aquí a vint anys.
- **Sense compte ni rastreig.** Sense telemetria, sense analítiques, sense anuncis. L'app només es connecta a la xarxa quan li ho demanes: per sincronitzar amb Git, mostrar una imatge del web enllaçada en una nota o baixar el Pandoc.
- **Sense actualitzacions automàtiques.** Les versions noves arriben de la botiga, de Homebrew o de GitHub quan decideixes instal·lar-les.
- **Codi obert.** El codi és a [GitHub](https://github.com/alexrett/washi). Si no et fies d'una compilació, compila-la tu mateix.

## Què sap fer {#features}

- Markdown que es veu com el text acabat mentre escrius: taules, llistes de tasques, codi ressaltat, notes al peu, enllaços entre notes. Una tecla et porta al codi font.
- Fórmules en LaTeX i diagrames de Mermaid dibuixats dins de la nota.
- Exportació a PDF, Word, HTML, EPUB i LaTeX.
- El corrector ortogràfic del teu propi sistema, en les teves llengües.
- Diapositives senzilles escrites en Markdown, a l'estil de [Marp](https://marp.app/).
- Un assistent que fa servir l'eina d'IA que ja tens, com ara Claude Code, Codex, Gemini CLI o Ollama, dins de l'app d'escriptori. El Washi no té cap servei d'IA propi.
- Poques distraccions: gairebé tot té una drecera de teclat, hi ha el mode de concentració i el mode màquina d'escriure, i la mida del text canvia amb una tecla.
- Temes clar i fosc, i temes propis.
- No cal desar res a mà. Comença a escriure i la nota ja queda guardada a l'app fins que li donis un lloc al disc, com fa el Sublime Text.
- Tres maneres de tenir les notes a diversos aparells:
  - enviar una nota amb qualsevol app de l'aparell;
  - posar la carpeta a iCloud Drive, Dropbox, OneDrive o qualsevol altre servei de sincronització de carpetes;
  - sincronitzar amb Git. El Git està integrat a les apps de mòbil i tauleta. A l'ordinador, el Washi fa servir el Git que ja tens, amb un assistent dins de l'app.
- En curs: una disposició per a l'iPhone Duo plegable.

Tot s'explica pas a pas a la [guia d'ús](/docs/).

## Com està fet {#how}

El Washi està escrit en Rust i dibuixa la seva pròpia interfície amb [GPUI](https://www.gpui.rs/), el framework de l'editor [Zed](https://zed.dev/). No hi ha cap pàgina web a dins: s'obre ràpid i es manté lleuger.

Un sol codi serveix les cinc plataformes. GPUI funciona al Mac, Windows i Linux; per a l'iPhone, l'iPad i Android, el Washi porta les seves pròpies adaptacions. La interfície està traduïda a 34 llengües, i aquest lloc web també.

La primera línia es va escriure el 29 de novembre de 2026, i la versió 1.0 va sortir el mateix dia. La primera setmana el Washi va tenir 14 versions. La major part del codi es va escriure amb un assistent de programació amb IA: tot desenvolupador que es respecti ha d'escriure algun dia un editor de text, i aquest és el meu.

Cada versió es compila per a les cinc plataformes a les màquines gratuïtes de GitHub. Això porta temps, així que les versions sortiran cada dues a quatre setmanes.

## Què ve després {#next}

- Apps més petites: les compilacions encara porten molta informació de depuració.
- Obrir més ràpid els fitxers grans.
- Polir cada plataforma. Provo sobretot al Mac i a l'iPhone; Windows, Linux i Android funcionen, però necessiten més atenció.
- Una sensació general millor, en els petits detalls.
- Més proves automàtiques a cada plataforma.

## Gràcies {#thanks}

El Washi no existiria sense l'equip i la comunitat de Zed i el seu GPUI. També es basa en [Typst](https://typst.app/) per al PDF i les diapositives, RaTeX per a les fórmules, merman per a Mermaid, cosmic-text per al text, syntect i tree-sitter per ressaltar el codi, libgit2 per al Git als mòbils, [Pandoc](https://pandoc.org/) per a EPUB i LaTeX, i molts altres projectes de codi obert.

## Participa-hi {#join}

Si aquesta manera de fer les coses et fa el pes, benvingut. Fes servir el Washi, [informa de problemes i idees](https://github.com/alexrett/washi/issues) i envia canvis a [GitHub](https://github.com/alexrett/washi). Escriure hauria de ser còmode, en qualsevol aparell, i gratuït.
