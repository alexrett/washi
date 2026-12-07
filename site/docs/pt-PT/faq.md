---
title: Perguntas e respostas sobre o Washi: soluções rápidas
description: Respostas rápidas sobre o Washi: sair do modo máquina de escrever ou foco, recuperar a barra lateral, ver o Markdown em bruto, sincronizar e mais.
nav: Perguntas e respostas
h1: Perguntas e respostas
lead: Respostas curtas às perguntas mais frequentes. Os atalhos são apresentados para o seu sistema.
faq: true
---

## Algo desapareceu {#something-disappeared}

### Os separadores, a barra lateral e a barra de estado desapareceram. Como os recupero? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Está no modo máquina de escrever. Prima <kbd>escape</kbd> ou <kbd>f9</kbd> para sair, ou clique no botão discreto no canto superior direito da janela. Consulte [Modo máquina de escrever](/docs/views/#typewriter-mode).

### Está tudo esbatido exceto um parágrafo. Como anulo isto? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

É o modo foco. Prima <kbd>f8</kbd> ou escolha Visualização → Modo foco.

### A barra lateral desapareceu. Como a volto a mostrar? {#the-sidebar-is-gone-how-do-i-show-it-again}

Prima <kbd>cmd-\</kbd> ou escolha Visualização → Mostrar ou ocultar barra lateral. Se os separadores também tiverem desaparecido, prima primeiro <kbd>escape</kbd>.

### Vejo `#`, `**` e `|` em vez de formatação. Como volto atrás? {#i-see-and-instead-of-formatting-how-do-i-go-back}

A nota está no modo de código-fonte. Prima <kbd>cmd-/</kbd> para a voltar a ver formatada. Os ficheiros que não são Markdown, como `.txt`, `.json` ou `.html`, abrem sempre como código-fonte.

### O texto ficou de repente muito grande ou muito pequeno. {#the-text-suddenly-got-very-big-or-very-small}

Prima <kbd>cmd-0</kbd> para voltar ao tamanho real. Para alterar o tamanho de forma permanente, use Definições → Tamanho do texto.

### O painel do assistente está a atrapalhar. {#the-assistant-panel-is-in-the-way}

Prima <kbd>cmd-shift-a</kbd> para o ocultar.

## Escrita {#writing}

### Escrevi `**` ou `#` e quero mantê-lo como texto, não como formatação. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Prima <kbd>cmd-z</kbd> logo depois de se transformar em formatação: um único desfazer repõe exatamente o que escreveu.

### Como saio de um bloco de código? {#how-do-i-get-out-of-a-code-block}

Prima <kbd>enter</kbd> na última linha vazia do bloco, ou a seta para baixo no fim da nota.

### Como saio de uma tabela? {#how-do-i-get-out-of-a-table}

Prima <kbd>cmd-enter</kbd>. O cursor passa para a linha a seguir à tabela.

### Como termino uma lista? {#how-do-i-end-a-list}

Prima <kbd>enter</kbd> num item vazio.

### Como faço uma quebra de linha sem criar um novo parágrafo? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Prima <kbd>shift-enter</kbd>.

### Como volto a transformar um título em texto normal? {#how-do-i-turn-a-heading-back-into-normal-text}

Prima <kbd>cmd-alt-0</kbd> ou escolha Formatação → Parágrafo.

### Os travessões e as aspas mudam enquanto escrevo. Como evito isso? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Desative Definições → **Pontuação inteligente**. Para a manter mas mudar o tipo de aspas, use Definições → **Aspas**. Logo a seguir a uma alteração, <kbd>cmd-z</kbd> anula-a nesse sítio.

### Ao escrever um parêntese, aparece um segundo. Como evito isso? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Desative Definições → **Fechar parênteses e aspas**.

### `H~2~O` aparece rasurado ou como texto simples. Como obtenho subscrito? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Ative Definições → **Subscrito ~x~**. Começa desativado porque o GitHub interpreta um `~` simples como rasurado.

### Como colo sem formatação? {#how-do-i-paste-without-formatting}

Prima <kbd>cmd-shift-v</kbd>.

### Há palavras sublinhadas a vermelho. Como desativo a verificação ortográfica? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Desative Definições → **Verificar ortografia**. Para aceitar uma palavra, clique nela com o botão direito e escolha **Memorizar ortografia**.

### A verificação ortográfica não funciona no Linux. {#spell-checking-doesnt-work-on-linux}

O Washi usa os dicionários Hunspell do sistema. Instale os dos seus idiomas, por exemplo `sudo apt install hunspell-en-us hunspell-ru`, e reinicie o Washi.

## Ficheiros {#files}

### Onde são guardadas as minhas notas? {#where-are-my-notes-saved}

Onde as guardar: o Washi trabalha com ficheiros `.md` comuns, nas suas próprias pastas. Uma nota nova pede um local da primeira vez que prime <kbd>cmd-s</kbd>. As notas nunca ficam numa base de dados oculta.

### Saí sem guardar. Perdi o texto? {#i-quit-without-saving-is-my-text-lost}

Não. Os separadores não guardados são mantidos e voltam a aparecer da próxima vez que o Washi arrancar, mesmo depois de uma falha.

### Uma nota mudou no disco enquanto a tinha aberta. E agora? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Se não tiver edições por guardar, o Washi carrega a nova versão sozinho. Se tiver, uma barra pede-lhe que escolha: **Carregar do disco** fica com o ficheiro do disco, **Manter a minha versão** mantém as suas edições.

### Como faço para o Washi abrir os ficheiros Markdown com um duplo clique? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Clique em **Tornar predefinida** na barra que o propõe, ou vá a Definições → Ficheiros → Ficheiros Markdown.

### Para onde vão as imagens que largo numa nota? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Para uma pasta `assets` junto à nota, com uma ligação na nota. A nota e as respetivas imagens ficam juntas.

### Como encontro uma nota quando não me lembro onde está? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Abra a pasta dela na barra lateral e depois prima <kbd>cmd-p</kbd> para a encontrar pelo nome, ou <kbd>cmd-shift-f</kbd> para procurar no texto de todas as notas.

### Onde ficam guardados as definições e os atalhos? {#where-are-the-settings-and-shortcuts-stored}

Na pasta de dados: `~/Library/Application Support/dev.malikov.washi` no Mac, `%APPDATA%\dev.malikov.washi` no Windows e `~/.local/share/dev.malikov.washi` no Linux. Consulte [Pasta de dados](/docs/settings/#data-folder).

### Como reponho todas as definições? {#how-do-i-reset-all-settings}

Saia do Washi, apague `settings.json` da pasta de dados e volte a abrir o Washi. Para repor apenas os atalhos, use **Repor tudo** na página Atalhos das Definições.

## Atalhos {#shortcuts}

### Como altero um atalho? {#how-do-i-change-a-shortcut}

Definições → Atalhos, encontre o comando, clique em **Alterar** e prima as novas teclas. Consulte [Alterar um atalho](/docs/shortcuts/#change-a-shortcut).

### Um atalho não funciona. {#a-shortcut-doesnt-work}

Outra app pode estar a captá-lo primeiro, ou um comando do Washi pode usar as mesmas teclas: Definições → Atalhos mostra “Também usado por” nesses casos. Os atalhos de formatação não funcionam no modo de código-fonte; prima <kbd>cmd-/</kbd> para sair dele.

### F8 e F9 não funcionam no meu teclado. {#f8-and-f9-dont-work-on-my-keyboard}

Em muitos portáteis, as teclas F controlam o brilho e o volume. Mantenha Fn premida ao usá-las, ou atribua outras teclas aos comandos em Definições → Atalhos: Modo máquina de escrever e Modo foco. Para sair do modo máquina de escrever, também pode usar <kbd>escape</kbd>.

## Sincronização e Git {#sync-and-git}

### Como uso as mesmas notas no computador e no telemóvel? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Guarde-as num repositório Git e use a [sincronização Git](/docs/git/), ou, entre dispositivos Apple, no iCloud Drive.

### “O Git não está instalado”. O que faço? {#git-isnt-installed-what-do-i-do}

Instale o Git: no Mac, execute `xcode-select --install` no Terminal; no Windows, instale o Git for Windows; no Linux, instale o pacote `git`.

### “O Git não conseguiu iniciar sessão no remoto”. O que faço? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

O Git deste computador ainda não tem acesso ao repositório. Inicie sessão uma vez num terminal, por exemplo com `gh auth login` e `gh auth setup-git`, ou configure uma chave SSH. Consulte [Iniciar sessão](/docs/git/#signing-in).

### O Pull parou com conflitos. {#pull-stopped-with-conflicts}

Abra as notas marcadas com `!`, mantenha o texto que pretende entre as linhas `<<<<<<<` e `>>>>>>>`, apague as linhas de marcação, guarde e prima **Continuar**. **Abortar** cancela o pull.

### O meu telemóvel criou um ficheiro chamado “(conflict …)”. {#my-phone-made-a-file-called-conflict}

A nota foi alterada em dois dispositivos antes de estes sincronizarem. A sua versão ficou no lugar e a outra foi guardada ao lado. Compare-as, mantenha o que pretende e apague a cópia.

## Exportação e diapositivos {#export-and-slides}

### A exportação para EPUB pede para transferir algo. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument e RTF precisam do Pandoc, um conversor gratuito com cerca de 40 MB. O Washi transfere-o uma vez e guarda-o. PDF, Word e HTML não precisam dele.

### Como imprimo? {#how-do-i-print}

Ficheiro → Imprimir. No Windows e no Linux, a nota abre como PDF no visualizador do sistema e imprime a partir daí.

### Como transformo uma nota em diapositivos? {#how-do-i-turn-a-note-into-slides}

Visualização → Reproduzir apresentação (<kbd>cmd-alt-p</kbd>). As linhas com `---` separam os diapositivos; sem elas, cada título `#` e `##` começa um novo. Consulte [Diapositivos](/docs/slides/).

### Como vejo as minhas notas do orador durante uma apresentação? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Prima <kbd>n</kbd>. As notas do orador são comentários HTML num diapositivo: `<!-- like this -->`.

## Assistente {#assistant}

### O assistente diz que não encontrou nenhum assistente. {#the-assistant-says-no-assistant-was-found}

Instale e inicie sessão num destes: Claude Code, Codex, Gemini CLI ou Ollama, e volte a abrir o Washi. Consulte [Assistente](/docs/assistant/).

### O Washi envia as minhas notas para algum lado? {#does-washi-send-my-notes-anywhere}

Só se usar o assistente, e nesse caso apenas para a ferramenta de IA que escolheu, com a sua própria conta. Com o Ollama, nada sai do computador. O próprio Washi não tem servidores, contas nem rastreio.

### O botão Substituir do assistente não funciona. {#the-assistants-replace-button-doesnt-work}

O texto mudou enquanto o assistente estava a trabalhar, ou a nota está no modo de código-fonte. Prima <kbd>cmd-/</kbd> para sair do modo de código-fonte, ou copie a resposta e cole-a manualmente.
