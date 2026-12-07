---
title: Washi 入門：安裝、開啟、撰寫、儲存
description: 在 Mac、Windows 或 Linux 上安裝 Washi，開啟 Markdown 筆記資料夾，撰寫第一則筆記，並了解儲存、標籤頁和快速打開的運作方式。
nav: 入門
h1: 入門
lead: 安裝 Washi、開啟筆記資料夾，幾分鐘內就能寫好第一則筆記。
---

## 安裝 {#install}

| 系統 | 方式 |
|---|---|
| macOS 13 或更新版本 | 下載 DMG，或執行 `brew install --cask alexrett/tap/washi`。請見 [Washi Mac 版](/mac/)。 |
| Windows 10 或更新版本，64 位元 | 從 [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0) 取得，執行安裝程式，或使用免安裝的 `washi.exe`。請見 [Washi Windows 版](/windows/)。 |
| Linux（Ubuntu 22.04、Debian 12、Fedora 36 或更新版本） | 安裝 `.deb` 或 `.rpm` 套件，或解開壓縮檔。請見 [Washi Linux 版](/linux/)。 |
| iPhone 和 iPad，iOS 17 或更新版本 | [App Store](https://apps.apple.com/app/id6842877409)。 |
| Android 12 或更新版本 | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi)。 |

Washi 在所有平台上都免費。免帳號、無廣告、不追蹤。

## 開啟你的筆記 {#open-your-notes}

Washi 直接使用你磁碟上已有的檔案，沒有需要匯入的資料庫。

- **資料夾。**「檔案 → 打開檔案夾」（<kbd>cmd-shift-o</kbd>）會在側邊欄中顯示該資料夾。按一下筆記即可開啟。
- **單一檔案。**「檔案 → 打開」（<kbd>cmd-o</kbd>），或把檔案拖到視窗上。
- **最近使用的檔案或資料夾。**「檔案 → 打開最近使用過的檔案」。
- **在 Mac 的終端機中。**`open -a Washi notes.md folder/` 會把檔案開成標籤頁，並在側邊欄中開啟資料夾。

若要讓 Washi 在按兩下時開啟 `.md` 檔案，請在詢問「預設使用 Washi 打開 Markdown 檔案？」的提示列中按一下 **設為預設**，或使用「設定 → 檔案 → Markdown 檔案」。**稍後再說** 會永久隱藏這個提示列；「設定」中的按鈕仍會保留。

## 撰寫 {#write}

按 <kbd>cmd-n</kbd> 開啟新標籤頁，然後開始輸入。Markdown 會在輸入時轉成排版：

```markdown
# 購物清單

- [ ] 麵包
- [x] **新鮮**牛奶
```

這裡的 `# ` 變成標題，`- [ ] ` 變成核取方塊，`**新鮮**` 變成粗體文字。檔案保留的是 Markdown，所以任何其他編輯器都能讀取。所有可輸入的語法請見[撰寫 Markdown](/docs/writing/)。

## 儲存 {#save}

- <kbd>cmd-s</kbd> 儲存。第一次儲存時，Washi 會詢問檔名和資料夾。
- <kbd>cmd-shift-s</kbd> 以另一個名稱儲存副本。
- 筆記有尚未儲存的更改時，狀態列會顯示 **已編輯**；寫入磁碟後則顯示 **已儲存**。

結束 App 不會讓你遺失未儲存的文字。未儲存的標籤頁會被保留，下次啟動時重新出現，即使 App 當機也一樣。

儲存時，Washi 只會寫回你更改過的部分。你沒有編輯的區塊會逐位元組保持原樣，因此在其他編輯器中寫的檔案會保留原本的風格。

如果某則筆記在 Washi 中有未儲存的編輯，而磁碟上的檔案又被更改了，提示列會詢問要保留哪個版本：**從磁碟載入** 或 **保留我的版本**。

## 尋找筆記 {#find-a-note}

- **快速打開**（<kbd>cmd-p</kbd>）：輸入筆記名稱的一部分，然後按 <kbd>enter</kbd>。
- **在檔案夾中搜尋**（<kbd>cmd-shift-f</kbd>）：在側邊欄資料夾的所有筆記中尋找文字。
- **在筆記中尋找**（<kbd>cmd-f</kbd>）：輸入時就會突顯所有相符項目。

## 標籤頁 {#tabs}

- 每則筆記都在自己的標籤頁中開啟。<kbd>cmd-w</kbd> 會將其關閉。
- 使用 <kbd>ctrl-tab</kbd> 和 <kbd>ctrl-shift-tab</kbd>，或 <kbd>cmd-shift-]</kbd> 和 <kbd>cmd-shift-[</kbd>，在標籤頁之間切換。
- 在標籤頁上按右鍵，或使用「視窗」選單，可關閉其他分頁、右側或左側的分頁，或所有分頁。

## 下一步 {#next}

- [鍵盤快速鍵](/docs/shortcuts/)
- [設定](/docs/settings/)
- [問題與解答](/docs/faq/)
