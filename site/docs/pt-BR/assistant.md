---
title: O assistente do Washi: edite notas com sua própria IA
description: Use Claude Code, Codex, Gemini CLI ou Ollama no Washi para melhorar, encurtar, traduzir ou resumir uma nota, ou criar slides. Sem serviço de IA próprio.
nav: Assistente
h1: Assistente
lead: Pergunte sobre uma nota ou deixe uma ferramenta de IA melhorar, encurtar ou traduzir o texto. O Washi usa uma ferramenta que você já tem; ele não tem serviço de IA próprio.
---

O assistente está no app de desktop para Mac, Windows e Linux.

## Do que você precisa {#what-you-need}

Uma destas ferramentas de linha de comando, instalada e com login feito no computador:

| Ferramenta | Onde conseguir |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), que roda modelos no seu próprio computador, offline |

O Washi encontra a ferramenta sozinho. Se não encontrar nenhuma, o assistente avisa; instale uma e reabra o Washi. Se houver mais de uma, escolha em Ajustes → Assistente ou com **Escolher assistente…** no menu do assistente.

Seu texto vai só para a ferramenta que você escolheu, na sua própria conta. Com o Ollama, ele não sai do computador.

## Abrir o assistente {#open-it}

<kbd>cmd-shift-a</kbd>, Visualizar → Assistente ou o botão de brilhos na barra de status. Ele abre ao lado da nota.

## Perguntar {#ask}

Digite uma pergunta sobre a nota e pressione <kbd>enter</kbd>, por exemplo:

- “Quais são as questões em aberto neste plano?”
- “Escreva três títulos para este post.”
- “O tom do segundo parágrafo está duro demais?”

**Parar** encerra uma resposta antes do fim. **Limpar conversa** recomeça do zero.

## Ações {#actions}

Selecione um texto para trabalhar só nessa parte; sem nada selecionado, a ação vale para a nota inteira.

| Ação | O que faz |
|---|---|
| Melhorar | Texto mais claro e fluente, com o mesmo sentido |
| Corrigir Gramática | Só ortografia, gramática e pontuação |
| Simplificar | Palavras e frases mais curtas |
| Mais Curto | As mesmas ideias em menos palavras |
| Mais Longo | Mais detalhes e exemplos |
| Mais Formal | Um tom profissional |
| Mais Amigável | Um tom mais caloroso e descontraído |
| Arrumar Formatação | Títulos, listas e espaçamento consistentes no Markdown |
| Resumir | Um resumo curto |
| Continuar Escrevendo | Continua de onde o texto termina |
| Traduzir… | Para o idioma que você escolher |
| Em slides | Transforma o texto em uma [apresentação](/docs/slides/) |

## Usar a resposta {#use-the-answer}

Abaixo de cada resposta ficam os botões que fazem sentido para ela:

- **Substituir** coloca o resultado de uma ação no lugar da seleção ou da nota.
- **Inserir Depois** adiciona o resultado depois do texto, para **Continuar Escrevendo**.
- **Abrir em nova aba** coloca o resultado em uma nova nota, como **Em slides** faz com a apresentação.
- **Inserir** coloca a resposta a uma pergunta no cursor ou no lugar da seleção.
- **Copiar** copia a resposta.

Um <kbd>cmd-z</kbd> desfaz o que o assistente alterou. As edições funcionam na visualização formatada, não no modo de código-fonte.

Se você alterou o texto enquanto o assistente trabalhava, o Washi não o substitui; copie a resposta em vez disso.

## Escolher um modelo {#choose-a-model}

Ajustes → Assistente → **Modelo para …** recebe um nome de modelo para cada ferramenta, por exemplo `sonnet` para o Claude Code ou `llama3.2` para o Ollama. Deixe em branco para usar o padrão da própria ferramenta.
