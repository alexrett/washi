---
title: Primeiros passos no Washi: instalar, abrir, escrever, salvar
description: Instale o Washi no Mac, Windows ou Linux, abra uma pasta de notas Markdown, escreva a primeira nota e veja como salvar, usar abas e a Abertura Rápida.
nav: Primeiros passos
h1: Primeiros passos
lead: Instale o Washi, abra uma pasta de notas e escreva a primeira em poucos minutos.
---

## Instalação {#install}

| Sistema | Como |
|---|---|
| macOS 13 ou posterior | Baixe o DMG ou execute `brew install --cask alexrett/tap/washi`. Veja [Washi para Mac](/mac/). |
| Windows 10 ou posterior, 64 bits | Instale pela [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), execute o instalador ou o `washi.exe` portátil. Veja [Washi para Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 ou posterior) | Instale o pacote `.deb` ou `.rpm`, ou descompacte o arquivo compactado. Veja [Washi para Linux](/linux/). |
| iPhone e iPad, iOS 17 ou posterior | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 ou posterior | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

O Washi é grátis em todas as plataformas. Não tem conta, nem anúncios, nem rastreamento.

## Abra suas notas {#open-your-notes}

O Washi trabalha com os arquivos que já estão no seu disco. Não há biblioteca para onde importar nada.

- **Uma pasta.** Arquivo → Abrir Pasta (<kbd>cmd-shift-o</kbd>) mostra a pasta na barra lateral. Clique em uma nota para abri-la.
- **Um único arquivo.** Arquivo → Abrir (<kbd>cmd-o</kbd>), ou arraste um arquivo para a janela.
- **Um arquivo ou pasta recente.** Arquivo → Abrir Recente.
- **Pelo Terminal no Mac.** `open -a Washi notes.md folder/` abre os arquivos em abas e a pasta na barra lateral.

Para que o Washi abra arquivos `.md` com clique duplo, clique em **Tornar padrão** na barra que pergunta “Abrir arquivos Markdown no Washi por padrão?”, ou use Ajustes → Arquivos → Arquivos Markdown. **Agora não** oculta a barra para sempre; o botão nos Ajustes continua lá.

## Escreva {#write}

Pressione <kbd>cmd-n</kbd> para abrir uma nova aba e comece a digitar. O Markdown vira formatação enquanto você digita:

```markdown
# Lista de compras

- [ ] Pão
- [x] Leite **fresco**
```

Aqui `# ` vira um título, `- [ ] ` uma caixa de seleção e `**fresco**` texto em negrito. O arquivo guarda o Markdown, então qualquer outro editor consegue lê-lo. Veja [Escrevendo em Markdown](/docs/writing/) para tudo o que você pode digitar.

## Salve {#save}

- <kbd>cmd-s</kbd> salva. Na primeira vez, o Washi pede um nome e uma pasta.
- <kbd>cmd-shift-s</kbd> salva uma cópia com outro nome.
- A barra de status mostra **editado** enquanto a nota tem alterações não salvas e **salvo** quando ela está no disco.

Você não perde texto não salvo ao encerrar o app. As abas não salvas são guardadas e voltam na próxima abertura, mesmo depois de uma falha.

Ao salvar, o Washi grava de volta só as partes que você alterou. Os blocos que você não editou ficam exatamente como estavam, byte por byte, então um arquivo escrito em outro editor mantém seu estilo.

Se uma nota mudar no disco enquanto tem edições não salvas no Washi, uma barra pergunta qual versão manter: **Carregar do disco** ou **Manter minha versão**.

## Encontre uma nota {#find-a-note}

- **Abertura Rápida** (<kbd>cmd-p</kbd>): digite parte do nome de uma nota e pressione <kbd>enter</kbd>.
- **Buscar na pasta** (<kbd>cmd-shift-f</kbd>): encontra texto em todas as notas da pasta na barra lateral.
- **Buscar na nota** (<kbd>cmd-f</kbd>): realça cada ocorrência enquanto você digita.

## Abas {#tabs}

- Cada nota abre em sua própria aba. <kbd>cmd-w</kbd> fecha a aba.
- <kbd>ctrl-tab</kbd> e <kbd>ctrl-shift-tab</kbd>, ou <kbd>cmd-shift-]</kbd> e <kbd>cmd-shift-[</kbd>, alternam entre as abas.
- Clique com o botão direito em uma aba, ou use o menu Janela, para fechar as outras abas, as abas à direita ou à esquerda, ou todas as abas.

## Próximos passos {#next}

- [Atalhos de teclado](/docs/shortcuts/)
- [Ajustes](/docs/settings/)
- [Perguntas e respostas](/docs/faq/)
