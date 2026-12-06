---
title: Sobre o Washi: editor de Markdown gratuito e multiplataforma
description: Porque existe o Washi, o que promete, como é feito em Rust com GPUI e o que vem a seguir. Gratuito em cinco plataformas, código aberto, sem rastreio.
nav: Sobre
h1: Sobre o Washi
lead: Um editor de Markdown que eu queria para mim, em todos os meus dispositivos, gratuito e sem registo.
---

## Porque o fiz {#why}

Usei o Typora durante anos e, no geral, estava satisfeito. Depois perguntei a mim mesmo se me dava tudo aquilo de que precisava, e a resposta foi não, duas vezes.

- Queria o mesmo editor no telemóvel, e o Typora não tem app móvel.
- Uma licença serve para três dispositivos. Para acrescentar um novo, é preciso abdicar de um deles. E, afinal, porque haveria um editor de texto de custar dinheiro?

Há outros editores, claro. O Obsidian é bom, mas a sincronização e a publicação são [serviços pagos](/obsidian-alternative/). Parece que, a esta altura, toda a gente já escreveu o seu próprio editor, mas os que experimentei ou eram pagos ou faltava-lhes algo que uso todos os dias.

Por isso escrevi o Washi. Hoje é o editor em que escrevo todos os dias.

## O que o Washi promete {#promises}

- **Gratuito, em todas as plataformas.** Mac, Windows, Linux, iPhone e iPad, e Android. Sem período de avaliação, sem versão paga, sem chaves de licença. Não se vai tornar um produto comercial.
- **As suas notas são ficheiros simples.** Cada nota é um ficheiro `.md` numa pasta escolhida por si. Qualquer outro editor os abre, hoje e daqui a vinte anos.
- **Sem conta, sem rastreio.** Sem telemetria, sem estatísticas, sem anúncios. A app só acede à rede quando lhe pede: para sincronizar com o Git, mostrar uma imagem da web para a qual uma nota aponta ou transferir o Pandoc.
- **Sem atualizações automáticas.** As novas versões chegam da loja, do Homebrew ou do GitHub quando decidir instalá-las.
- **Código aberto.** O código está no [GitHub](https://github.com/alexrett/washi). Se não confia numa compilação, compile-a você mesmo.

## O que sabe fazer {#features}

- Markdown que parece o texto final enquanto escreve: tabelas, listas de tarefas, código realçado, notas de rodapé, ligações entre notas. Uma tecla muda para o código-fonte.
- Fórmulas em LaTeX e diagramas Mermaid desenhados diretamente na nota.
- Exportação para PDF, Word, HTML, EPUB e LaTeX.
- O corretor ortográfico do seu próprio sistema, nas suas línguas.
- Diapositivos simples escritos em Markdown, ao estilo do [Marp](https://marp.app/).
- Um assistente que usa a ferramenta de IA que já tem, como o Claude Code, o Codex, o Gemini CLI ou o Ollama, diretamente na app para computador. O Washi não tem um serviço de IA próprio.
- Poucas distrações: quase tudo tem um atalho de teclado, há o modo foco e o modo máquina de escrever, e o tamanho do texto muda com uma tecla.
- Temas claro e escuro, e temas próprios.
- Nada para guardar à mão. Comece a escrever e a nota já fica guardada na app até lhe dar um lugar no disco, como faz o Sublime Text.
- Três formas de ter as suas notas em vários dispositivos:
  - enviar uma nota através de qualquer app do seu dispositivo;
  - manter a pasta no iCloud Drive, Dropbox, OneDrive ou qualquer outro serviço de sincronização de pastas;
  - sincronizar com o Git. O Git está integrado nas apps para telemóvel e tablet. No computador, o Washi usa o Git que já tem, com um assistente na app.
- Em curso: um esquema para o iPhone Duo dobrável.

Tudo está descrito passo a passo no [guia de utilização](/docs/).

## Como é feito {#how}

O Washi é escrito em Rust e desenha a sua própria interface com o [GPUI](https://www.gpui.rs/), a framework por detrás do editor [Zed](https://zed.dev/). Não há nenhuma página web lá dentro: arranca depressa e mantém-se leve.

Um único código serve as cinco plataformas. O GPUI funciona no Mac, Windows e Linux; para o iPhone, o iPad e o Android, o Washi traz as suas próprias adaptações. A interface está traduzida em 34 línguas, e este site também.

A primeira linha foi escrita a 29 de novembro de 2026, e a versão 1.0 saiu no mesmo dia. Na primeira semana, o Washi teve 14 versões. A maior parte do código foi escrita em conjunto com um assistente de programação com IA: qualquer programador que se preze tem de escrever um editor de texto um dia, e este é o meu.

Cada versão é compilada para as cinco plataformas nas máquinas de compilação gratuitas do GitHub. Isso demora, por isso as versões vão sair a cada duas a quatro semanas.

## O que vem a seguir {#next}

- Apps mais pequenas: as compilações ainda levam muita informação de depuração.
- Abrir ficheiros grandes mais depressa.
- Afinações em todas as plataformas. A maior parte dos meus testes é no Mac e no iPhone; Windows, Linux e Android funcionam, mas precisam de mais atenção.
- Uma sensação geral melhor, nos pequenos detalhes.
- Mais testes automáticos em todas as plataformas.

## Agradecimentos {#thanks}

O Washi não existiria sem a equipa e a comunidade do Zed e o seu GPUI. Também assenta no [Typst](https://typst.app/) para PDF e diapositivos, no RaTeX para fórmulas, no merman para Mermaid, no cosmic-text para texto, no syntect e no tree-sitter para realce de código, na libgit2 para o Git nos telemóveis, no [Pandoc](https://pandoc.org/) para EPUB e LaTeX, e em muitos outros projetos de código aberto.

## Participe {#join}

Se esta forma de fazer as coisas lhe diz algo, seja bem-vindo. Use o Washi, [comunique problemas e ideias](https://github.com/alexrett/washi/issues) e envie alterações no [GitHub](https://github.com/alexrett/washi). Escrever devia ser confortável, em qualquer dispositivo, e gratuito.
