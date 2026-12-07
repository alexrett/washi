---
title: Escrever Markdown no Washi: sintaxe com exemplos
description: O que escrever no Washi para títulos, listas, tarefas, tabelas, código, fórmulas, diagramas, ligações, ligações wiki, imagens, notas de rodapé e alertas.
nav: Escrever em Markdown
h1: Escrever em Markdown
lead: Escreva Markdown e o Washi formata-o à medida que avança. O ficheiro mantém o Markdown, por isso qualquer outra app o consegue ler.
---

## Como funciona {#how-it-works}

O Washi não tem uma pré-visualização à parte. Quando escreve `## ` no início de uma linha, a linha torna-se logo um título. Quando fecha `**negrito**`, os asteriscos desaparecem e a palavra fica a negrito. Um <kbd>cmd-z</kbd> repõe o texto literal, se queria mesmo os asteriscos.

Também pode formatar com atalhos e com o menu Formatação, sem escrever Markdown. Para ver e editar o Markdown em bruto, prima <kbd>cmd-/</kbd> para entrar no [modo de código-fonte](/docs/views/#source-mode).

## Texto {#text}

| Escreve | Obtém | Ou prima |
|---|---|---|
| `**bold**` | **negrito** | <kbd>cmd-b</kbd> |
| `*italic*` | *itálico* | <kbd>cmd-i</kbd> |
| `~~struck~~` | rasurado | <kbd>cmd-shift-x</kbd> |
| um acento grave de cada lado | `código` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | realçado | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (sobrescrito) | |
| `H~2~O` | H₂O (subscrito, quando ativado nas Definições) | |
| `[Washi](https://washi.malikov.tech)` | uma ligação | <kbd>cmd-k</kbd> |

Com texto selecionado, escrever `*`, `` ` `` ou `~` envolve a seleção nessa marca. Os parênteses e as aspas também envolvem a seleção.

<kbd>shift-enter</kbd> começa uma nova linha dentro do mesmo parágrafo.

## Títulos {#headings}

Escreva de um a seis `#` e um espaço no início de uma linha:

```markdown
# Título 1
## Título 2
### Título 3
```

Ou prima <kbd>cmd-1</kbd> a <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> volta a transformar um título em texto normal. Os títulos aparecem na Estrutura da barra lateral (<kbd>cmd-shift-2</kbd>); clique num para saltar para ele.

## Listas e tarefas {#lists-and-tasks}

| Escreve no início de uma linha | Obtém |
|---|---|
| `- ` ou `* ` ou `+ ` | uma lista com marcas |
| `1. ` | uma lista numerada |
| `[ ] ` ou `- [ ] ` | uma tarefa por assinalar |
| `[x] ` | uma tarefa assinalada |
| `> ` | uma citação |
| `---` e <kbd>enter</kbd> | uma linha horizontal |

- <kbd>tab</kbd> aumenta o avanço de um item da lista, <kbd>shift-tab</kbd> diminui-o.
- <kbd>enter</kbd> num item vazio termina a lista.
- Clique numa caixa de verificação para a assinalar.
- Atalhos do menu Formatação: lista com marcas <kbd>cmd-alt-u</kbd>, lista numerada <kbd>cmd-alt-o</kbd>, lista de tarefas <kbd>cmd-alt-x</kbd>, citação <kbd>cmd-alt-q</kbd>.

## Alertas {#alerts}

Os alertas ao estilo do GitHub são citações com uma etiqueta na primeira linha:

```markdown
> [!TIP]
> Prima Esc para sair do modo máquina de escrever.
```

As etiquetas são `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` e `[!CAUTION]`. Cada uma é apresentada na sua própria cor.

## Tabelas {#tables}

Escreva uma linha de cabeçalho e prima <kbd>enter</kbd>:

```markdown
| Nome | Preço |
```

O Washi cria uma tabela com esse cabeçalho e uma linha vazia. Também pode inserir uma com <kbd>cmd-alt-t</kbd>. Depois:

- <kbd>tab</kbd> e <kbd>shift-tab</kbd> passam de uma célula para outra. <kbd>tab</kbd> na última célula acrescenta uma linha.
- <kbd>cmd-alt-up</kbd> e <kbd>cmd-alt-down</kbd> inserem uma linha acima ou abaixo.
- <kbd>cmd-alt-left</kbd> e <kbd>cmd-alt-right</kbd> inserem uma coluna à esquerda ou à direita.
- <kbd>cmd-alt-backspace</kbd> elimina a linha ou a coluna.
- A pega ao lado de uma linha ou por cima de uma coluna abre um menu: inserir, eliminar e alinhamento da coluna.
- <kbd>cmd-enter</kbd> sai da tabela para a linha seguinte.

As células copiadas do Excel, do Numbers ou do Google Sheets são coladas como tabela.

## Código {#code}

Escreva três acentos graves e o nome da linguagem, e depois <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Ou prima <kbd>cmd-alt-c</kbd>. O código é colorido de acordo com a linguagem. Com o cursor num bloco de código, aparece um botão de linguagem no canto. Os números de linha podem ser ativados nas [Definições](/docs/settings/#typing).

Para sair de um bloco de código, prima <kbd>enter</kbd> na última linha vazia, ou a seta para baixo no fim de uma nota.

## Fórmulas {#math}

As fórmulas usam a sintaxe do LaTeX e são desenhadas com o KaTeX:

```markdown
Em linha: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> insere um bloco matemático. A química funciona com `\ce{…}`, por exemplo `$\ce{H2O}$`.

## Diagramas {#diagrams}

Os blocos de código Mermaid são desenhados como diagramas:

````markdown
```mermaid
graph LR
  Ideia --> Rascunho --> Feito
```
````

Funcionam fluxogramas, diagramas de sequência, diagramas de Gantt, gráficos circulares e os restantes tipos do Mermaid.

## Ligações {#links}

- Selecione texto e prima <kbd>cmd-k</kbd> para adicionar uma ligação. Com o cursor numa ligação, um pequeno painel mostra o endereço; <kbd>cmd-k</kbd> abre-o para edição.
- Para seguir uma ligação, clique nela com <kbd>cmd|ctrl</kbd> premido, ou coloque o cursor nela e prima <kbd>cmd-enter</kbd>.
- As ligações para outras notas são relativas à nota: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` abre a nota nesse título. `[Ideas](ideas)` encontra `ideas.md`.
- `[Up](#top)` salta para um título da mesma nota.
- As ligações para outros ficheiros abrem-nos nas respetivas apps.

### Ligações wiki {#wiki-links}

Escreva o nome de uma nota entre parênteses retos duplos para criar uma ligação para ela, esteja onde estiver na pasta:

```markdown
Ver [[Plano]], [[Plano#Passo 2]] ou [[Plano|o plano]].
```

Ao escrever `[[` aparece a lista das notas da pasta. Se nenhuma nota tiver esse nome, seguir a ligação cria-a. Nas exportações, as ligações wiki passam a ligações normais.

## Imagens {#pictures}

```markdown
![Um gato em cima do teclado](assets/cat.jpg)
```

- Largue uma imagem numa nota: é copiada para uma pasta `assets` junto à nota e fica ligada.
- Ou escolha Formatação → Imagem… para selecionar uma: é inserida na posição do cursor e copiada para `assets` da mesma forma.
- Clique numa imagem para definir o tamanho (Original, ou de 25 a 100% da coluna) e a descrição.
- Uma imagem da web pode ser guardada em `assets` com **Guardar em assets**, para que a nota funcione offline.

## Notas de rodapé e índice {#footnotes-and-contents}

```markdown
O Washi guarda ficheiros simples.[^1]

[^1]: Markdown, para ser exato.
```

Uma linha com `[TOC]` mostra um índice criado a partir dos títulos.

## HTML {#html}

O HTML usado nos ficheiros README é apresentado como no GitHub: `<p align="center">`, `<img width="200">`, `<details>` e `<summary>`, `<kbd>`, `<b>`, `<br>`, ligações e tabelas. `<video>`, `<audio>` e `<iframe>` aparecem como cartões que abrem com um clique. Clique num bloco HTML para editar o código-fonte.

## Ajuda na escrita {#typing-help}

Cada uma destas funcionalidades pode ser desativada nas [Definições](/docs/settings/#typing).

| Funcionalidade | Exemplo |
|---|---|
| Fechar parênteses e aspas | `(` acrescenta `)`; `"` acrescenta as aspas de fecho |
| Pontuação inteligente | `--` passa a —, `...` passa a …, `"text"` passa a «text» |
| Códigos de emoji | `:smile:` passa a 😄; ao escrever `:sm` aparece uma lista |
| Ortografia | as palavras mal escritas ficam com pontos vermelhos; clique com o botão direito para ver sugestões |

A pontuação inteligente nunca altera o texto dentro de código.

## Menu de contexto {#right-click-menu}

Clique com o botão direito em qualquer ponto da página para ter à mão os comandos de que precisa enquanto escreve:

- numa palavra mal escrita, primeiro as sugestões ortográficas, depois **Memorizar ortografia** e **Ignorar ortografia**;
- Cortar, Copiar, Colar e Colar como texto simples;
- **Formatação**: negrito, itálico, rasurado, realçado, código em linha e ligação;
- **Estilo de parágrafo**: texto normal, títulos de 1 a 6, citação e listas;
- **Inserir**: tabela, imagem, bloco de código, bloco matemático e linha horizontal;
- **Tabela**, dentro de uma tabela: acrescentar linhas e colunas, ou eliminar a linha ou a coluna onde está o cursor.

Um clique com o botão direito não move o cursor: o comando atua sobre a seleção ou insere na posição do cursor.

## Colar {#pasting}

- O texto copiado do Word, do Google Docs, do Pages ou de uma página web é colado como Markdown limpo.
- <kbd>cmd-shift-v</kbd> cola como texto simples, sem formatação.
- Ao copiar do Washi, as outras apps recebem texto formatado.
