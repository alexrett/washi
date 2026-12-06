---
title: Washi 設定：每個選項的說明與範例
description: Washi 的每項設定、其預設值和作用：主題、字體、文字大小、欄寬、輸入輔助、引號、投影片、助理和檔案。
nav: 設定
h1: 設定
lead: Washi「設定」中的每個選項、一開始的預設值，以及它會改變什麼。
---

按 <kbd>cmd-,</kbd> 開啟「設定」，或在 Mac 上從 Washi 選單、在 Windows 和 Linux 上從 ☰ 選單開啟。更改會立即生效，沒有「儲存」按鈕。「設定」有兩個頁面：**一般**（本頁說明）和 **快速鍵**（說明請見[鍵盤快速鍵](/docs/shortcuts/#change-a-shortcut)）。

## 外觀 {#appearance}

| 設定 | 預設值 | 作用 |
|---|---|---|
| 主題 | 系統 | **系統** 會跟隨電腦的淺色或深色模式。**淺色** 和 **深色** 則固定使用其中一種。themes 資料夾中的自訂主題也會出現在這裡。 |
| 語言 | 系統 | 選單和訊息的語言。Washi 支援 34 種語言。 |

<kbd>cmd-shift-l</kbd> 隨時可在淺色和深色之間切換。若要製作自己的主題，請見[自訂主題](/docs/views/#custom-themes)。

## 文字 {#text}

| 設定 | 預設值 | 作用 |
|---|---|---|
| 內文字體 | 系統 | 筆記內文的字體。可選用電腦上安裝的任何字體。 |
| 程式碼字體 | 系統等寬字體 | 程式碼區塊、行內程式碼和原始碼模式的字體。 |
| 文字大小 | 16 | 縮放 100% 時的文字大小，以點為單位，範圍 10 到 32。 |
| 欄寬 | 48 | 文字欄的寬度，以 em 為單位，範圍 30 到 120。一個 em 約可容納兩個西文字元，所以 48 大約是一行 96 個字元。 |

範例：文字大小設為 18、欄寬設為 40 時，文字較大、行較短，在大螢幕上更容易閱讀。縮放（<kbd>cmd-=</kbd>、<kbd>cmd--</kbd>、<kbd>cmd-0</kbd>）只會暫時改變筆記的大小，不會更改這些設定。

## 輸入 {#typing}

| 設定 | 預設值 | 作用 | 範例 |
|---|---|---|---|
| 程式碼區塊中的行號 | 關閉 | 為每個程式碼區塊的各行加上編號。 | |
| 上標 ^x^ | 開啟 | 兩個 ^ 之間的文字會顯示為上標。輸出時寫成 `<sup>`。 | `x^2^` → x² |
| 下標 ~x~ | 關閉 | 兩個單一波浪號之間的文字會顯示為下標。預設關閉，因為 GitHub 會把單一 `~` 視為刪除線。 | `H~2~O` → H₂O |
| 自動閉合括號和引號 | 開啟 | 輸入左括號或左引號時，會自動補上右半邊。選取文字時會將其包住，而 `*`、`` ` `` 和 `~` 會為其套用格式。 | `(` → `()` |
| 智慧型標點符號 | 開啟 | 把打字機式符號轉成印刷用符號。程式碼中不會轉換。 | `--` → —，`...` → …，`it's` → it’s |
| 引號 | 依語言 | 智慧型標點符號所輸入的引號。 | 見下方 |
| 表情符號短代碼 | 開啟 | 把冒號之間的代碼轉成表情符號，並在輸入時顯示列表。 | `:tada:` → 🎉 |
| 檢查拼字 | 開啟 | 用紅點標出拼錯的字詞。在字詞上按右鍵可查看建議，或選擇 **學習拼字** 或 **忽略拼字**。 | |

### 引號 {#quotes}

| 選項 | 輸入 `"quote"` 會得到 |
|---|---|
| 依語言 | Washi 介面語言所用的引號，見下方清單 |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| 直引號 | "quote"，不變 |

**依語言** 依據的是 Washi 選單的語言（設定 → 語言），而不是筆記的語言。俄文、烏克蘭文、法文、西班牙文、義大利文、葡萄牙文、加泰隆尼亞文、希臘文、挪威文、阿拉伯文、波斯文和越南文使用 « »。德文、捷克文、斯洛伐克文、波蘭文、羅馬尼亞文、克羅埃西亞文、匈牙利文、丹麥文、保加利亞文和立陶宛文使用 „ “。其他語言都使用 “ ”。

### 拼字辭典 {#spelling-dictionaries}

- **macOS** 使用 Mac 內建的辭典。你學習過的字詞會與其他 Mac App 共用。
- **Windows** 使用 Windows 內建的拼字檢查工具，適用於在 Windows「設定」中加入的語言。
- **Linux** 使用 `/usr/share/hunspell` 及類似資料夾中的 Hunspell 辭典。請安裝你所用語言的辭典，例如 `sudo apt install hunspell-de-de` 或 `sudo dnf install hunspell-de`。

每種文字系統都會以各自的語言檢查，所以同一則筆記中的俄文和英文都會被檢查。

## 投影片 {#slides}

所有投影片播放的預設值。簡報在 front matter 中的設定優先。請見[投影片](/docs/slides/)。

| 設定 | 預設值 | 作用 |
|---|---|---|
| 主題 | 經典 | **經典**、**暖色（Gaia）** 或 **置中（Uncover）**：Marp 的三種主題。 |
| 深色投影片 | 關閉 | 深色投影片配淺色文字。此時帶有 `invert` 類別的投影片會變成淺色。 |
| 尺寸 | 16:9 | 16:9 或 4:3。 |
| 投影片字體 | 與內文相同 | 只用於投影片的字體。 |
| 投影片編號 | 開啟 | 每張投影片角落的編號。 |
| 頁首 | 空白 | 每張投影片頂端的文字。`{title}` 會換成筆記名稱。 |
| 頁尾 | 空白 | 每張投影片底部的文字，`{title}` 的用法和頁首相同。 |

範例：在名為 `Q4 review.md` 的筆記上把頁尾設為 `{title} · ACME`，每張投影片都會顯示「Q4 review · ACME」。

## 助理 {#assistant}

| 設定 | 預設值 | 作用 |
|---|---|---|
| 助理 | 自動 | 要使用哪個 AI 工具：Claude Code、Codex、Gemini CLI 或 Ollama。**自動** 會使用電腦上找到的第一個。 |
| … 的模型 | 空白 | 該工具的模型名稱。留空則使用工具本身的預設模型。 |

你的文字只會傳送給你選擇的工具。請見[助理](/docs/assistant/)。

## 檔案 {#files}

| 設定 | 作用 |
|---|---|
| Markdown 檔案 | 顯示按兩下 `.md` 檔案時是否由 Washi 開啟，並提供按鈕將它設為預設 App。只在 Washi 能檢查此項目的系統上顯示。 |
| Pandoc | 顯示是否已安裝 Pandoc，並提供下載按鈕。只有輸出 EPUB、LaTeX、OpenDocument 和 RTF 時才需要 Pandoc。 |

## 資料檔案夾 {#data-folder}

設定、快速鍵、自訂主題和未儲存的標籤頁都存放在同一個資料夾中：

| 系統 | 資料夾 |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

其中包含：

- `settings.json`：本頁所述的設定。
- `keymap.json`：你自訂的快速鍵。請見 [keymap.json](/docs/shortcuts/#keymapjson)。
- `themes/`：自訂主題。

若要以預設設定重新開始，請結束 Washi 並刪除 `settings.json`。如果檔案無法讀取，Washi 會以預設值啟動，並把損壞的檔案保留為 `settings.json.bad`。

### settings.json {#settingsjson}

在 Washi 關閉時，可以手動編輯這個檔案。每個鍵都是選用的：

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`：`"system"`、`"light"`、`"dark"` 或自訂主題的名稱。
- `quotes`：`"auto"`、`"curly"`、`"guillemets"`、`"low"` 或 `"straight"`。
- `font_family`、`mono_font_family`、`language`、`ai_provider`：`null` 表示由系統決定，或「自動」。
- `offer_default_app`：`false` 會隱藏詢問是否用 Washi 開啟 Markdown 檔案的提示列。

### 測試用的獨立設定 {#separate-settings-for-testing}

把環境變數 `WASHI_SESSION_DIR` 設為另一個資料夾，Washi 就會使用自己的一套設定和未儲存的標籤頁執行，例如在不影響你自己設定的情況下試用新版本：

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
