---
title: Primeiros passos: instalar, abrir, escrever e guardar
description: Instale o Washi no Mac, Windows ou Linux, abra uma pasta de notas Markdown, escreva a primeira nota e conheça o guardar, os separadores e a Abertura rápida.
nav: Primeiros passos
h1: Primeiros passos
lead: Instale o Washi, abra uma pasta de notas e escreva a primeira em poucos minutos.
---

## Instalar {#install}

| Sistema | Como |
|---|---|
| macOS 13 ou posterior | Transfira o DMG ou execute `brew install --cask alexrett/tap/washi`. Consulte [Washi para Mac](/mac/). |
| Windows 10 ou posterior, 64 bits | Instale-o a partir da [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), execute o instalador ou o `washi.exe` portátil. Consulte [Washi para Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 ou posterior) | Instale o pacote `.deb` ou `.rpm`, ou extraia o arquivo. Consulte [Washi para Linux](/linux/). |
| iPhone e iPad, iOS 17 ou posterior | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 ou posterior | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

O Washi é gratuito em todas as plataformas. Não tem conta, nem anúncios, nem rastreio.

## Abrir as suas notas {#open-your-notes}

O Washi trabalha com ficheiros que já estão no seu disco. Não há nenhuma biblioteca para onde importar.

- **Uma pasta.** Ficheiro → Abrir pasta (<kbd>cmd-shift-o</kbd>) mostra a pasta na barra lateral. Clique numa nota para a abrir.
- **Um único ficheiro.** Ficheiro → Abrir (<kbd>cmd-o</kbd>), ou arraste um ficheiro para a janela.
- **Um ficheiro ou pasta recente.** Ficheiro → Abrir recente.
- **A partir de um terminal no Mac.** `open -a Washi notes.md folder/` abre os ficheiros em separadores e a pasta na barra lateral.

Para que o Washi abra os ficheiros `.md` com um duplo clique, clique em **Tornar predefinida** na barra que pergunta “Abrir ficheiros Markdown no Washi por omissão?”, ou use Definições → Ficheiros → Ficheiros Markdown. **Agora não** oculta a barra de vez; o botão nas Definições continua disponível.

## Escrever {#write}

Prima <kbd>cmd-n</kbd> para abrir um novo separador e comece a escrever. O Markdown transforma-se em formatação enquanto escreve:

```markdown
# Lista de compras

- [ ] Pão
- [x] Leite **fresco**
```

Aqui, `# ` torna-se um título, `- [ ] ` uma caixa de verificação e `**fresco**` texto a negrito. O ficheiro mantém o Markdown, por isso qualquer outro editor o consegue ler. Consulte [Escrever em Markdown](/docs/writing/) para saber tudo o que pode escrever.

## Guardar {#save}

- <kbd>cmd-s</kbd> guarda. Da primeira vez, o Washi pede um nome e uma pasta.
- <kbd>cmd-shift-s</kbd> guarda uma cópia com outro nome.
- A barra de estado indica **editado** enquanto uma nota tem alterações por guardar e **guardado** quando está no disco.

Não perde texto por guardar ao sair. Os separadores não guardados são mantidos e voltam a aparecer no arranque seguinte, mesmo depois de uma falha.

Ao guardar, o Washi reescreve apenas as partes que alterou. Os blocos que não editou ficam exatamente como estavam, byte a byte, por isso um ficheiro escrito noutro editor mantém o seu estilo.

Se uma nota mudar no disco enquanto tem edições por guardar no Washi, uma barra pergunta que versão manter: **Carregar do disco** ou **Manter a minha versão**.

## Encontrar uma nota {#find-a-note}

- **Abertura rápida** (<kbd>cmd-p</kbd>): escreva parte do nome de uma nota e prima <kbd>enter</kbd>.
- **Procurar na pasta** (<kbd>cmd-shift-f</kbd>): procura texto em todas as notas da pasta aberta na barra lateral.
- **Procurar na nota** (<kbd>cmd-f</kbd>): realça todas as ocorrências enquanto escreve.

## Separadores {#tabs}

- Cada nota abre no seu próprio separador. <kbd>cmd-w</kbd> fecha-o.
- <kbd>ctrl-tab</kbd> e <kbd>ctrl-shift-tab</kbd>, ou <kbd>cmd-shift-]</kbd> e <kbd>cmd-shift-[</kbd>, alternam entre separadores.
- Clique com o botão direito num separador, ou use o menu Janela, para fechar os outros separadores, os separadores à direita ou à esquerda, ou todos.

## A seguir {#next}

- [Atalhos de teclado](/docs/shortcuts/)
- [Definições](/docs/settings/)
- [Perguntas e respostas](/docs/faq/)
