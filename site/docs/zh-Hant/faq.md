---
title: Washi 問題與解答：快速解決方法與操作說明
description: Washi 常見問題快速解答：離開打字機或專注模式、找回側邊欄、查看原始 Markdown、取消格式、尋找檔案、同步、輸出等。
nav: 問題與解答
h1: 問題與解答
lead: 最常被問到的問題，簡短解答。快速鍵會依你的系統顯示。
faq: true
---

## 有東西不見了 {#something-disappeared}

### 標籤頁、側邊欄和狀態列都不見了。要怎麼找回來？ {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

你正在打字機模式中。按 <kbd>escape</kbd> 或 <kbd>f9</kbd> 即可離開，也可以按一下視窗右上角的淡色按鈕。請見[打字機模式](/docs/views/#typewriter-mode)。

### 除了一個段落，其他都變淡了。要怎麼恢復？ {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

那是專注模式。按 <kbd>f8</kbd>，或選擇「顯示方式 → 專注模式」。

### 側邊欄不見了。要怎麼再次顯示？ {#the-sidebar-is-gone-how-do-i-show-it-again}

按 <kbd>cmd-\</kbd>，或選擇「顯示方式 → 顯示或隱藏側邊欄」。如果標籤頁也不見了，請先按 <kbd>escape</kbd>。

### 我看到的是 `#`、`**` 和 `|`，而不是排版後的文字。要怎麼回去？ {#i-see-and-instead-of-formatting-how-do-i-go-back}

這則筆記處於原始碼模式。按 <kbd>cmd-/</kbd> 即可再次看到排版後的文字。不是 Markdown 的檔案，例如 `.txt`、`.json` 或 `.html`，一律以原始碼開啟。

### 文字突然變得很大或很小。 {#the-text-suddenly-got-very-big-or-very-small}

按 <kbd>cmd-0</kbd> 回到實際大小。若要永久更改大小，請使用「設定 → 文字大小」。

### 助理面板擋住了。 {#the-assistant-panel-is-in-the-way}

按 <kbd>cmd-shift-a</kbd> 將其隱藏。

## 撰寫 {#writing}

### 我輸入了 `**` 或 `#`，想把它保留為文字，而不是格式。 {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

在它變成格式後立刻按 <kbd>cmd-z</kbd>：還原一次就會恢復你輸入的原樣。

### 要怎麼離開程式碼區塊？ {#how-do-i-get-out-of-a-code-block}

在區塊最後一個空白行上按 <kbd>enter</kbd>，或在筆記結尾按向下鍵。

### 要怎麼離開表格？ {#how-do-i-get-out-of-a-table}

按 <kbd>cmd-enter</kbd>。游標會移到表格後的那一行。

### 要怎麼結束清單？ {#how-do-i-end-a-list}

在空白項目上按 <kbd>enter</kbd>。

### 要怎麼換行而不開始新段落？ {#how-do-i-make-a-line-break-without-a-new-paragraph}

按 <kbd>shift-enter</kbd>。

### 要怎麼把標題變回一般文字？ {#how-do-i-turn-a-heading-back-into-normal-text}

按 <kbd>cmd-alt-0</kbd>，或選擇「格式 → 段落」。

### 破折號和引號會在輸入時自動改變。要怎麼停止？ {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

關閉「設定 → **智慧型標點符號**」。如果想保留此功能但更換引號樣式，請使用「設定 → **引號**」。在剛發生轉換後按 <kbd>cmd-z</kbd>，可以只還原那一處。

### 輸入一個括號會多出第二個。要怎麼停止？ {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

關閉「設定 → **自動閉合括號和引號**」。

### `H~2~O` 顯示為刪除線或純文字。要怎麼得到下標？ {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

開啟「設定 → **下標 ~x~**」。此選項預設關閉，因為 GitHub 會把單一 `~` 視為刪除線。

### 要怎麼貼上而不帶格式？ {#how-do-i-paste-without-formatting}

按 <kbd>cmd-shift-v</kbd>。

### 字詞下方出現紅色標記。要怎麼關閉拼字檢查？ {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

關閉「設定 → **檢查拼字**」。若只要接受某個字詞，請在該字詞上按右鍵並選擇 **學習拼字**。

### 拼字檢查在 Linux 上無法使用。 {#spell-checking-doesnt-work-on-linux}

Washi 使用系統的 Hunspell 辭典。請安裝你所用語言的辭典，例如 `sudo apt install hunspell-en-us hunspell-ru`，然後重新啟動 Washi。

## 檔案 {#files}

### 我的筆記存在哪裡？ {#where-are-my-notes-saved}

存在你儲存它們的地方：Washi 處理的是你自己資料夾中的一般 `.md` 檔案。新筆記會在你第一次按 <kbd>cmd-s</kbd> 時詢問存放位置。筆記絕不會存放在隱藏的資料庫中。

### 我沒有儲存就結束了。文字會遺失嗎？ {#i-quit-without-saving-is-my-text-lost}

不會。未儲存的標籤頁會被保留，下次啟動 Washi 時重新出現，即使 App 當機也一樣。

### 筆記開啟時，磁碟上的檔案被更改了。該怎麼辦？ {#a-note-changed-on-disk-while-i-had-it-open-what-now}

如果你沒有未儲存的編輯，Washi 會自動載入新版本。如果有，提示列會請你選擇：**從磁碟載入** 會採用磁碟上的檔案，**保留我的版本** 會保留你的編輯。

### 要怎麼讓 Washi 在按兩下時開啟 Markdown 檔案？ {#how-do-i-make-washi-open-markdown-files-on-double-click}

在提示列中按一下 **設為預設**，或前往「設定 → 檔案 → Markdown 檔案」。

### 拖進筆記的圖片會存到哪裡？ {#where-do-pictures-go-when-i-drop-them-into-a-note}

存到筆記旁的 `assets` 資料夾，並在筆記中加入連結。筆記和其中的圖片會放在一起。

### 不記得筆記放在哪裡時，要怎麼找到它？ {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

在側邊欄中開啟它所在的資料夾，然後按 <kbd>cmd-p</kbd> 依名稱尋找，或按 <kbd>cmd-shift-f</kbd> 搜尋所有筆記的文字。

### 設定和快速鍵存放在哪裡？ {#where-are-the-settings-and-shortcuts-stored}

存放在資料檔案夾中：Mac 上是 `~/Library/Application Support/dev.malikov.washi`，Windows 上是 `%APPDATA%\dev.malikov.washi`，Linux 上是 `~/.local/share/dev.malikov.washi`。請見[資料檔案夾](/docs/settings/#data-folder)。

### 要怎麼重置所有設定？ {#how-do-i-reset-all-settings}

結束 Washi，從資料檔案夾中刪除 `settings.json`，然後重新啟動 Washi。若只要重置快速鍵，請使用「設定」中「快速鍵」頁面上的 **全部重置**。

## 快速鍵 {#shortcuts}

### 要怎麼更改快速鍵？ {#how-do-i-change-a-shortcut}

前往「設定 → 快速鍵」，找到該指令，按一下 **更改**，然後按下新的按鍵。請見[更改快速鍵](/docs/shortcuts/#change-a-shortcut)。

### 某個快速鍵沒有作用。 {#a-shortcut-doesnt-work}

可能是其他 App 先攔截了它，或 Washi 的某個指令使用了相同的按鍵：「設定 → 快速鍵」會為這類按鍵顯示「也用於」。格式快速鍵在原始碼模式中無法使用；按 <kbd>cmd-/</kbd> 即可離開原始碼模式。

### 我的鍵盤上 F8 和 F9 沒有作用。 {#f8-and-f9-dont-work-on-my-keyboard}

在許多筆電上，F 鍵用來控制亮度和音量。按住 Fn 再按這些鍵，或在「設定 → 快速鍵」中為「打字機模式」和「專注模式」指定其他按鍵。若要離開打字機模式，也可以按 <kbd>escape</kbd>。

## 同步與 Git {#sync-and-git}

### 要怎麼在電腦和手機上使用同樣的筆記？ {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

把筆記存放在 Git 儲存庫中並使用 [Git 同步](/docs/git/)，或者在 Apple 裝置之間使用 iCloud Drive。

### 出現「尚未安裝 Git」。該怎麼辦？ {#git-isnt-installed-what-do-i-do}

安裝 Git：在 Mac 上，於「終端機」中執行 `xcode-select --install`；在 Windows 上，安裝 Git for Windows；在 Linux 上，安裝 `git` 套件。

### 出現「Git 無法登入遠端。」該怎麼辦？ {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

這部電腦上的 Git 還沒有存取該儲存庫的權限。請在終端機中登入一次，例如使用 `gh auth login` 和 `gh auth setup-git`，或設定 SSH 金鑰。請見[登入](/docs/git/#signing-in)。

### 拉取因衝突而停止。 {#pull-stopped-with-conflicts}

開啟標示為 `!` 的筆記，在 `<<<<<<<` 和 `>>>>>>>` 行之間保留你想要的文字，刪除標記行，儲存，然後按 **繼續**。**中止** 會取消這次拉取。

### 我的手機產生了一個名為「(conflict …)」的檔案。 {#my-phone-made-a-file-called-conflict}

這則筆記在同步之前於兩部裝置上都被更改了。你的版本留在原處，另一個版本則存在它旁邊。比較兩者，保留你想要的內容，然後刪除副本。

## 輸出與投影片 {#export-and-slides}

### 輸出為 EPUB 時要求下載東西。 {#export-to-epub-asks-to-download-something}

EPUB、LaTeX、OpenDocument 和 RTF 需要 Pandoc，這是一個約 40 MB 的免費轉換工具。Washi 只會下載一次並保留它。PDF、Word 和 HTML 不需要 Pandoc。

### 要怎麼列印？ {#how-do-i-print}

選擇「檔案 → 列印」。在 Windows 和 Linux 上，筆記會以 PDF 在系統的檢視器中開啟，你可以從那裡列印。

### 要怎麼把筆記變成投影片？ {#how-do-i-turn-a-note-into-slides}

選擇「顯示方式 → 播放投影片」（<kbd>cmd-alt-p</kbd>）。含有 `---` 的行會分隔投影片；沒有這些行時，每個 `#` 和 `##` 標題各開始一張投影片。請見[投影片](/docs/slides/)。

### 播放投影片時要怎麼查看備忘稿？ {#how-do-i-see-my-speaker-notes-during-a-slideshow}

按 <kbd>n</kbd>。備忘稿是投影片上的 HTML 註解：`<!-- like this -->`。

## 助理 {#assistant}

### 助理顯示找不到助理。 {#the-assistant-says-no-assistant-was-found}

安裝並登入 Claude Code、Codex、Gemini CLI 或 Ollama 其中之一，然後重新打開 Washi。請見[助理](/docs/assistant/)。

### Washi 會把我的筆記傳送到任何地方嗎？ {#does-washi-send-my-notes-anywhere}

只有在你使用助理時才會，而且只會以你自己的帳號傳送給你選擇的 AI 工具。使用 Ollama 時，任何內容都不會離開電腦。Washi 本身沒有伺服器、帳號，也不追蹤。

### 助理的「取代」按鈕沒有作用。 {#the-assistants-replace-button-doesnt-work}

可能是助理處理期間文字被更改了，或筆記處於原始碼模式。按 <kbd>cmd-/</kbd> 離開原始碼模式，或拷貝回答後自行貼上。
