---
title: Criar diapositivos a partir de Markdown no Washi
description: Apresente qualquer nota do Washi: quebras de diapositivo, esquemas, temas, imagens, colunas e notas do orador na sintaxe do Marp, e exportação para PDF.
nav: Diapositivos
h1: Diapositivos
lead: Qualquer nota pode ser reproduzida como apresentação. Escreva-a em Markdown, prima uma tecla e apresente.
---

## Reproduzir uma nota como diapositivos {#play-a-note-as-slides}

Visualização → Reproduzir apresentação (<kbd>cmd-alt-p</kbd>). Durante a apresentação:

| Teclas | Ação |
|---|---|
| <kbd>right</kbd> ou <kbd>space</kbd> | Diapositivo seguinte |
| <kbd>left</kbd> | Diapositivo anterior |
| <kbd>n</kbd> | Mostrar ou ocultar as notas do orador |
| <kbd>escape</kbd> | Terminar a apresentação |

Ficheiro → Exportar → Diapositivos (PDF) guarda a apresentação como PDF, um diapositivo por página.

## Onde começam os diapositivos {#where-slides-start}

- `---` numa linha sozinho começa um novo diapositivo.
- Uma nota sem nenhum `---` tem um diapositivo por cada título `#` e `##`, por isso uma nota comum pode ser apresentada tal como está.
- O texto que não cabe num diapositivo é reduzido.

```markdown
# Balanço do 4.º trimestre

Vendas e planos

---

## O que correu bem

- Dois novos mercados
- Taxa de abandono reduzida para 2%
```

## Começar a partir de um modelo {#start-from-a-template}

- Ficheiro → **Nova apresentação** abre uma apresentação que mostra todos os esquemas. Altere o texto e fique com o que precisar.
- Formatação → **Diapositivo** insere um esquema no cursor: Diapositivo de título, Tópicos, Duas colunas, Imagem à esquerda, Imagem à direita, Secção ou Nota do orador.
- A ação **Em diapositivos** do [assistente](/docs/assistant/) transforma uma nota ou uma seleção numa apresentação.

## Diretivas {#directives}

Os diapositivos usam a sintaxe do [Marp](https://marp.app). As definições de toda a apresentação ficam no front matter, no topo da nota:

```markdown
---
theme: gaia
paginate: true
footer: Balanço do 4.º trimestre
---
```

| Diretiva | Valores | O que faz |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | O aspeto da apresentação |
| `paginate` | `true`, `false` | Números dos diapositivos |
| `size` | `16:9`, `4:3` | O formato dos diapositivos |
| `header`, `footer` | qualquer texto | Texto em todos os diapositivos |
| `headingDivider` | `1` a `6` | Começa um diapositivo em cada título deste nível ou superior |
| `backgroundColor`, `color` | uma cor CSS | Cores dos diapositivos e do texto |
| `class` | `lead`, `invert`, `columns` | Um esquema para os diapositivos |

## Esquemas {#layouts}

Uma classe altera o esquema de um diapositivo. Coloque-a num comentário HTML no diapositivo:

```markdown
<!-- _class: lead -->
# Obrigado!
```

- `lead` centra o diapositivo: bom para títulos e separadores de secção.
- `invert` troca o claro pelo escuro.
- `columns` coloca cada subtítulo ou bloco na sua própria coluna.

`<!-- _class: … -->` com sublinhado aplica-se apenas a este diapositivo. `<!-- class: … -->` sem sublinhado aplica-se a este diapositivo e a todos os seguintes.

## Imagens {#pictures}

| Escreve | Obtém |
|---|---|
| `![bg](photo.jpg)` | A imagem preenche o diapositivo, por trás do texto |
| `![bg contain](photo.jpg)` | A imagem inteira cabe no diapositivo |
| `![bg left:40%](photo.jpg)` | A imagem ocupa os 40% da esquerda e o texto fica à direita |
| `![bg right](photo.jpg)` | A imagem na metade direita |
| `![bg vertical](a.jpg)` | Vários fundos empilhados de cima para baixo, em vez de lado a lado |
| `![w:300](chart.png)` | A imagem com 300 píxeis de largura |

## Notas do orador {#speaker-notes}

Qualquer outro comentário HTML é uma nota do orador. Não aparece no diapositivo; prima <kbd>n</kbd> durante a apresentação para a ler.

```markdown
## Preços

- Gratuito em todas as plataformas

<!-- Lembrar que é de código aberto. -->
```

## Predefinições para todas as apresentações {#defaults-for-every-deck}

Definições → Diapositivos define o tema, os diapositivos escuros, o tamanho, o tipo de letra, os números dos diapositivos, o cabeçalho e o rodapé para as apresentações que não definem os seus. `{title}` no cabeçalho ou no rodapé é substituído pelo nome da nota. Consulte [Definições](/docs/settings/#slides).
