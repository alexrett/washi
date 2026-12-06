---
title: Sincronize notas com Git no Washi: computador e celular
description: Configure o Git no Washi: commit, pull, push e sincronização pela barra lateral no Mac, Windows e Linux, e por HTTPS ou SSH no iPhone, iPad e Android.
nav: Git e sincronização
h1: Git e sincronização
lead: Guarde suas notas em um repositório Git e as mesmas notas aparecem em todos os computadores e celulares, com todo o histórico preservado.
---

O Washi não tem nuvem própria. Para ter as mesmas notas em todo lugar, guarde-as em um repositório Git, por exemplo um repositório privado no GitHub, no GitLab ou no seu próprio servidor. No iPhone e no iPad, a outra opção é o iCloud Drive.

## No computador {#on-the-computer}

### Do que você precisa {#what-you-need}

O Washi executa o comando `git` instalado no computador, então valem as suas próprias configurações do Git, chaves SSH e senhas salvas.

| Sistema | Instale o Git |
|---|---|
| macOS | Execute `xcode-select --install` no Terminal, ou `brew install git` |
| Windows | Instale o [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` ou o pacote da sua distribuição |

### Configure um repositório {#set-up-a-repository}

Se as suas notas já estão em um repositório, pule para o passo 3.

1. Crie um repositório privado vazio, por exemplo no GitHub: **New repository**, dê o nome `notes` e escolha **Private**.
2. Clone-o em um terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. No Washi, use Arquivo → Abrir Pasta (<kbd>cmd-shift-o</kbd>) e escolha a pasta.

A parte de baixo da aba **Arquivos** da barra lateral agora mostra o painel do Git: o branch, o número de arquivos alterados, um campo para a mensagem do commit e quatro botões.

Notas que ainda não estão em um repositório podem virar um com `git init` na pasta delas, seguido de `git remote add origin <address>`.

### O painel do Git {#the-git-panel}

| Botão | O que faz | Equivale a |
|---|---|---|
| Commit | Grava no histórico todas as alterações da pasta. | `git add -A` e `git commit` |
| Pull | Traz os commits do servidor, mantendo suas alterações sem commit. | `git pull --rebase --autostash` |
| Push | Envia seus commits para o servidor. | `git push` |
| Sincronizar | Commit, depois Pull, depois Push, parando no primeiro problema. | os três |

- **A mensagem do commit** é opcional. Sem ela, o Washi escreve uma a partir dos nomes dos arquivos, como “Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> no campo da mensagem faz o commit.
- **Sem um remoto**, Sincronizar só faz o commit.
- **Um branch que nunca recebeu push** vai para `origin` (ou para o único remoto) e passa a acompanhá-lo, como faria `git push -u origin <branch>`.

Na maior parte do tempo, **Sincronizar** é o único botão de que você precisa: escreva, clique em Sincronizar, e o outro computador recebe as notas na próxima sincronização dele.

### Letras dos arquivos na barra lateral {#file-letters-in-the-sidebar}

| Letra | Significado |
|---|---|
| M | Modificado desde o último commit |
| A | Adicionado ao próximo commit |
| U | Novo, ainda fora do Git |
| R | Renomeado |
| D | Apagado |
| ! | Em conflito |

Uma pasta com alterações dentro também é marcada.

### Conflitos {#conflicts}

Quando as mesmas linhas mudaram em dois computadores, o Pull ou a sincronização para e avisa, por exemplo: “Rebase interrompido: conflitos em 1 arquivos. Corrija-os e clique em Continuar.” Os arquivos em conflito ficam marcados com `!`.

1. Abra cada nota marcada. O Git colocou as duas versões nela, entre linhas de marcação:
  ```text
  <<<<<<< HEAD
  O texto do servidor
  =======
  O seu texto
  >>>>>>> Seu commit
  ```
2. Edite a nota para manter o que você quer, apague as linhas de marcação e salve.
3. Clique em **Continuar**.

**Abortar** desiste e devolve tudo ao estado anterior ao Pull.

### Autenticação {#signing-in}

Se o Washi disser “O Git não conseguiu se autenticar no remoto.”, o Git deste computador ainda não tem acesso ao repositório. Configure isso uma vez em um terminal; depois o Washi usa a mesma autenticação. Qualquer uma destas opções funciona:

- **GitHub CLI:** `gh auth login`, depois `gh auth setup-git`.
- **SSH:** crie uma chave com `ssh-keygen -t ed25519`, adicione a chave pública à sua conta (no GitHub: Settings → SSH and GPG keys) e clone com o endereço `git@github.com:you/notes.git`.
- **Um gerenciador de credenciais:** o Git for Windows e o Chaveiro do Mac lembram a senha ou o token depois do primeiro `git pull` em um terminal.

## No iPhone, iPad e Android {#on-iphone-ipad-and-android}

Os apps para celular não precisam do Git instalado: a sincronização já vem embutida.

### Entrar com o GitHub {#sign-in-with-github}

1. Abra Ajustes → **Onde Guardar as Notas** → **Repositório Git**.
2. Toque em **Entrar com o GitHub** e depois em **Copiar Código e Abrir o GitHub**.
3. Cole o código na página do GitHub e permita o acesso. O Washi espera e continua sozinho.
4. Escolha um repositório para as notas ou toque em **Novo Repositório** para criar um; ele pode ser privado.

O Washi clona o repositório em uma pasta no aparelho e guarda as suas notas lá.

### Qualquer outro servidor Git {#any-other-git-server}

Escolha **Outro Servidor** ou **Configurar Manualmente** e preencha:

- **Endereço**: `https://…/notes.git` ou `git@…:you/notes.git`.
- **Branch**: deixe em branco para usar o padrão do repositório.
- Para um endereço HTTPS, **Nome de Usuário** e um **Token de Acesso**: um token de acesso pessoal com permissão de leitura e escrita no repositório. O token fica guardado no Chaveiro no iPhone e no iPad, e criptografado no Android.
- Para um endereço SSH, uma **Chave SSH**: toque em **Criar Chave**, depois em **Copiar Chave Pública**, e adicione-a ao servidor. No GitHub, isso fica em Settings → SSH and GPG keys, ou nas deploy keys do repositório, com acesso de escrita. Ou toque em **Colar Chave Privada** para usar uma chave que você já tem, com a senha dela, se tiver.
- **Nome do Autor** e **E-mail do Autor** para os seus commits.

Depois toque em **Clonar e Usar**.

### Como funciona a sincronização no celular {#how-mobile-sync-works}

- Com **Sincronizar Automaticamente** ativado, o Washi sincroniza quando abre e depois que você sai de uma nota.
- O botão **Sincronizar** nos Ajustes sincroniza a qualquer momento.
- A sincronização faz o commit das suas alterações, traz as do servidor e envia as suas.
- Ela nunca para em um conflito. Quando uma nota mudou dos dois lados, a sua versão fica e a do servidor é salva ao lado, como `Plan (conflict 3f2a9c1).md`. Compare as duas, mantenha o que quiser e apague a cópia.
- Se a chave SSH de um servidor não for a mesma de antes, o Washi se recusa a conectar e avisa, para proteger você de um servidor falso.

## Sem Git {#without-git}

- **iCloud Drive** (iPhone, iPad e Mac): no iOS, escolha Ajustes → Onde Guardar as Notas → **iCloud Drive**. No Mac, abra a pasta do iCloud Drive no Washi com Arquivo → Abrir Pasta.
- **Qualquer pasta sincronizada**: pastas do Dropbox, OneDrive, Google Drive ou Syncthing funcionam como qualquer outra pasta do computador. Abra-as com Arquivo → Abrir Pasta.
