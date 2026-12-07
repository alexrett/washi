---
title: Escrevendo em Markdown no Washi: sintaxe com exemplos
description: O que digitar no Washi para títulos, listas, tarefas, tabelas, código, fórmulas, diagramas, links, links wiki, imagens, notas de rodapé e alertas.
nav: Escrevendo em Markdown
h1: Escrevendo em Markdown
lead: Digite Markdown e o Washi formata o texto na hora. O arquivo guarda o Markdown, então qualquer outro app consegue lê-lo.
---

## Como funciona {#how-it-works}

O Washi não tem uma pré-visualização separada. Quando você digita `## ` no início de uma linha, ela vira um título na hora. Quando você fecha `**negrito**`, os asteriscos somem e a palavra fica em negrito. Um <kbd>cmd-z</kbd> traz de volta o texto literal, se você queria os asteriscos.

Você também pode formatar com atalhos e com o menu Formatar, sem digitar Markdown nenhum. Para ver e editar o Markdown puro, pressione <kbd>cmd-/</kbd> e entre no [modo de código-fonte](/docs/views/#source-mode).

## Texto {#text}

| Você digita | Você obtém | Ou pressione |
|---|---|---|
| `**bold**` | **negrito** | <kbd>cmd-b</kbd> |
| `*italic*` | *itálico* | <kbd>cmd-i</kbd> |
| `~~struck~~` | tachado | <kbd>cmd-shift-x</kbd> |
| um acento grave de cada lado | `código` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | realçado | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (sobrescrito) | |
| `H~2~O` | H₂O (subscrito, quando ativado nos Ajustes) | |
| `[Washi](https://washi.malikov.tech)` | um link | <kbd>cmd-k</kbd> |

Com um texto selecionado, digitar `*`, `` ` `` ou `~` envolve a seleção com esse sinal. Parênteses e aspas também envolvem a seleção.

<kbd>shift-enter</kbd> começa uma nova linha dentro do mesmo parágrafo.

## Títulos {#headings}

Digite de um a seis `#` e um espaço no início da linha:

```markdown
# Título 1
## Título 2
### Título 3
```

Ou pressione de <kbd>cmd-1</kbd> a <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> transforma um título de volta em texto normal. Os títulos aparecem na Estrutura da barra lateral (<kbd>cmd-shift-2</kbd>); clique em um deles para ir até ele.

## Listas e tarefas {#lists-and-tasks}

| Você digita no início da linha | Você obtém |
|---|---|
| `- ` ou `* ` ou `+ ` | uma lista com marcadores |
| `1. ` | uma lista numerada |
| `[ ] ` ou `- [ ] ` | uma tarefa desmarcada |
| `[x] ` | uma tarefa marcada |
| `> ` | uma citação |
| `---` e <kbd>enter</kbd> | uma linha horizontal |

- <kbd>tab</kbd> recua um item da lista, <kbd>shift-tab</kbd> desfaz o recuo.
- <kbd>enter</kbd> em um item vazio encerra a lista.
- Clique em uma caixa de seleção para marcá-la.
- Atalhos do menu Formatar: lista com marcadores <kbd>cmd-alt-u</kbd>, lista numerada <kbd>cmd-alt-o</kbd>, lista de tarefas <kbd>cmd-alt-x</kbd>, citação <kbd>cmd-alt-q</kbd>.

## Alertas {#alerts}

Os alertas no estilo do GitHub são citações com um rótulo na primeira linha:

```markdown
> [!TIP]
> Pressione Esc para sair do modo máquina de escrever.
```

Os rótulos são `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` e `[!CAUTION]`. Cada um aparece com sua própria cor.

## Tabelas {#tables}

Digite uma linha de cabeçalho e pressione <kbd>enter</kbd>:

```markdown
| Nome | Preço |
```

O Washi cria uma tabela com esse cabeçalho e uma linha vazia. Ou insira uma com <kbd>cmd-alt-t</kbd>. Depois:

- <kbd>tab</kbd> e <kbd>shift-tab</kbd> passam de uma célula para outra. <kbd>tab</kbd> na última célula adiciona uma linha.
- <kbd>cmd-alt-up</kbd> e <kbd>cmd-alt-down</kbd> inserem uma linha acima ou abaixo.
- <kbd>cmd-alt-left</kbd> e <kbd>cmd-alt-right</kbd> inserem uma coluna à esquerda ou à direita.
- <kbd>cmd-alt-backspace</kbd> apaga a linha ou a coluna.
- A alça ao lado de uma linha ou acima de uma coluna abre um menu: inserir, apagar e alinhamento da coluna.
- <kbd>cmd-enter</kbd> sai da tabela para a linha seguinte.

Células copiadas do Excel, Numbers ou Google Sheets são coladas como tabela.

## Código {#code}

Digite três acentos graves e a linguagem, depois <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Ou pressione <kbd>cmd-alt-c</kbd>. O código ganha cores conforme a linguagem. Com o cursor em um bloco de código, um botão de linguagem aparece no canto dele. Os números de linha podem ser ativados nos [Ajustes](/docs/settings/#typing).

Para sair de um bloco de código, pressione <kbd>enter</kbd> na última linha vazia dele, ou a seta para baixo no final de uma nota.

## Fórmulas {#math}

As fórmulas usam a sintaxe do LaTeX e são desenhadas com o KaTeX:

```markdown
Na linha: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> insere um bloco matemático. Fórmulas químicas funcionam com `\ce{…}`, por exemplo `$\ce{H2O}$`.

## Diagramas {#diagrams}

Blocos de código Mermaid são desenhados como diagramas:

````markdown
```mermaid
graph LR
  Ideia --> Rascunho --> Pronto
```
````

Fluxogramas, diagramas de sequência, gráficos de Gantt, gráficos de pizza e os outros tipos do Mermaid funcionam.

## Links {#links}

- Selecione um texto e pressione <kbd>cmd-k</kbd> para adicionar um link. Com o cursor em um link, um pequeno painel mostra o endereço dele; <kbd>cmd-k</kbd> abre o painel para edição.
- <kbd>cmd|ctrl</kbd>-clique em um link, ou coloque o cursor nele e pressione <kbd>cmd-enter</kbd>, para segui-lo.
- Links para outras notas são relativos à nota: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` abre a nota naquele título. `[Ideas](ideas)` encontra `ideas.md`.
- `[Up](#top)` pula para um título na mesma nota.
- Links para outros arquivos os abrem nos apps deles.

### Links wiki {#wiki-links}

Escreva o nome de uma nota entre colchetes duplos para criar um link para ela em qualquer lugar da pasta:

```markdown
Veja [[Plano]], [[Plano#Passo 2]] ou [[Plano|o plano]].
```

Digitar `[[` mostra a lista das notas da pasta. Se nenhuma nota tiver esse nome, seguir o link cria a nota. Na exportação, os links wiki viram links comuns.

## Imagens {#pictures}

```markdown
![Um gato no teclado](assets/cat.jpg)
```

- Solte uma imagem em uma nota: ela é copiada para uma pasta `assets` ao lado da nota e recebe um link.
- Ou escolha Formatar → Imagem… para selecionar uma: ela entra na posição do cursor e é copiada para `assets` do mesmo jeito.
- Clique em uma imagem para definir o tamanho (Original, ou de 25 a 100% da coluna) e a descrição.
- Uma imagem da web pode ser salva em `assets` com **Salvar em assets**, para que a nota funcione offline.

## Notas de rodapé e sumário {#footnotes-and-contents}

```markdown
O Washi salva arquivos simples.[^1]

[^1]: Markdown, para ser exato.
```

Uma linha com `[TOC]` mostra um sumário montado a partir dos títulos.

## HTML {#html}

O HTML usado nos arquivos README aparece como no GitHub: `<p align="center">`, `<img width="200">`, `<details>` e `<summary>`, `<kbd>`, `<b>`, `<br>`, links e tabelas. `<video>`, `<audio>` e `<iframe>` aparecem como cartões que abrem com um clique. Clique em um bloco HTML para editar o código-fonte dele.

## Ajuda na digitação {#typing-help}

Cada um destes recursos pode ser desativado nos [Ajustes](/docs/settings/#typing).

| Recurso | Exemplo |
|---|---|
| Fechar parênteses e aspas | `(` adiciona `)`; `"` adiciona as aspas de fechamento |
| Pontuação inteligente | `--` vira —, `...` vira …, `"text"` vira «text» |
| Códigos de emoji | `:smile:` vira 😄; digitar `:sm` mostra uma lista |
| Verificar ortografia | palavras com erro ganham pontos vermelhos; clique com o botão direito para ver sugestões |

A pontuação inteligente nunca altera o texto dentro de código.

## Menu de contexto {#right-click-menu}

Clique com o botão direito em qualquer lugar da página para ter os comandos de que você precisa enquanto escreve:

- em uma palavra com erro, primeiro as sugestões de ortografia, depois **Memorizar Ortografia** e **Ignorar Ortografia**;
- Recortar, Copiar, Colar e Colar Como Texto Simples;
- **Formatar**: negrito, itálico, tachado, realçado, código em linha e link;
- **Estilo de Parágrafo**: texto normal, títulos de 1 a 6, citação e listas;
- **Inserir**: tabela, imagem, bloco de código, bloco matemático e linha horizontal;
- **Tabela**, dentro de uma tabela: adicionar linhas e colunas, ou apagar a linha ou a coluna onde está o cursor.

Um clique com o botão direito não move o cursor: o comando age sobre a seleção ou insere na posição do cursor.

## Colar {#pasting}

- Texto copiado do Word, Google Docs, Pages ou de uma página da web é colado como Markdown limpo.
- <kbd>cmd-shift-v</kbd> cola como texto simples, sem formatação.
- Ao copiar do Washi, os outros apps recebem texto formatado.
