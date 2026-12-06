---
title: 在 Washi 中将 Markdown 导出为 PDF、Word、HTML 和 EPUB
description: 如何将 Washi 笔记导出为 PDF、Word、HTML、幻灯片、EPUB、LaTeX、OpenDocument 或 RTF，打印、共享笔记，以及把带格式的文字拷贝到其他应用。
nav: 导出、打印、共享
h1: 导出、打印和共享
lead: 把笔记变成 PDF、Word 文稿、网页或电子书，图片、公式和图表一并保留。
---

## 导出 {#export}

选择 文件 → 导出，然后选取一种格式。Washi 会询问文件的存储位置。

| 格式 | 菜单项 | 说明 |
|---|---|---|
| PDF | PDF…（<kbd>cmd-shift-e</kbd>） | 排版与笔记一致，并带有分页。 |
| Word | Word (.docx)… | 可在 Word、Pages、Google Docs 和 LibreOffice 中打开。 |
| HTML | HTML… | 单个网页，可在任何浏览器中打开或放到网站上。 |
| 幻灯片 | 幻灯片（PDF）… | 将笔记作为幻灯片放映，每页一张幻灯片。参见[幻灯片](/docs/slides/)。 |
| EPUB | EPUB (Pandoc)… | 适用于 Apple Books、Kobo 及其他阅读器的电子书。 |
| LaTeX | LaTeX (Pandoc)… | 供 LaTeX 使用的 `.tex` 文件。 |
| OpenDocument | OpenDocument (Pandoc)… | 供 LibreOffice 使用的 `.odt` 文件。 |
| RTF | RTF (Pandoc)… | 适用于较旧文字处理软件的富文本。 |

每种导出都包含图片、数学公式、Mermaid 图表、表格、脚注和 `[TOC]` 目录。维基链接会变成普通链接。

## Pandoc {#pandoc}

EPUB、LaTeX、OpenDocument 和 RTF 由免费转换工具 [Pandoc](https://pandoc.org) 生成。第一次选取其中一种格式时，Washi 会提议下载 Pandoc（约 40 MB），并保留以供日后使用。你也可以提前在 设置 → 文件 → Pandoc 中获取它。

PDF、Word、HTML 和幻灯片不需要 Pandoc。

## 打印 {#print}

文件 → 打印 会像导出 PDF 一样为笔记排版。

- **macOS** 会显示常规的打印对话框，也可以在其中存储为 PDF。
- **Windows 和 Linux** 会在系统的 PDF 查看器中打开 PDF，请从那里打印。

## 共享 {#share}

在 Mac 上，文件 → 共享 通过系统的共享菜单发送笔记：邮件、信息、隔空投送（AirDrop）、备忘录及其他应用。

## 拷贝和粘贴 {#copy-and-paste}

- 从 Washi 拷贝的文字在其他应用中是带格式的：粗体在邮件、Word 或 Google Docs 中仍是粗体。
- 从 Word、Google Docs、Pages 或网页粘贴时，会得到干净的 Markdown，不带原页面的字体和颜色。
- <kbd>cmd-shift-v</kbd> 粘贴为纯文本。

## 在手机和平板电脑上 {#on-the-phone-and-tablet}

笔记中的共享按钮提供 **共享 Markdown 文件**、**导出为 PDF**、**导出为 Word** 和 **导出为 HTML**。
