---
title: Definições do Washi: todas as opções explicadas com exemplos
description: Todas as definições do Washi, o valor predefinido e o que alteram: tema, letra, tamanho do texto, largura, ajuda na escrita, aspas, diapositivos, assistente.
nav: Definições
h1: Definições
lead: Todas as opções das Definições do Washi, o valor inicial de cada uma e o que alteram.
---

Abra as Definições com <kbd>cmd-,</kbd>, ou a partir do menu Washi no Mac e do menu ☰ no Windows e no Linux. As alterações aplicam-se de imediato; não há botão para guardar. As Definições têm duas páginas: **Geral**, descrita aqui, e **Atalhos**, descrita em [Atalhos de teclado](/docs/shortcuts/#change-a-shortcut).

## Aspeto {#appearance}

| Definição | Predefinição | O que faz |
|---|---|---|
| Tema | Sistema | **Sistema** segue o modo claro ou escuro do computador. **Claro** e **Escuro** fixam um deles. Os temas personalizados da pasta de temas também aparecem aqui. |
| Idioma | Sistema | O idioma dos menus e das mensagens. O Washi fala 34 idiomas. |

<kbd>cmd-shift-l</kbd> alterna entre claro e escuro a qualquer momento. Para criar o seu próprio tema, consulte [Temas personalizados](/docs/views/#custom-themes).

## Texto {#text}

| Definição | Predefinição | O que faz |
|---|---|---|
| Tipo de letra do texto | Sistema | O tipo de letra do texto da nota. Qualquer tipo de letra instalado no computador. |
| Tipo de letra do código | Monoespaçado do sistema | O tipo de letra dos blocos de código, do código em linha e do modo de código-fonte. |
| Tamanho do texto | 16 | O tamanho do texto em pontos com zoom a 100%, de 10 a 32. |
| Largura da coluna | 48 | A largura da coluna de texto em em, de 30 a 120. Um em corresponde a cerca de dois caracteres, por isso 48 permite cerca de 96 caracteres por linha. |

Exemplo: com Tamanho do texto 18 e Largura da coluna 40, o texto fica maior e as linhas mais curtas, o que facilita a leitura num ecrã grande. O zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) altera o tamanho da nota no momento, sem mexer nestas definições.

## Escrita {#typing}

| Definição | Predefinição | O que faz | Exemplo |
|---|---|---|---|
| Números de linha nos blocos de código | Desativado | Numera as linhas de todos os blocos de código. | |
| Sobrescrito ^x^ | Ativado | O texto entre acentos circunflexos aparece elevado. As exportações escrevem-no como `<sup>`. | `x^2^` → x² |
| Subscrito ~x~ | Desativado | O texto entre tis simples aparece rebaixado. Começa desativado porque o GitHub interpreta um `~` simples como rasurado. | `H~2~O` → H₂O |
| Fechar parênteses e aspas | Ativado | Ao escrever um parêntese ou umas aspas de abertura, acrescenta os de fecho. Com texto selecionado, envolve o texto, e `*`, `` ` `` e `~` formatam-no. | `(` → `()` |
| Pontuação inteligente | Ativado | Transforma os sinais de máquina de escrever em sinais tipográficos. Nunca dentro de código. | `--` → —, `...` → …, `it's` → it’s |
| Aspas | De acordo com o idioma | As aspas que a pontuação inteligente escreve. | ver abaixo |
| Códigos de emoji | Ativado | Transforma um código entre dois pontos num emoji e mostra uma lista enquanto escreve. | `:tada:` → 🎉 |
| Verificar ortografia | Ativado | Sublinha as palavras mal escritas com pontos vermelhos. Clique numa com o botão direito para ver sugestões, **Memorizar ortografia** ou **Ignorar ortografia**. | |

### Aspas {#quotes}

| Opção | Escrever `"quote"` dá |
|---|---|
| De acordo com o idioma | as aspas do idioma do Washi, segundo a lista abaixo |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Direitas | "quote", sem alterações |

**De acordo com o idioma** segue o idioma dos menus do Washi (Definições → Idioma), não o idioma da nota. Russo, ucraniano, francês, espanhol, italiano, português, catalão, grego, norueguês, árabe, persa e vietnamita usam « ». Alemão, checo, eslovaco, polaco, romeno, croata, húngaro, dinamarquês, búlgaro e lituano usam „ “. Todos os outros idiomas usam “ ”.

### Dicionários ortográficos {#spelling-dictionaries}

- O **macOS** usa os dicionários do próprio Mac. As palavras que memorizar são partilhadas com as outras apps do Mac.
- O **Windows** usa os verificadores ortográficos do próprio Windows, para os idiomas adicionados nas Definições do Windows.
- O **Linux** usa os dicionários Hunspell de `/usr/share/hunspell` e de pastas semelhantes. Instale os dos seus idiomas, por exemplo `sudo apt install hunspell-de-de` ou `sudo dnf install hunspell-de`.

Cada sistema de escrita é verificado no seu próprio idioma, por isso o russo e o inglês na mesma nota são ambos verificados.

## Diapositivos {#slides}

Predefinições para todas as apresentações. As definições próprias de uma apresentação, no front matter, têm prioridade. Consulte [Diapositivos](/docs/slides/).

| Definição | Predefinição | O que faz |
|---|---|---|
| Tema | Clássico | **Clássico**, **Quente (Gaia)** ou **Centrado (Uncover)**: os três temas do Marp. |
| Diapositivos escuros | Desativado | Texto claro em diapositivos escuros. Um diapositivo com a classe `invert` fica então claro. |
| Tamanho | 16:9 | 16:9 ou 4:3. |
| Tipo de letra dos diapositivos | Igual ao texto | Um tipo de letra só para os diapositivos. |
| Números dos diapositivos | Ativado | Números no canto de cada diapositivo. |
| Cabeçalho | vazio | Texto no topo de todos os diapositivos. `{title}` é substituído pelo nome da nota. |
| Rodapé | vazio | Texto no fundo de todos os diapositivos, com `{title}` como no cabeçalho. |

Exemplo: o Rodapé `{title} · ACME` numa nota chamada `Q4 review.md` mostra “Q4 review · ACME” em todos os diapositivos.

## Assistente {#assistant}

| Definição | Predefinição | O que faz |
|---|---|---|
| Assistente | Automático | A ferramenta de IA a usar: Claude Code, Codex, Gemini CLI ou Ollama. **Automático** usa a primeira que encontrar no computador. |
| Modelo para … | vazio | O nome de um modelo para essa ferramenta. Vazio usa a predefinição da própria ferramenta. |

O seu texto vai apenas para a ferramenta que escolher. Consulte [Assistente](/docs/assistant/).

## Ficheiros {#files}

| Definição | O que faz |
|---|---|
| Ficheiros Markdown | Mostra se o Washi abre os ficheiros `.md` com um duplo clique, com um botão para o tornar a app predefinida. Aparece nos sistemas onde o Washi consegue verificar isto. |
| Pandoc | Mostra se o Pandoc está instalado, com um botão para o transferir. O Pandoc só é necessário para exportar EPUB, LaTeX, OpenDocument e RTF. |

## Pasta de dados {#data-folder}

As definições, os atalhos, os temas personalizados e os separadores não guardados ficam numa única pasta:

| Sistema | Pasta |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Lá dentro:

- `settings.json`: as definições desta página.
- `keymap.json`: os seus próprios atalhos. Consulte [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: os temas personalizados.

Para recomeçar com as definições predefinidas, saia do Washi e apague `settings.json`. Se o ficheiro não puder ser lido, o Washi arranca com as predefinições e guarda o ficheiro danificado como `settings.json.bad`.

### settings.json {#settingsjson}

O ficheiro pode ser editado à mão enquanto o Washi está fechado. Todas as chaves são opcionais:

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
- `offer_default_app`: `false` oculta a barra que se oferece para abrir os ficheiros Markdown com o Washi.

### Definições separadas para testes {#separate-settings-for-testing}

Defina a variável de ambiente `WASHI_SESSION_DIR` com outra pasta para executar o Washi com definições e separadores não guardados próprios, por exemplo para experimentar uma nova versão sem mexer nos seus:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
