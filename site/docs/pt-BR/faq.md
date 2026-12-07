---
title: Perguntas e respostas sobre o Washi: soluções rápidas
description: Respostas rápidas sobre o Washi: sair dos modos máquina de escrever e foco, trazer a barra lateral de volta, ver o Markdown puro, sincronizar, exportar e mais.
nav: Perguntas e respostas
h1: Perguntas e respostas
lead: Respostas curtas para as dúvidas mais comuns. Os atalhos aparecem para o seu sistema.
faq: true
---

## Algo sumiu {#something-disappeared}

### As abas, a barra lateral e a barra de status sumiram. Como trago tudo de volta? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Você está no modo máquina de escrever. Pressione <kbd>escape</kbd> ou <kbd>f9</kbd> para sair dele, ou clique no botão discreto no canto superior direito da janela. Veja [Modo máquina de escrever](/docs/views/#typewriter-mode).

### Tudo, menos um parágrafo, está apagado. Como desfaço isso? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Esse é o modo foco. Pressione <kbd>f8</kbd> ou escolha Visualizar → Modo Foco.

### A barra lateral sumiu. Como mostro de novo? {#the-sidebar-is-gone-how-do-i-show-it-again}

Pressione <kbd>cmd-\</kbd> ou escolha Visualizar → Mostrar ou Ocultar Barra Lateral. Se as abas também sumiram, pressione <kbd>escape</kbd> primeiro.

### Vejo `#`, `**` e `|` em vez da formatação. Como volto? {#i-see-and-instead-of-formatting-how-do-i-go-back}

A nota está no modo de código-fonte. Pressione <kbd>cmd-/</kbd> para vê-la formatada de novo. Arquivos que não são Markdown, como `.txt`, `.json` ou `.html`, sempre abrem como código-fonte.

### O texto de repente ficou muito grande ou muito pequeno. {#the-text-suddenly-got-very-big-or-very-small}

Pressione <kbd>cmd-0</kbd> para voltar ao tamanho real. Para mudar o tamanho de vez, use Ajustes → Tamanho do Texto.

### O painel do assistente está atrapalhando. {#the-assistant-panel-is-in-the-way}

Pressione <kbd>cmd-shift-a</kbd> para ocultá-lo.

## Escrita {#writing}

### Digitei `**` ou `#` e quero manter como texto, não como formatação. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Pressione <kbd>cmd-z</kbd> logo depois que virar formatação: um único desfazer traz de volta exatamente o que você digitou.

### Como saio de um bloco de código? {#how-do-i-get-out-of-a-code-block}

Pressione <kbd>enter</kbd> na última linha vazia do bloco, ou a seta para baixo no final da nota.

### Como saio de uma tabela? {#how-do-i-get-out-of-a-table}

Pressione <kbd>cmd-enter</kbd>. O cursor vai para a linha depois da tabela.

### Como encerro uma lista? {#how-do-i-end-a-list}

Pressione <kbd>enter</kbd> em um item vazio.

### Como faço uma quebra de linha sem criar um novo parágrafo? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Pressione <kbd>shift-enter</kbd>.

### Como transformo um título de volta em texto normal? {#how-do-i-turn-a-heading-back-into-normal-text}

Pressione <kbd>cmd-alt-0</kbd> ou escolha Formatar → Parágrafo.

### Os travessões e as aspas mudam enquanto digito. Como paro isso? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Desative Ajustes → **Pontuação inteligente**. Para manter o recurso, mas trocar as aspas, use Ajustes → **Aspas**. Logo depois de uma troca, <kbd>cmd-z</kbd> a desfaz só naquele lugar.

### Quando digito um parêntese, aparece um segundo. Como paro isso? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Desative Ajustes → **Fechar parênteses e aspas**.

### `H~2~O` aparece tachado ou como texto simples. Como obtenho o subscrito? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Ative Ajustes → **Subscrito ~x~**. Ele vem desativado porque o GitHub lê um único `~` como tachado.

### Como colo sem formatação? {#how-do-i-paste-without-formatting}

Pressione <kbd>cmd-shift-v</kbd>.

### Há palavras sublinhadas em vermelho. Como desativo a verificação ortográfica? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Desative Ajustes → **Verificar ortografia**. Para aceitar uma palavra, clique nela com o botão direito e escolha **Memorizar Ortografia**.

### A verificação ortográfica não funciona no Linux. {#spell-checking-doesnt-work-on-linux}

O Washi usa os dicionários do Hunspell do sistema. Instale os dos seus idiomas, por exemplo `sudo apt install hunspell-en-us hunspell-ru`, e reinicie o Washi.

## Arquivos {#files}

### Onde minhas notas são salvas? {#where-are-my-notes-saved}

Onde você as salvar: o Washi trabalha com arquivos `.md` comuns, nas suas próprias pastas. Uma nota nova pede um lugar na primeira vez que você pressiona <kbd>cmd-s</kbd>. As notas nunca ficam em um banco de dados oculto.

### Encerrei o app sem salvar. Perdi meu texto? {#i-quit-without-saving-is-my-text-lost}

Não. As abas não salvas são guardadas e voltam na próxima vez que o Washi abrir, mesmo depois de uma falha.

### Uma nota mudou no disco enquanto estava aberta. E agora? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Se você não tem edições não salvas, o Washi carrega a nova versão sozinho. Se tem, uma barra pede que você escolha: **Carregar do disco** fica com o arquivo do disco, **Manter minha versão** mantém as suas edições.

### Como faço o Washi abrir arquivos Markdown com clique duplo? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Clique em **Tornar padrão** na barra que oferece isso, ou vá para Ajustes → Arquivos → Arquivos Markdown.

### Para onde vão as imagens que solto em uma nota? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Para uma pasta `assets` ao lado da nota, com um link na nota. A nota e as imagens dela ficam juntas.

### Como encontro uma nota quando não lembro onde ela está? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Abra a pasta dela na barra lateral e pressione <kbd>cmd-p</kbd> para encontrá-la pelo nome, ou <kbd>cmd-shift-f</kbd> para buscar no texto de todas as notas.

### Onde ficam guardados os ajustes e os atalhos? {#where-are-the-settings-and-shortcuts-stored}

Na pasta de dados: `~/Library/Application Support/dev.malikov.washi` no Mac, `%APPDATA%\dev.malikov.washi` no Windows e `~/.local/share/dev.malikov.washi` no Linux. Veja [Pasta de dados](/docs/settings/#data-folder).

### Como redefino todos os ajustes? {#how-do-i-reset-all-settings}

Encerre o Washi, apague o `settings.json` da pasta de dados e abra o Washi de novo. Para redefinir só os atalhos, use **Redefinir Tudo** na página Atalhos dos Ajustes.

## Atalhos {#shortcuts}

### Como altero um atalho? {#how-do-i-change-a-shortcut}

Ajustes → Atalhos, encontre o comando, clique em **Alterar** e pressione as novas teclas. Veja [Alterar um atalho](/docs/shortcuts/#change-a-shortcut).

### Um atalho não funciona. {#a-shortcut-doesnt-work}

Outro app pode estar capturando o atalho antes, ou um comando do Washi pode usar as mesmas teclas: Ajustes → Atalhos mostra “Também usado por” nesses casos. Os atalhos de formatação não funcionam no modo de código-fonte; pressione <kbd>cmd-/</kbd> para sair dele.

### F8 e F9 não funcionam no meu teclado. {#f8-and-f9-dont-work-on-my-keyboard}

Em muitos notebooks, as teclas F controlam o brilho e o volume. Segure Fn enquanto as pressiona, ou atribua outras teclas aos comandos em Ajustes → Atalhos: Modo Máquina de Escrever e Modo Foco. Para sair do modo máquina de escrever, <kbd>escape</kbd> também funciona.

## Sincronização e Git {#sync-and-git}

### Como uso as mesmas notas no computador e no celular? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Guarde-as em um repositório Git e use a [sincronização com Git](/docs/git/), ou, entre aparelhos Apple, no iCloud Drive.

### “O Git não está instalado”. O que eu faço? {#git-isnt-installed-what-do-i-do}

Instale o Git: no Mac, execute `xcode-select --install` no Terminal; no Windows, instale o Git for Windows; no Linux, instale o pacote `git`.

### “O Git não conseguiu se autenticar no remoto”. O que eu faço? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

O Git deste computador ainda não tem acesso ao repositório. Faça login uma vez em um terminal, por exemplo com `gh auth login` e `gh auth setup-git`, ou configure uma chave SSH. Veja [Autenticação](/docs/git/#signing-in).

### O Pull parou com conflitos. {#pull-stopped-with-conflicts}

Abra as notas marcadas com `!`, mantenha o texto que você quer entre as linhas `<<<<<<<` e `>>>>>>>`, apague as linhas de marcação, salve e clique em **Continuar**. **Abortar** cancela o pull.

### Meu celular criou um arquivo chamado “(conflict …)”. {#my-phone-made-a-file-called-conflict}

A nota mudou em dois aparelhos antes de eles sincronizarem. A sua versão ficou no lugar e a outra foi salva ao lado. Compare as duas, mantenha o que quiser e apague a cópia.

## Exportação e slides {#export-and-slides}

### A exportação para EPUB pede para baixar algo. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument e RTF precisam do Pandoc, um conversor gratuito de cerca de 40 MB. O Washi o baixa uma vez e o guarda. PDF, Word e HTML não precisam dele.

### Como imprimo? {#how-do-i-print}

Arquivo → Imprimir. No Windows e no Linux, a nota abre como PDF no visualizador do sistema, e você imprime por lá.

### Como transformo uma nota em slides? {#how-do-i-turn-a-note-into-slides}

Visualizar → Reproduzir apresentação (<kbd>cmd-alt-p</kbd>). As linhas com `---` separam os slides; sem elas, cada título `#` e `##` começa um. Veja [Slides](/docs/slides/).

### Como vejo minhas notas do apresentador durante a apresentação? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Pressione <kbd>n</kbd>. As notas do apresentador são comentários HTML em um slide: `<!-- like this -->`.

## Assistente {#assistant}

### O assistente diz que nenhum assistente foi encontrado. {#the-assistant-says-no-assistant-was-found}

Instale e faça login em um destes: Claude Code, Codex, Gemini CLI ou Ollama, e reabra o Washi. Veja [Assistente](/docs/assistant/).

### O Washi envia minhas notas para algum lugar? {#does-washi-send-my-notes-anywhere}

Só se você usar o assistente, e mesmo assim só para a ferramenta de IA que você escolheu, na sua própria conta. Com o Ollama, nada sai do computador. O próprio Washi não tem servidores, contas nem rastreamento.

### O botão Substituir do assistente não funciona. {#the-assistants-replace-button-doesnt-work}

O texto mudou enquanto o assistente trabalhava, ou a nota está no modo de código-fonte. Pressione <kbd>cmd-/</kbd> para sair do modo de código-fonte, ou copie a resposta e cole você mesmo.
