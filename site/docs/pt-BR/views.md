---
title: Visualizações do Washi: modos código-fonte, foco e temas
description: Como funcionam no Washi o modo de código-fonte, o modo foco, o modo máquina de escrever, a barra lateral, o zoom e a barra de status, e como criar um tema.
nav: Visualizações e temas
h1: Visualizações e temas
lead: Formas de ver uma nota: formatada ou em Markdown puro, com tudo em volta ou sem nada, clara ou escura.
---

## A janela {#the-window}

- **As abas** no topo: uma para cada nota aberta.
- **A barra lateral** à esquerda, com três abas: **Arquivos** (<kbd>cmd-shift-1</kbd>), **Estrutura** (<kbd>cmd-shift-2</kbd>) e **Buscar** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> mostra ou oculta a barra. Arraste a borda dela para mudar a largura.
- **A nota** no meio, em uma coluna com a largura definida no ajuste [Largura da Coluna](/docs/settings/#text).
- **A barra de status** embaixo: se a nota está salva, as palavras, caracteres, frases e o tempo de leitura dela, e botões para o modo de código-fonte, o modo máquina de escrever, o tema e o assistente.
- **O assistente** à direita, quando está aberto (<kbd>cmd-shift-a</kbd>).

## Modo de código-fonte {#source-mode}

<kbd>cmd-/</kbd> mostra a nota como Markdown puro, com todos os `#`, `*` e `|` visíveis. Pressione de novo para voltar à visualização formatada. A barra de status mostra **código-fonte** enquanto o modo está ativo.

O modo de código-fonte vale por aba: as outras notas continuam formatadas. Os atalhos de formatação e o menu Formatar só funcionam na visualização formatada.

Arquivos que não são Markdown, como HTML, JSON ou código-fonte, sempre abrem no modo de código-fonte. O Washi nunca os regrava como Markdown.

## Modo máquina de escrever {#typewriter-mode}

<kbd>f9</kbd> ativa e desativa o modo máquina de escrever. Ele também está em Visualizar → Modo Máquina de Escrever e em um botão da barra de status.

No modo máquina de escrever:

- a linha em que você digita fica no meio da janela, como em uma máquina de escrever;
- as abas, a barra lateral, a barra de status e o assistente ficam ocultos, e só sobra o texto.

> **Para trazer tudo de volta, pressione Esc** (ou F9 de novo). Você também pode clicar no botão discreto no canto superior direito da janela, ou clicar com o botão direito na página e escolher **Sair do Modo Máquina de Escrever**.

## Modo foco {#focus-mode}

<kbd>f8</kbd> esmaece todos os parágrafos, menos aquele em que você está escrevendo. Pressione de novo para trazer o resto de volta. Ele também está em Visualizar → Modo Foco.

O modo foco e o modo máquina de escrever funcionam juntos: ative os dois para ter uma página com um único parágrafo em destaque no meio e mais nada.

## Zoom {#zoom}

| Ação | Atalho |
|---|---|
| Ampliar | <kbd>cmd-=</kbd> |
| Reduzir | <kbd>cmd--</kbd> |
| Tamanho real | <kbd>cmd-0</kbd> |

O zoom muda só a nota: as abas e a barra lateral mantêm o tamanho. Para uma mudança permanente, defina o [Tamanho do Texto](/docs/settings/#text).

## Claro e escuro {#light-and-dark}

<kbd>cmd-shift-l</kbd>, ou o botão de sol e lua na barra de status, alterna entre o tema claro e o escuro. Para seguir o sistema, ou usar sempre um deles, escolha em Ajustes → Tema.

## Temas personalizados {#custom-themes}

Um tema é um arquivo JSON na pasta `themes` da [pasta de dados](/docs/settings/#data-folder). O Washi lê a pasta enquanto está aberto: salve um arquivo lá e os temas dele aparecem em Ajustes → Tema.

Comece pelo exemplo do código-fonte, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Um arquivo contém um conjunto de temas:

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
- `colors` recebe cores em hexadecimal; uma cor de oito dígitos como `#C2410C33` é parcialmente transparente.
- As cores que você omitir recebem as cores padrão do modo.
- O arquivo de exemplo lista todos os nomes de cores, de `title_bar.background` a `primary.background`.

## Ortografia {#spelling}

Palavras com erro ganham pontos vermelhos. Clique com o botão direito em uma delas para ver sugestões, **Memorizar Ortografia** ou **Ignorar Ortografia**. Para desativar, use Ajustes → [Verificar ortografia](/docs/settings/#typing).
