---
title: Sobre o Washi: editor de Markdown grátis em todo aparelho
description: Por que o Washi existe, o que ele promete, como é feito em Rust com GPUI e o que vem por aí. Grátis em cinco plataformas, código aberto, sem rastreamento.
nav: Sobre
h1: Sobre o Washi
lead: Um editor de Markdown que eu queria para mim, em todos os meus aparelhos, grátis e sem cadastro.
---

## Por que eu fiz {#why}

Usei o Typora durante anos e, no geral, estava satisfeito. Até que me perguntei se ele me dava tudo de que eu precisava, e a resposta foi não, duas vezes.

- Eu queria o mesmo editor no celular, e o Typora não tem app para celular.
- Uma licença vale para três aparelhos. Para adicionar um novo, é preciso abrir mão de um deles. E por que um editor de texto deveria custar dinheiro, afinal?

Existem outros editores, claro. O Obsidian é um bom editor, mas a sincronização e a publicação são [serviços pagos](/obsidian-alternative/). Parece que a essa altura todo mundo já escreveu o próprio editor, mas os que eu testei ou eram pagos ou não tinham algo que eu uso todo dia.

Então escrevi o Washi. Hoje é nele que escrevo todos os dias.

## O que o Washi promete {#promises}

- **Grátis, em todas as plataformas.** Mac, Windows, Linux, iPhone e iPad, e Android. Sem período de teste, sem plano pago, sem chave de licença. Ele não vai virar um produto comercial.
- **Suas notas são arquivos comuns.** Cada nota é um arquivo `.md` em uma pasta que você escolhe. Qualquer outro editor abre esses arquivos, hoje e daqui a vinte anos.
- **Sem conta, sem rastreamento.** Sem telemetria, sem análises, sem anúncios. O app só acessa a rede quando você pede: para sincronizar com o Git, mostrar uma imagem da web para a qual uma nota aponta ou baixar o Pandoc.
- **Sem atualizações automáticas.** Novas versões vêm da loja, do Homebrew ou do GitHub quando você decide instalá-las.
- **Código aberto.** O código está no [GitHub](https://github.com/alexrett/washi). Se você não confia em uma compilação, compile você mesmo.

## O que ele faz {#features}

- Markdown que já parece o texto pronto enquanto você digita: tabelas, listas de tarefas, código com destaque, notas de rodapé, links entre notas. Uma tecla alterna para o código-fonte.
- Fórmulas em LaTeX e diagramas Mermaid desenhados direto na nota.
- Exportação para PDF, Word, HTML, EPUB e LaTeX.
- O corretor ortográfico do seu próprio sistema, nos seus idiomas.
- Slides simples escritos em Markdown, no estilo do [Marp](https://marp.app/).
- Um assistente que usa a ferramenta de IA que você já tem, como Claude Code, Codex, Gemini CLI ou Ollama, direto no app para computador. O Washi não tem um serviço de IA próprio.
- Pouca distração: quase tudo tem atalho de teclado, há o Modo Foco e o Modo Máquina de Escrever, e o tamanho do texto muda com uma tecla.
- Temas claro e escuro, e temas próprios.
- Nada para salvar manualmente. Comece a digitar e a nota já fica guardada no app até você dar a ela um lugar no disco, como faz o Sublime Text.
- Três jeitos de ter suas notas em vários aparelhos:
  - enviar uma nota por qualquer app do seu aparelho;
  - manter a pasta no iCloud Drive, Dropbox, OneDrive ou qualquer outro serviço de sincronização de pastas;
  - sincronizar com o Git. O Git vem embutido nos apps para celular e tablet. No computador, o Washi usa o Git que você já tem, com um assistente no app.
- Em andamento: um layout para o iPhone Duo dobrável.

Tudo está descrito passo a passo no [guia do usuário](/docs/).

## Como ele é feito {#how}

O Washi é escrito em Rust e desenha a própria interface com o [GPUI](https://www.gpui.rs/), o framework por trás do editor [Zed](https://zed.dev/). Não há nenhuma página web dentro dele: ele abre rápido e continua leve.

Um só código atende as cinco plataformas. O GPUI roda no Mac, Windows e Linux; para iPhone, iPad e Android, o Washi traz versões próprias dele. A interface está traduzida para 34 idiomas, e este site também.

A primeira linha foi escrita em 29 de novembro de 2026, e a versão 1.0 saiu no mesmo dia. Na primeira semana, o Washi teve 14 versões. A maior parte do código foi escrita junto com um assistente de programação com IA: todo desenvolvedor que se preze precisa escrever um editor de texto um dia, e este é o meu.

Cada versão é compilada para as cinco plataformas nas máquinas de build gratuitas do GitHub. Isso leva tempo, então as versões vão sair a cada duas a quatro semanas.

## O que vem por aí {#next}

- Apps menores: as compilações ainda carregam muita informação de depuração.
- Abrir arquivos grandes mais rápido.
- Acabamento em todas as plataformas. A maior parte dos meus testes é no Mac e no iPhone; Windows, Linux e Android funcionam, mas precisam de mais atenção.
- Uma sensação de uso melhor, nos pequenos detalhes.
- Mais testes automatizados em todas as plataformas.

## Agradecimentos {#thanks}

O Washi não existiria sem a equipe e a comunidade do Zed e o GPUI deles. Ele também se apoia no [Typst](https://typst.app/) para PDF e slides, RaTeX para fórmulas, merman para Mermaid, cosmic-text para texto, syntect e tree-sitter para destaque de código, libgit2 para o Git no celular, [Pandoc](https://pandoc.org/) para EPUB e LaTeX, e muitos outros projetos de código aberto.

## Participe {#join}

Se esse jeito de fazer as coisas combina com você, seja bem-vindo. Use o Washi, [relate problemas e ideias](https://github.com/alexrett/washi/issues) e envie mudanças pelo [GitHub](https://github.com/alexrett/washi). Escrever deveria ser confortável, em qualquer aparelho, e grátis.
