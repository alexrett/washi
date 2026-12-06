---
title: Washi: modos código-fonte, foco, máquina de escrever, temas
description: Como funcionam no Washi os modos código-fonte, foco e máquina de escrever, a barra lateral, o zoom e a barra de estado, e como criar um tema.
nav: Vistas e temas
h1: Vistas e temas
lead: Formas de ver uma nota: formatada ou em bruto, com tudo à volta ou sem nada, clara ou escura.
---

## A janela {#the-window}

- **Os separadores** em cima: um por cada nota aberta.
- **A barra lateral** à esquerda, com três separadores: **Ficheiros** (<kbd>cmd-shift-1</kbd>), **Estrutura** (<kbd>cmd-shift-2</kbd>) e **Procurar** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> mostra-a ou oculta-a. Arraste a margem para alterar a largura.
- **A nota** ao centro, numa coluna com a largura definida em [Largura da coluna](/docs/settings/#text).
- **A barra de estado** em baixo: se a nota está guardada, as palavras, os caracteres, as frases e o tempo de leitura, e botões para o modo de código-fonte, o modo máquina de escrever, o tema e o assistente.
- **O assistente** à direita, quando está aberto (<kbd>cmd-shift-a</kbd>).

## Modo de código-fonte {#source-mode}

<kbd>cmd-/</kbd> mostra a nota como Markdown em bruto, com todos os `#`, `*` e `|` visíveis. Prima de novo para voltar à vista formatada. Enquanto está ativo, a barra de estado indica **código-fonte**.

O modo de código-fonte aplica-se a cada separador: as outras notas continuam formatadas. Os atalhos de formatação e o menu Formatação só funcionam na vista formatada.

Os ficheiros que não são Markdown, como HTML, JSON ou código-fonte, abrem sempre no modo de código-fonte. O Washi nunca os reescreve como Markdown.

## Modo máquina de escrever {#typewriter-mode}

<kbd>f9</kbd> ativa e desativa o modo máquina de escrever. Também está em Visualização → Modo máquina de escrever e num botão da barra de estado.

No modo máquina de escrever:

- a linha em que está a escrever fica a meio da janela, como numa máquina de escrever;
- os separadores, a barra lateral, a barra de estado e o assistente ficam ocultos, para que só reste o texto.

> **Para recuperar tudo, prima F9 de novo.** No Mac, Visualização → Modo máquina de escrever na barra de menus também funciona. No Windows e no Linux, o menu fica oculto juntamente com os separadores, por isso a saída é a tecla F9.

## Modo foco {#focus-mode}

<kbd>f8</kbd> esbate todos os parágrafos exceto aquele em que está a escrever. Prima de novo para mostrar o resto. Também está em Visualização → Modo foco.

O modo foco e o modo máquina de escrever funcionam em conjunto: ative ambos para ter uma página com um único parágrafo destacado ao centro e mais nada.

## Zoom {#zoom}

| Ação | Atalho |
|---|---|
| Ampliar | <kbd>cmd-=</kbd> |
| Reduzir | <kbd>cmd--</kbd> |
| Tamanho real | <kbd>cmd-0</kbd> |

O zoom altera apenas a nota: os separadores e a barra lateral mantêm o tamanho. Para uma alteração duradoura, defina o [Tamanho do texto](/docs/settings/#text).

## Claro e escuro {#light-and-dark}

<kbd>cmd-shift-l</kbd>, ou o botão do sol e da lua na barra de estado, alterna entre o tema claro e o escuro. Para seguir o sistema ou usar sempre um deles, escolha em Definições → Tema.

## Temas personalizados {#custom-themes}

Um tema é um ficheiro JSON na pasta `themes` da [pasta de dados](/docs/settings/#data-folder). O Washi lê a pasta enquanto está a ser executado: guarde lá um ficheiro e os temas que contém aparecem em Definições → Tema.

Parta do exemplo no código-fonte, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Um ficheiro contém um conjunto de temas:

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

- `mode` é `light` ou `dark`.
- `colors` aceita cores hexadecimais; uma cor de oito dígitos como `#C2410C33` é parcialmente transparente.
- As cores que omitir ficam com as predefinidas para o modo.
- O ficheiro de exemplo lista todos os nomes de cores, de `title_bar.background` a `primary.background`.

## Ortografia {#spelling}

As palavras mal escritas ficam com pontos vermelhos. Clique numa com o botão direito para ver sugestões, **Memorizar ortografia** ou **Ignorar ortografia**. Para desativar, use Definições → [Verificar ortografia](/docs/settings/#typing).
