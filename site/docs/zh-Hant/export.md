---
title: 在 Washi 中把 Markdown 輸出為 PDF、Word、HTML 和 EPUB
description: 如何把 Washi 筆記輸出為 PDF、Word、HTML、投影片、EPUB、LaTeX、OpenDocument 或 RTF，如何列印、分享，以及把帶格式的文字拷貝到其他 App。
nav: 輸出、列印、分享
h1: 輸出、列印與分享
lead: 把筆記變成 PDF、Word 文件、網頁或電子書，連同其中的圖片、公式和圖表。
---

## 輸出 {#export}

選擇「檔案 → 輸出」，然後挑選格式。Washi 會詢問要把檔案存在哪裡。

| 格式 | 選單項目 | 說明 |
|---|---|---|
| PDF | PDF⋯（<kbd>cmd-shift-e</kbd>） | 排版與筆記相同，並自動分頁。 |
| Word | Word (.docx)⋯ | 可在 Word、Pages、Google Docs 和 LibreOffice 中開啟。 |
| HTML | HTML⋯ | 單一網頁，可在任何瀏覽器中開啟，或放到網站上。 |
| 投影片 | 投影片（PDF）… | 把筆記做成投影片，每頁一張。請見[投影片](/docs/slides/)。 |
| EPUB | EPUB (Pandoc)⋯ | 適用於 Apple Books、Kobo 和其他閱讀器的電子書。 |
| LaTeX | LaTeX (Pandoc)⋯ | 用於 LaTeX 的 `.tex` 檔案。 |
| OpenDocument | OpenDocument (Pandoc)⋯ | 用於 LibreOffice 的 `.odt` 檔案。 |
| RTF | RTF (Pandoc)⋯ | 供舊版文書處理程式使用的 RTF 格式文字。 |

每種輸出都會包含圖片、數學公式、Mermaid 圖表、表格、註腳和 `[TOC]` 目錄。Wiki 連結會變成一般連結。

## Pandoc {#pandoc}

EPUB、LaTeX、OpenDocument 和 RTF 由免費轉換工具 [Pandoc](https://pandoc.org) 產生。第一次選擇其中一種格式時，Washi 會提議下載 Pandoc（約 40 MB），並保留供日後使用。你也可以事先在「設定 → 檔案 → Pandoc」中取得它。

PDF、Word、HTML 和投影片不需要 Pandoc。

## 列印 {#print}

「檔案 → 列印」會以和 PDF 輸出相同的方式為筆記排版。

- **macOS** 會顯示一般的列印對話框，你也可以在其中儲存為 PDF。
- **Windows 和 Linux** 會在系統的 PDF 檢視器中開啟 PDF；請從那裡列印。

## 分享 {#share}

在 Mac 上，「檔案 → 分享」會透過系統的分享選單傳送筆記：郵件、訊息、AirDrop、備忘錄和其他 App。

## 拷貝與貼上 {#copy-and-paste}

- 從 Washi 拷貝的文字，在其他 App 中是帶格式的文字：粗體在郵件、Word 或 Google Docs 中仍是粗體。
- 從 Word、Google Docs、Pages 或網頁貼上時，會得到整潔的 Markdown，不帶原頁面的字體和顏色。
- <kbd>cmd-shift-v</kbd> 會貼上為純文字。

## 在手機和平板上 {#on-the-phone-and-tablet}

筆記中的分享按鈕提供 **分享 Markdown 檔案**、**輸出為 PDF**、**輸出為 Word** 和 **輸出為 HTML**。
