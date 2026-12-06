---
title: Ajustes do Washi: todas as opções explicadas com exemplos
description: Todos os ajustes do Washi, o valor padrão e o que mudam: tema, fontes, tamanho do texto, largura da coluna, digitação, aspas, slides, assistente e arquivos.
nav: Ajustes
h1: Ajustes
lead: Todas as opções dos Ajustes do Washi, o valor inicial de cada uma e o que ela muda.
---

Abra os Ajustes com <kbd>cmd-,</kbd>, ou pelo menu Washi no Mac e pelo menu ☰ no Windows e no Linux. As alterações valem na hora; não há botão Salvar. Os Ajustes têm duas páginas: **Geral**, descrita aqui, e **Atalhos**, descrita em [Atalhos de teclado](/docs/shortcuts/#change-a-shortcut).

## Aparência {#appearance}

| Ajuste | Padrão | O que faz |
|---|---|---|
| Tema | Sistema | **Sistema** segue o modo claro ou escuro do computador. **Claro** e **Escuro** fixam um deles. Os temas personalizados da pasta de temas também aparecem aqui. |
| Idioma | Sistema | O idioma dos menus e das mensagens. O Washi fala 34 idiomas. |

<kbd>cmd-shift-l</kbd> alterna entre claro e escuro a qualquer momento. Para criar seu próprio tema, veja [Temas personalizados](/docs/views/#custom-themes).

## Texto {#text}

| Ajuste | Padrão | O que faz |
|---|---|---|
| Fonte do Texto | Sistema | A fonte do texto da nota. Qualquer fonte instalada no computador. |
| Fonte do Código | Monoespaçada do Sistema | A fonte dos blocos de código, do código em linha e do modo de código-fonte. |
| Tamanho do Texto | 16 | O tamanho do texto em pontos, com zoom de 100%, de 10 a 32. |
| Largura da Coluna | 48 | A largura da coluna de texto em em, de 30 a 120. Um em comporta cerca de dois caracteres, então 48 cabem cerca de 96 caracteres por linha. |

Exemplo: com Tamanho do Texto 18 e Largura da Coluna 40, o texto fica maior e as linhas ficam mais curtas, o que facilita a leitura em uma tela grande. O zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) muda o tamanho da nota só no momento, sem alterar estes ajustes.

## Digitação {#typing}

| Ajuste | Padrão | O que faz | Exemplo |
|---|---|---|---|
| Números de linha nos blocos de código | Desativado | Numera as linhas de todos os blocos de código. | |
| Sobrescrito ^x^ | Ativado | O texto entre acentos circunflexos aparece elevado. Na exportação, ele vira `<sup>`. | `x^2^` → x² |
| Subscrito ~x~ | Desativado | O texto entre tis simples aparece rebaixado. Vem desativado porque o GitHub lê um único `~` como tachado. | `H~2~O` → H₂O |
| Fechar parênteses e aspas | Ativado | Digitar um parêntese ou aspas de abertura adiciona o fechamento. Com texto selecionado, ele é envolvido, e `*`, `` ` `` e `~` o formatam. | `(` → `()` |
| Pontuação inteligente | Ativado | Transforma os sinais de máquina de escrever em sinais tipográficos. Nunca dentro de código. | `--` → —, `...` → …, `it's` → it’s |
| Aspas | Conforme o idioma | As aspas que a pontuação inteligente digita. | veja abaixo |
| Códigos de emoji | Ativado | Transforma um código entre dois-pontos em emoji e mostra uma lista enquanto você digita. | `:tada:` → 🎉 |
| Verificar ortografia | Ativado | Sublinha palavras com erro com pontos vermelhos. Clique com o botão direito em uma delas para ver sugestões, **Memorizar Ortografia** ou **Ignorar Ortografia**. | |

### Aspas {#quotes}

| Opção | Digitar `"citação"` resulta em |
|---|---|
| Conforme o idioma | as aspas do idioma do Washi, conforme a lista abaixo |
| “ ” | “citação” |
| « » | «citação» |
| „ “ | „citação“ |
| Retas | "citação", sem alteração |

**Conforme o idioma** segue o idioma dos menus do Washi (Ajustes → Idioma), não o idioma da nota. Russo, ucraniano, francês, espanhol, italiano, português, catalão, grego, norueguês, árabe, persa e vietnamita usam « ». Alemão, tcheco, eslovaco, polonês, romeno, croata, húngaro, dinamarquês, búlgaro e lituano usam „ “. Todos os outros idiomas usam “ ”.

### Dicionários de ortografia {#spelling-dictionaries}

- O **macOS** usa os dicionários do próprio Mac. As palavras que você memoriza são compartilhadas com os outros apps do Mac.
- O **Windows** usa os corretores ortográficos do próprio Windows, para os idiomas adicionados nas Configurações do Windows.
- O **Linux** usa dicionários do Hunspell em `/usr/share/hunspell` e pastas parecidas. Instale os dos seus idiomas, por exemplo `sudo apt install hunspell-de-de` ou `sudo dnf install hunspell-de`.

Cada sistema de escrita é verificado no próprio idioma, então russo e inglês na mesma nota são verificados.

## Slides {#slides}

Padrões para todas as apresentações. Os ajustes que a própria apresentação define no front matter têm prioridade. Veja [Slides](/docs/slides/).

| Ajuste | Padrão | O que faz |
|---|---|---|
| Tema | Clássico | **Clássico**, **Quente (Gaia)** ou **Centralizado (Uncover)**: os três temas do Marp. |
| Slides escuros | Desativado | Texto claro em slides escuros. Um slide com a classe `invert` fica claro. |
| Tamanho | 16:9 | 16:9 ou 4:3. |
| Fonte dos slides | Igual ao texto | Uma fonte só para os slides. |
| Números dos slides | Ativado | Números no canto de cada slide. |
| Cabeçalho | vazio | Texto no topo de cada slide. `{title}` é substituído pelo nome da nota. |
| Rodapé | vazio | Texto na parte de baixo de cada slide, com `{title}` como no cabeçalho. |

Exemplo: o rodapé `{title} · ACME` em uma nota chamada `Balanço T4.md` mostra “Balanço T4 · ACME” em cada slide.

## Assistente {#assistant}

| Ajuste | Padrão | O que faz |
|---|---|---|
| Assistente | Automático | Qual ferramenta de IA usar: Claude Code, Codex, Gemini CLI ou Ollama. **Automático** usa a primeira encontrada no computador. |
| Modelo para … | vazio | Um nome de modelo para essa ferramenta. Vazio usa o padrão da própria ferramenta. |

Seu texto vai só para a ferramenta que você escolher. Veja [Assistente](/docs/assistant/).

## Arquivos {#files}

| Ajuste | O que faz |
|---|---|
| Arquivos Markdown | Mostra se o Washi abre arquivos `.md` com clique duplo, com um botão para torná-lo o app padrão. Aparece nos sistemas em que o Washi consegue verificar isso. |
| Pandoc | Mostra se o Pandoc está instalado, com um botão para baixá-lo. O Pandoc só é necessário para exportar EPUB, LaTeX, OpenDocument e RTF. |

## Pasta de dados {#data-folder}

Ajustes, atalhos, temas personalizados e abas não salvas ficam em uma única pasta:

| Sistema | Pasta |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Dentro dela:

- `settings.json`: os ajustes desta página.
- `keymap.json`: seus atalhos personalizados. Veja [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: temas personalizados.

Para recomeçar com os ajustes padrão, encerre o Washi e apague o `settings.json`. Se o arquivo não puder ser lido, o Washi abre com os padrões e guarda o arquivo danificado como `settings.json.bad`.

### settings.json {#settingsjson}

O arquivo pode ser editado à mão enquanto o Washi está fechado. Todas as chaves são opcionais:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` ou o nome de um tema personalizado.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` ou `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` significa a escolha do sistema ou Automático.
- `offer_default_app`: `false` oculta a barra que oferece abrir arquivos Markdown no Washi.

### Ajustes separados para testes {#separate-settings-for-testing}

Defina a variável de ambiente `WASHI_SESSION_DIR` com outra pasta para rodar o Washi com ajustes e abas não salvas próprios, por exemplo para testar uma nova versão sem mexer nos seus:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
