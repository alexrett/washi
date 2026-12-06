---
title: Sincronizar notas com Git no Washi: computador e telemóvel
description: Configure o Git no Washi: commit, pull, push e sincronização na barra lateral no Mac, Windows e Linux, e por HTTPS ou SSH no iPhone, iPad e Android.
nav: Git e sincronização
h1: Git e sincronização
lead: Guarde as notas num repositório Git e terá as mesmas notas em todos os computadores e telemóveis, com todo o histórico preservado.
---

O Washi não tem uma nuvem própria. Para ter as mesmas notas em todo o lado, guarde-as num repositório Git, por exemplo um repositório privado no GitHub, no GitLab ou no seu próprio servidor. No iPhone e no iPad, a alternativa é o iCloud Drive.

## No computador {#on-the-computer}

### O que é preciso {#what-you-need}

O Washi executa o comando `git` instalado no computador, por isso aplicam-se as suas próprias definições do Git, chaves SSH e palavras-passe guardadas.

| Sistema | Instalar o Git |
|---|---|
| macOS | Execute `xcode-select --install` no Terminal, ou `brew install git` |
| Windows | Instale o [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` ou o pacote da sua distribuição |

### Configurar um repositório {#set-up-a-repository}

Se as suas notas já estiverem num repositório, avance para o passo 3.

1. Crie um repositório privado vazio, por exemplo no GitHub: **New repository**, chame-lhe `notes` e escolha **Private**.
2. Clone-o num terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. No Washi, use Ficheiro → Abrir pasta (<kbd>cmd-shift-o</kbd>) e escolha a pasta.

Na parte inferior do separador **Ficheiros** da barra lateral aparece agora o painel do Git: o ramo, o número de ficheiros alterados, uma caixa para a mensagem do commit e quatro botões.

Notas que ainda não estão num repositório podem passar a estar com `git init` na respetiva pasta, seguido de `git remote add origin <address>`.

### O painel do Git {#the-git-panel}

| Botão | O que faz | Equivale a |
|---|---|---|
| Commit | Guarda no histórico todas as alterações da pasta. | `git add -A` e `git commit` |
| Pull | Traz os commits do servidor, mantendo as alterações por fazer commit. | `git pull --rebase --autostash` |
| Push | Envia os seus commits para o servidor. | `git push` |
| Sincronizar | Commit, depois Pull, depois Push, parando no primeiro problema. | os três |

- **A mensagem do commit** é opcional. Sem ela, o Washi escreve uma a partir dos nomes dos ficheiros, como “Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> na caixa da mensagem faz o commit.
- **Sem um remoto**, Sincronizar apenas faz o commit.
- **Um ramo que nunca foi enviado** vai para `origin` (ou para o único remoto) e passa a segui-lo, tal como faria `git push -u origin <branch>`.

Na maior parte das vezes, **Sincronizar** é o único botão de que precisa: escreva, prima Sincronizar, e o outro computador recebe as notas na sincronização seguinte.

### Letras dos ficheiros na barra lateral {#file-letters-in-the-sidebar}

| Letra | Significado |
|---|---|
| M | Modificado desde o último commit |
| A | Adicionado ao próximo commit |
| U | Novo, ainda não está no Git |
| R | Mudou de nome |
| D | Eliminado |
| ! | Em conflito |

Uma pasta com alterações lá dentro também fica marcada.

### Conflitos {#conflicts}

Quando as mesmas linhas foram alteradas em dois computadores, o Pull ou a sincronização param e avisam, por exemplo “Rebase interrompido: conflitos em 1 ficheiros. Resolva-os e clique em Continuar.” Os ficheiros em conflito ficam marcados com `!`.

1. Abra cada nota marcada. O Git colocou nela as duas versões, entre linhas de marcação:
  ```text
  <<<<<<< HEAD
  O texto do servidor
  =======
  O seu texto
  >>>>>>> O seu commit
  ```
2. Edite a nota para manter o que pretende, apague as linhas de marcação e guarde.
3. Prima **Continuar**.

**Abortar** desiste e repõe tudo como estava antes do Pull.

### Iniciar sessão {#signing-in}

Se o Washi indicar “O Git não conseguiu iniciar sessão no remoto.”, o Git deste computador ainda não tem acesso ao repositório. Configure-o uma vez num terminal; depois, o Washi usa o mesmo início de sessão. Qualquer uma destas opções funciona:

- **GitHub CLI:** `gh auth login` e depois `gh auth setup-git`.
- **SSH:** crie uma chave com `ssh-keygen -t ed25519`, adicione a chave pública à sua conta (no GitHub: Settings → SSH and GPG keys) e clone com o endereço `git@github.com:you/notes.git`.
- **Um gestor de credenciais:** o Git for Windows e a Porta-chaves do Mac memorizam a palavra-passe ou o token depois do primeiro `git pull` num terminal.

## No iPhone, iPad e Android {#on-iphone-ipad-and-android}

As apps móveis não precisam do Git instalado: a sincronização está integrada.

### Iniciar sessão com o GitHub {#sign-in-with-github}

1. Abra Definições → **Guardar notas** → **Repositório Git**.
2. Toque em **Iniciar sessão com o GitHub** e depois em **Copiar código e abrir o GitHub**.
3. Cole o código na página do GitHub e autorize o acesso. O Washi aguarda e continua sozinho.
4. Escolha um repositório para as notas, ou toque em **Novo repositório** para criar um; pode ser privado.

O Washi clona o repositório para uma pasta do dispositivo e guarda lá as suas notas.

### Qualquer outro servidor Git {#any-other-git-server}

Escolha **Outro servidor** ou **Configurar manualmente** e preencha:

- **Endereço**: `https://…/notes.git` ou `git@…:you/notes.git`.
- **Ramo**: deixe vazio para usar o ramo predefinido do repositório.
- Para um endereço HTTPS, **Nome de utilizador** e um **Token de acesso**: um token de acesso pessoal com acesso de leitura e escrita ao repositório. O token fica guardado na Porta-chaves no iPhone e no iPad, e encriptado no Android.
- Para um endereço SSH, uma **Chave SSH**: toque em **Criar chave**, depois em **Copiar chave pública**, e adicione-a ao servidor. No GitHub, isso faz-se em Settings → SSH and GPG keys, ou nas deploy keys do repositório, com acesso de escrita. Também pode tocar em **Colar chave privada** para usar uma chave que já tenha, com a respetiva frase-passe, se tiver.
- **Nome do autor** e **E-mail do autor** para os seus commits.

Depois, toque em **Clonar e utilizar**.

### Como funciona a sincronização no telemóvel {#how-mobile-sync-works}

- Com **Sincronizar automaticamente** ativado, o Washi sincroniza quando abre e depois de sair de uma nota.
- O botão **Sincronizar** nas Definições sincroniza a qualquer momento.
- A sincronização faz commit das suas alterações, traz as do servidor e envia as suas.
- Nunca para por causa de um conflito. Quando uma nota foi alterada dos dois lados, a sua versão fica e a do servidor é guardada ao lado como `Plan (conflict 3f2a9c1).md`. Compare as duas, mantenha o que pretende e apague a cópia.
- Se a chave SSH de um servidor não for a que tinha antes, o Washi recusa-se a ligar e avisa, para o proteger de um servidor falso.

## Sem Git {#without-git}

- **iCloud Drive** (iPhone, iPad e Mac): no iOS, escolha Definições → Guardar notas → **iCloud Drive**. No Mac, abra a pasta do iCloud Drive no Washi com Ficheiro → Abrir pasta.
- **Qualquer pasta sincronizada**: as pastas do Dropbox, OneDrive, Google Drive ou Syncthing funcionam como qualquer outra pasta do computador. Abra-as com Ficheiro → Abrir pasta.
