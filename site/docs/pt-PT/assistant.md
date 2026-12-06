---
title: Assistente do Washi: edite notas com a sua ferramenta de IA
description: Use Claude Code, Codex, Gemini CLI ou Ollama no Washi para melhorar, encurtar, traduzir ou resumir uma nota, ou criar diapositivos. Sem serviço de IA próprio.
nav: Assistente
h1: Assistente
lead: Faça perguntas sobre uma nota ou deixe uma ferramenta de IA melhorá-la, encurtá-la ou traduzi-la. O Washi usa uma ferramenta que já tem; não tem um serviço de IA próprio.
---

O assistente está na app de computador para Mac, Windows e Linux.

## O que é preciso {#what-you-need}

Uma destas ferramentas de linha de comandos, instalada e com sessão iniciada no computador:

| Ferramenta | Onde obter |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), que executa modelos no seu próprio computador, offline |

O Washi encontra a ferramenta sozinho. Se não encontrar nenhuma, o assistente avisa; instale uma e volte a abrir o Washi. Se houver mais do que uma, escolha em Definições → Assistente, ou com **Escolher assistente…** no menu do assistente.

O seu texto vai apenas para a ferramenta que escolheu, com a sua própria conta. Com o Ollama, não sai do computador.

## Abrir {#open-it}

<kbd>cmd-shift-a</kbd>, Visualização → Assistente, ou o botão das estrelas cintilantes na barra de estado. Abre ao lado da nota.

## Perguntar {#ask}

Escreva uma pergunta sobre a nota e prima <kbd>enter</kbd>, por exemplo:

- “Que questões estão em aberto neste plano?”
- “Escreve três títulos para esta publicação.”
- “O tom do segundo parágrafo é demasiado duro?”

**Parar** termina uma resposta mais cedo. **Limpar conversa** recomeça do zero.

## Ações {#actions}

Selecione texto para trabalhar só nessa parte; sem nada selecionado, a ação aplica-se à nota inteira.

| Ação | O que faz |
|---|---|
| Melhorar | Redação mais clara e fluida, com o mesmo significado |
| Corrigir gramática | Apenas ortografia, gramática e pontuação |
| Simplificar | Palavras e frases mais curtas |
| Mais curto | As mesmas ideias em menos palavras |
| Mais longo | Mais pormenores e exemplos |
| Mais formal | Um tom profissional |
| Mais simpático | Um tom mais caloroso e descontraído |
| Arrumar formatação | Títulos, listas e espaçamento coerentes no Markdown |
| Resumir | Um resumo breve |
| Continuar a escrever | Continua a partir do ponto onde o texto termina |
| Traduzir… | Para o idioma que escolher |
| Em diapositivos | Transforma o texto numa [apresentação](/docs/slides/) |

## Usar a resposta {#use-the-answer}

Por baixo de cada resposta aparecem os botões adequados:

- **Substituir** coloca o resultado de uma ação no lugar da seleção ou da nota.
- **Inserir depois** acrescenta-o a seguir ao texto, no caso de **Continuar a escrever**.
- **Abrir num novo separador** coloca-o numa nota nova, como faz **Em diapositivos** com a apresentação.
- **Inserir** coloca a resposta a uma pergunta no cursor, ou no lugar da seleção.
- **Copiar** copia-a.

Um <kbd>cmd-z</kbd> desfaz o que o assistente alterou. As edições funcionam na vista formatada, não no modo de código-fonte.

Se alterou o texto enquanto o assistente estava a trabalhar, o Washi não o substitui; nesse caso, copie a resposta.

## Escolher um modelo {#choose-a-model}

Definições → Assistente → **Modelo para …** aceita um nome de modelo para cada ferramenta, por exemplo `sonnet` para o Claude Code ou `llama3.2` para o Ollama. Deixe vazio para usar a predefinição da própria ferramenta.
