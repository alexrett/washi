---
title: 在 Washi 中撰寫 Markdown：語法與範例
description: 在 Washi 中如何輸入標題、清單、待辦、表格、程式碼、數學公式、圖表、連結、Wiki 連結、圖片、註腳和提示區塊，附範例。
nav: 撰寫 Markdown
h1: 撰寫 Markdown
lead: 輸入 Markdown，Washi 會隨即排版。檔案保留的是 Markdown，所以其他 App 都能讀取。
---

## 運作方式 {#how-it-works}

Washi 沒有獨立的預覽。在行首輸入 `## `，這一行會立刻變成標題。輸入完 `**bold**` 的結尾，星號會消失，文字變成粗體。如果你想保留星號，按一次 <kbd>cmd-z</kbd> 就能恢復原本的文字。

你也可以用快速鍵和「格式」選單來排版，完全不必輸入 Markdown。若要查看和編輯原始 Markdown，請按 <kbd>cmd-/</kbd> 切換到[原始碼模式](/docs/views/#source-mode)。

## 文字 {#text}

| 你輸入 | 你得到 | 或按 |
|---|---|---|
| `**bold**` | **粗體** | <kbd>cmd-b</kbd> |
| `*italic*` | *斜體* | <kbd>cmd-i</kbd> |
| `~~struck~~` | 刪除線 | <kbd>cmd-shift-x</kbd> |
| 兩側各一個反引號 | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | 螢光標示 | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x²（上標） | |
| `H~2~O` | H₂O（下標，需在「設定」中開啟） | |
| `[Washi](https://washi.malikov.tech)` | 連結 | <kbd>cmd-k</kbd> |

選取文字後輸入 `*`、`` ` `` 或 `~`，會用該符號把所選內容包起來。括號和引號也會包住所選內容。

<kbd>shift-enter</kbd> 會在同一個段落中換行。

## 標題 {#headings}

在行首輸入一到六個 `#` 和一個空格：

```markdown
# 標題 1
## 標題 2
### 標題 3
```

或按 <kbd>cmd-1</kbd> 到 <kbd>cmd-6</kbd>。<kbd>cmd-alt-0</kbd> 會把標題變回一般文字。標題會出現在側邊欄的「大綱」中（<kbd>cmd-shift-2</kbd>）；按一下即可跳到該處。

## 清單與待辦 {#lists-and-tasks}

| 在行首輸入 | 你得到 |
|---|---|
| `- ` 或 `* ` 或 `+ ` | 項目符號清單 |
| `1. ` | 編號清單 |
| `[ ] ` 或 `- [ ] ` | 未勾選的待辦 |
| `[x] ` | 已勾選的待辦 |
| `> ` | 引文 |
| `---` 再按 <kbd>enter</kbd> | 水平線 |

- <kbd>tab</kbd> 會縮排清單項目，<kbd>shift-tab</kbd> 會將其移回。
- 在空白項目上按 <kbd>enter</kbd> 會結束清單。
- 按一下核取方塊即可勾選。
- 「格式」選單的快速鍵：項目符號列表 <kbd>cmd-alt-u</kbd>、編號列表 <kbd>cmd-alt-o</kbd>、待辦事項列表 <kbd>cmd-alt-x</kbd>、引文 <kbd>cmd-alt-q</kbd>。

## 提示區塊 {#alerts}

GitHub 風格的提示區塊，是第一行帶有標籤的引文：

```markdown
> [!TIP]
> 按 Esc 離開打字機模式。
```

標籤有 `[!NOTE]`、`[!TIP]`、`[!IMPORTANT]`、`[!WARNING]` 和 `[!CAUTION]`，各以自己的顏色顯示。

## 表格 {#tables}

輸入標題列，然後按 <kbd>enter</kbd>：

```markdown
| 名稱 | 價格 |
```

Washi 會建立一個帶有該標題列和一個空白列的表格。也可以用 <kbd>cmd-alt-t</kbd> 插入表格。接著：

- <kbd>tab</kbd> 和 <kbd>shift-tab</kbd> 在儲存格之間移動。在最後一個儲存格按 <kbd>tab</kbd> 會新增一列。
- <kbd>cmd-alt-up</kbd> 和 <kbd>cmd-alt-down</kbd> 在上方或下方插入列。
- <kbd>cmd-alt-left</kbd> 和 <kbd>cmd-alt-right</kbd> 在左側或右側插入欄。
- <kbd>cmd-alt-backspace</kbd> 刪除該列或該欄。
- 列旁或欄上方的控點會開啟選單：插入、刪除和欄的對齊方式。
- <kbd>cmd-enter</kbd> 離開表格，移到表格後的那一行。

從 Excel、Numbers 或 Google Sheets 拷貝的儲存格會貼上為表格。

## 程式碼 {#code}

輸入三個反引號和語言名稱，然後按 <kbd>enter</kbd>：

````markdown
```python
print("hello")
```
````

或按 <kbd>cmd-alt-c</kbd>。程式碼會依其語言上色。游標在程式碼區塊中時，角落會出現語言按鈕。行號可以在[設定](/docs/settings/#typing)中開啟。

若要離開程式碼區塊，請在最後一個空白行上按 <kbd>enter</kbd>，或在筆記結尾按向下鍵。

## 數學公式 {#math}

公式使用 LaTeX 語法，由 KaTeX 繪製：

```markdown
行內：$E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> 會插入數學公式區塊。化學式可以用 `\ce{…}`，例如 `$\ce{H2O}$`。

## 圖表 {#diagrams}

Mermaid 程式碼區塊會繪製成圖表：

````markdown
```mermaid
graph LR
  構想 --> 草稿 --> 完成
```
````

流程圖、循序圖、Gantt 圖、圓餅圖和其他 Mermaid 類型都能使用。

## 連結 {#links}

- 選取文字後按 <kbd>cmd-k</kbd> 即可加入連結。游標在連結中時，會有一個小面板顯示其位址；<kbd>cmd-k</kbd> 會開啟它以供編輯。
- <kbd>cmd|ctrl</kbd>-按一下連結，或把游標放在連結中再按 <kbd>cmd-enter</kbd>，即可前往連結。
- 指向其他筆記的連結是相對於目前筆記的路徑：`[Plan](notes/plan.md)`。`[Plan](notes/plan.md#step-2)` 會開啟該筆記並跳到那個標題。`[Ideas](ideas)` 會找到 `ideas.md`。
- `[Up](#top)` 會跳到同一則筆記中的標題。
- 指向其他檔案的連結會用各自的 App 開啟。

### Wiki 連結 {#wiki-links}

把筆記名稱寫在雙中括號裡，就能連結到資料夾中任何位置的筆記：

```markdown
請見 [[Plan]]、[[Plan#Step 2]] 或 [[Plan|計畫]]。
```

輸入 `[[` 會列出資料夾中的筆記。如果沒有同名的筆記，前往該連結時就會建立它。輸出時，Wiki 連結會變成一般連結。

## 圖片 {#pictures}

```markdown
![鍵盤上的貓](assets/cat.jpg)
```

- 把圖片拖放到筆記上：圖片會拷貝到筆記旁的 `assets` 資料夾並建立連結。
- 也可以選擇「格式 → 圖片…」來挑選圖片：圖片會插入在游標處，並以同樣方式拷貝到 `assets`。
- 按一下圖片可設定其大小（原始大小，或欄寬的 25% 到 100%）和描述。
- 網路上的圖片可以用 **儲存到 assets** 存進 `assets`，讓筆記能離線使用。

## 註腳與目錄 {#footnotes-and-contents}

```markdown
Washi 儲存的是一般檔案。[^1]

[^1]: 準確地說，是 Markdown。
```

含有 `[TOC]` 的一行會顯示由標題組成的目錄。

## HTML {#html}

README 檔案常用的 HTML 會像在 GitHub 上一樣顯示：`<p align="center">`、`<img width="200">`、`<details>` 和 `<summary>`、`<kbd>`、`<b>`、`<br>`、連結和表格。`<video>`、`<audio>` 和 `<iframe>` 會顯示為卡片，按一下即可開啟。按一下 HTML 區塊即可編輯其原始碼。

## 輸入輔助 {#typing-help}

以下每一項都可以在[設定](/docs/settings/#typing)中關閉。

| 功能 | 範例 |
|---|---|
| 自動閉合括號和引號 | `(` 會補上 `)`；`"` 會補上閉合的引號 |
| 智慧型標點符號 | `--` 變成 —，`...` 變成 …，`"text"` 變成 “text” |
| 表情符號短代碼 | `:smile:` 變成 😄；輸入 `:sm` 會顯示列表 |
| 拼字 | 拼錯的字詞會顯示紅點；按右鍵可查看建議 |

智慧型標點符號絕不會更改程式碼中的文字。

## 右鍵選單 {#right-click-menu}

在頁面任何位置按右鍵，即可使用寫作時需要的指令：

- 在拼錯的字詞上，會先顯示拼字建議，接著是 **學習拼字** 和 **忽略拼字**；
- 剪下、拷貝、貼上和貼上為純文字；
- **格式**：粗體、斜體、刪除線、螢光標示、行內程式碼和連結；
- **段落樣式**：一般文字、標題 1 到 6、引文和列表；
- **插入**：表格、圖片、程式碼區塊、數學公式區塊和水平線；
- **表格**（在表格中）：新增列和欄，或刪除游標所在的列或欄。

按右鍵不會移動游標：指令會作用於所選內容，或插入在游標處。

## 貼上 {#pasting}

- 從 Word、Google Docs、Pages 或網頁拷貝的文字，會貼上為整潔的 Markdown。
- <kbd>cmd-shift-v</kbd> 會貼上為純文字，不帶格式。
- 從 Washi 拷貝的內容，在其他 App 中會是帶格式的文字。
