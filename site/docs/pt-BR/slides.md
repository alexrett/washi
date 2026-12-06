---
title: Crie slides a partir de Markdown no Washi
description: Apresente qualquer nota do Washi como slides: quebras, layouts, temas, imagens, colunas e notas do apresentador na sintaxe do Marp, e exporte para PDF.
nav: Apresentações
h1: Apresentações de slides
lead: Qualquer nota pode virar uma apresentação. Escreva em Markdown, pressione uma tecla e apresente.
---

## Apresentar uma nota como slides {#play-a-note-as-slides}

Visualizar → Reproduzir apresentação (<kbd>cmd-alt-p</kbd>). Durante a apresentação:

| Teclas | Ação |
|---|---|
| <kbd>right</kbd> ou <kbd>space</kbd> | Próximo slide |
| <kbd>left</kbd> | Slide anterior |
| <kbd>n</kbd> | Mostrar ou ocultar as notas do apresentador |
| <kbd>escape</kbd> | Encerrar a apresentação |

Arquivo → Exportar → Slides (PDF) salva a apresentação como PDF, um slide por página.

## Onde os slides começam {#where-slides-start}

- `---` sozinho em uma linha começa um novo slide.
- Uma nota sem nenhum `---` ganha um slide para cada título `#` e `##`, então uma nota comum já pode ser apresentada como está.
- O texto que não cabe em um slide é reduzido.

```markdown
# Balanço do 4º trimestre

Vendas e planos

---

## O que deu certo

- Dois mercados novos
- Cancelamentos caíram para 2%
```

## Comece por um modelo {#start-from-a-template}

- Arquivo → **Nova apresentação** abre uma apresentação que mostra todos os layouts. Mude o texto e fique com o que precisar.
- Formatar → **Slide** insere um layout no cursor: Slide de título, Tópicos, Duas colunas, Imagem à esquerda, Imagem à direita, Seção ou Nota do apresentador.
- A ação **Em slides** do [assistente](/docs/assistant/) transforma uma nota ou uma seleção em uma apresentação.

## Diretivas {#directives}

Os slides usam a sintaxe do [Marp](https://marp.app). Os ajustes da apresentação inteira ficam no front matter, no topo da nota:

```markdown
---
theme: gaia
paginate: true
footer: Balanço do 4º trimestre
---
```

| Diretiva | Valores | O que faz |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | A aparência da apresentação |
| `paginate` | `true`, `false` | Números dos slides |
| `size` | `16:9`, `4:3` | O formato dos slides |
| `header`, `footer` | qualquer texto | Texto em todos os slides |
| `headingDivider` | `1` a `6` | Começa um slide em cada título deste nível ou superior |
| `backgroundColor`, `color` | uma cor CSS | As cores dos slides e do texto |
| `class` | `lead`, `invert`, `columns` | Um layout para os slides |

## Layouts {#layouts}

Uma classe muda o layout de um slide. Coloque-a em um comentário HTML no slide:

```markdown
<!-- _class: lead -->
# Obrigado!
```

- `lead` centraliza o slide: bom para títulos e aberturas de seção.
- `invert` troca o claro pelo escuro.
- `columns` coloca cada subtítulo ou bloco em sua própria coluna.

`<!-- _class: … -->` com sublinhado vale só para este slide. `<!-- class: … -->` sem ele vale para este slide e para todos os seguintes.

## Imagens {#pictures}

| Você escreve | Você obtém |
|---|---|
| `![bg](photo.jpg)` | A imagem preenche o slide, atrás do texto |
| `![bg contain](photo.jpg)` | A imagem inteira cabe no slide |
| `![bg left:40%](photo.jpg)` | A imagem ocupa os 40% da esquerda e o texto fica à direita |
| `![bg right](photo.jpg)` | A imagem na metade direita |
| `![bg vertical](a.jpg)` | Vários fundos empilhados de cima para baixo, em vez de lado a lado |
| `![w:300](chart.png)` | A imagem com 300 pixels de largura |

## Notas do apresentador {#speaker-notes}

Qualquer outro comentário HTML é uma nota do apresentador. Ela não aparece no slide; pressione <kbd>n</kbd> durante a apresentação para lê-la.

```markdown
## Preço

- Grátis em todas as plataformas

<!-- Lembrar que é código aberto. -->
```

## Padrões para todas as apresentações {#defaults-for-every-deck}

Ajustes → Slides define o tema, os slides escuros, o tamanho, a fonte, os números dos slides, o cabeçalho e o rodapé das apresentações que não definem os seus. `{title}` no cabeçalho ou no rodapé é substituído pelo nome da nota. Veja [Ajustes](/docs/settings/#slides).
