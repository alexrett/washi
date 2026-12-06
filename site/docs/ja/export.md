---
title: WashiでMarkdownをPDF、Word、HTML、EPUBに書き出す
description: WashiのノートをPDF、Word、HTML、スライド、EPUB、LaTeX、OpenDocument、RTFに書き出す方法、プリント、共有、書式付きテキストのコピー。
nav: 書き出し、プリント、共有
h1: 書き出し、プリント、共有
lead: ノートを、画像、数式、図ごとPDF、Word文書、Webページ、電子書籍にします。
---

## 書き出し {#export}

ファイル → 書き出すを選び、形式を選びます。Washiが保存先を尋ねます。

| 形式 | メニュー項目 | メモ |
|---|---|---|
| PDF | PDF…（<kbd>cmd-shift-e</kbd>） | ノートと同じ組版で、ページ区切り付き。 |
| Word | Word (.docx)… | Word、Pages、Google Docs、LibreOfficeで開けます。 |
| HTML | HTML… | どのブラウザでも開け、サイトにも置ける1枚のWebページ。 |
| スライド | スライド（PDF）… | ノートをスライドショーにしたもので、1ページに1枚のスライド。[スライド](/docs/slides/)を参照。 |
| EPUB | EPUB (Pandoc)… | Apple Books、Koboなどのリーダー向けの電子書籍。 |
| LaTeX | LaTeX (Pandoc)… | LaTeX用の`.tex`ファイル。 |
| OpenDocument | OpenDocument (Pandoc)… | LibreOffice用の`.odt`ファイル。 |
| RTF | RTF (Pandoc)… | 古いワープロ向けのリッチテキスト。 |

どの書き出しにも、画像、数式、Mermaid図、表、脚注、`[TOC]`の目次が含まれます。Wikiリンクは通常のリンクになります。

## Pandoc {#pandoc}

EPUB、LaTeX、OpenDocument、RTFは、無料の変換ツール[Pandoc](https://pandoc.org)で作成されます。これらを初めて選んだとき、WashiはPandoc（約40 MB）のダウンロードを提案し、今後のために保存しておきます。設定 → ファイル → Pandocで、あらかじめ入手しておくこともできます。

PDF、Word、HTML、スライドにはPandocは不要です。

## プリント {#print}

ファイル → プリントは、PDFの書き出しと同じようにノートを組版します。

- **macOS**では、通常のプリントダイアログが表示されます。そこからPDFとして保存することもできます。
- **WindowsとLinux**では、システムのPDFビューアでPDFが開くので、そこからプリントします。

## 共有 {#share}

Macでは、ファイル → 共有で、システムの共有メニューからノートを送れます：メール、メッセージ、AirDrop、メモなどのアプリ。

## コピーと貼り付け {#copy-and-paste}

- Washiからテキストをコピーすると、ほかのアプリには書式付きのテキストが渡ります。メール、Word、Google Docsでも太字は太字のままです。
- Word、Google Docs、Pages、Webページから貼り付けると、ページのフォントや色を除いたきれいなMarkdownになります。
- <kbd>cmd-shift-v</kbd>で、プレーンテキストとして貼り付けます。

## スマートフォンとタブレットでは {#on-the-phone-and-tablet}

ノートの共有ボタンから、**Markdownファイルを共有**、**PDFとして書き出す**、**Wordとして書き出す**、**HTMLとして書き出す**を選べます。
