---
title: 關於 Washi：適用於所有裝置的免費 Markdown 編輯器
description: Washi 為何誕生、它的承諾、如何以 Rust 和 GPUI 打造，以及接下來的計畫。在五個平台上免費，開放原始碼，不追蹤。
nav: 關於
h1: 關於 Washi
lead: 這是我想給自己用的 Markdown 編輯器：在我所有的裝置上都能用，免費，也不必註冊任何東西。
---

## 我為什麼做它 {#why}

我用了好幾年 Typora，大致上很滿意。後來我問自己：它是否給了我需要的一切？答案是「沒有」，而且有兩個原因。

- 我想在手機上也用同一個編輯器，而 Typora 沒有行動 App。
- 一份授權只能用在三台裝置上。要加入新裝置，就得放棄其中一台。再說，文字編輯器憑什麼要花錢？

當然，還有其他編輯器。Obsidian 很不錯，但同步和發布是[付費服務](/obsidian-alternative/)。如今好像人人都寫過自己的編輯器，可是我試過的那些，不是要付費，就是缺少我每天都會用的功能。

於是我寫了 Washi。現在我每天都用它寫作。

## Washi 的承諾 {#promises}

- **在所有平台上免費。** Mac、Windows、Linux、iPhone 和 iPad，以及 Android。沒有試用期，沒有付費方案，沒有授權金鑰。它不會變成商業產品。
- **你的筆記就是一般檔案。** 每則筆記都是你所選資料夾中的一個 `.md` 檔案。任何其他編輯器都能打開它們，今天可以，二十年後也可以。
- **沒有帳號，沒有追蹤。** 沒有遙測，沒有分析，沒有廣告。只有在你要求時，App 才會連上網路：用 Git 同步、顯示筆記所連結的網路圖片，或下載 Pandoc。
- **沒有自動更新。** 新版本來自商店、Homebrew 或 GitHub，由你決定何時安裝。
- **開放原始碼。** 程式碼在 [GitHub](https://github.com/alexrett/washi) 上。如果你不信任現成的版本，可以自己建置。

## 它能做什麼 {#features}

- 邊輸入邊呈現完成樣貌的 Markdown：表格、待辦清單、有語法標示的程式碼、註腳、筆記之間的連結。按一個鍵就能切換到原始碼。
- LaTeX 公式，以及直接畫在筆記中的 Mermaid 圖表。
- 輸出為 PDF、Word、HTML、EPUB 和 LaTeX。
- 使用你系統內建的拼字檢查，支援你自己的語言。
- 用 Markdown 寫的簡單投影片，採用 [Marp](https://marp.app/) 的風格。
- 在桌面 App 中直接使用的助理，它會調用你已有的 AI 工具，例如 Claude Code、Codex、Gemini CLI 或 Ollama。Washi 沒有自己的 AI 服務。
- 幾乎沒有干擾：幾乎所有操作都有鍵盤快速鍵，有專注模式和打字機模式，按一下鍵就能調整文字大小。
- 淺色和深色配色，以及你自己的主題。
- 不必手動儲存。一開始輸入，筆記就已保存在 App 中，直到你在磁碟上為它選好位置，就像 Sublime Text 那樣。
- 在多台裝置上使用筆記的三種方式：
  - 透過裝置上的任何 App 傳送筆記；
  - 把資料夾放在 iCloud Drive、Dropbox、OneDrive 或其他資料夾同步服務中；
  - 用 Git 同步。手機和平板的 App 內建 Git。在電腦上，Washi 使用你已安裝的 Git，並在 App 中提供輔助。
- 開發中：為摺疊式 iPhone Duo 設計的版面。

所有功能都在[使用指南](/docs/)中有逐步說明。

## 它是怎麼做的 {#how}

Washi 以 Rust 撰寫，透過 [GPUI](https://www.gpui.rs/) 自行繪製介面，GPUI 也是 [Zed](https://zed.dev/) 編輯器背後的框架。它裡面沒有網頁，所以啟動快，執行也輕巧。

一套程式碼支援全部五個平台。GPUI 可以在 Mac、Windows 和 Linux 上執行；在 iPhone、iPad 和 Android 上，Washi 使用自己的移植版本。介面已翻譯成 34 種語言，這個網站也一樣。

第一行程式碼寫於 2026 年 11 月 29 日，1.0 版也在同一天推出。第一週內，Washi 就發布了 14 個版本。大部分程式碼是和 AI 程式設計助理一起寫的：每個有自尊的開發者遲早都要寫一個文字編輯器，這就是我的那一個。

每個版本都在 GitHub 的免費建置機器上為全部五個平台建置。這需要時間，所以新版本會每兩到四週推出一次。

## 接下來的計畫 {#next}

- 更小的 App：目前的版本仍帶有大量除錯資訊。
- 更快打開大型檔案。
- 在每個平台上打磨細節。我的測試主要在 Mac 和 iPhone 上進行；Windows、Linux 和 Android 都能用，但還需要更多關注。
- 在各種小細節上提升整體使用感受。
- 在每個平台上增加更多自動化測試。

## 致謝 {#thanks}

沒有 Zed 團隊和社群以及他們的 GPUI，就不會有 Washi。它也建立在這些專案之上：用於 PDF 和投影片的 [Typst](https://typst.app/)、用於公式的 RaTeX、用於 Mermaid 的 merman、用於文字的 cosmic-text、用於程式碼語法標示的 syntect 和 tree-sitter、用於手機上 Git 的 libgit2、用於 EPUB 和 LaTeX 的 [Pandoc](https://pandoc.org/)，以及許多其他開放原始碼專案。

## 一起參與 {#join}

如果你認同這樣的做法，歡迎加入。使用 Washi，[回報問題和想法](https://github.com/alexrett/washi/issues)，並在 [GitHub](https://github.com/alexrett/washi) 上提交修改。寫作應該在任何裝置上都舒適，而且免費。
