---
title: 在 Washi 中用 Markdown 製作投影片
description: 把任何 Washi 筆記當成投影片播放：以 Marp 語法設定分頁、版面、主題、圖片、分欄和備忘稿，並把投影片輸出為 PDF。
nav: 投影片
h1: 投影片
lead: 任何筆記都能當成投影片播放。用 Markdown 撰寫，按一個鍵，就能開始簡報。
---

## 把筆記當成投影片播放 {#play-a-note-as-slides}

選擇「顯示方式 → 播放投影片」（<kbd>cmd-alt-p</kbd>）。播放時：

| 按鍵 | 動作 |
|---|---|
| <kbd>right</kbd> 或 <kbd>space</kbd> | 下一張投影片 |
| <kbd>left</kbd> | 上一張投影片 |
| <kbd>n</kbd> | 顯示或隱藏備忘稿 |
| <kbd>escape</kbd> | 結束播放 |

「檔案 → 輸出 → 投影片（PDF）」會把整份簡報存成 PDF，每頁一張投影片。

## 投影片從哪裡開始 {#where-slides-start}

- 單獨一行的 `---` 會開始一張新投影片。
- 沒有任何 `---` 的筆記，每個 `#` 和 `##` 標題各成一張投影片，所以一般筆記不必修改就能播放。
- 投影片放不下的文字會自動縮小。

```markdown
# 第四季檢討

業績與計畫

---

## 做得好的地方

- 兩個新市場
- 流失率降到 2%
```

## 從範本開始 {#start-from-a-template}

- 「檔案 → **新增簡報**」會開啟一份展示所有版面的簡報。修改文字，保留你需要的部分。
- 「格式 → **投影片**」會在游標處插入一種版面：標題投影片、項目符號、兩欄、左側圖片、右側圖片、章節分隔或備忘稿。
- [助理](/docs/assistant/)的 **轉為投影片** 動作可以把筆記或所選內容變成簡報。

## 指令 {#directives}

投影片使用 [Marp](https://marp.app) 的語法。整份簡報的設定寫在筆記頂端的 front matter 中：

```markdown
---
theme: gaia
paginate: true
footer: 第四季檢討
---
```

| 指令 | 值 | 作用 |
|---|---|---|
| `theme` | `default`、`gaia`、`uncover` | 簡報的外觀 |
| `paginate` | `true`、`false` | 投影片編號 |
| `size` | `16:9`、`4:3` | 投影片的比例 |
| `header`、`footer` | 任何文字 | 每張投影片上的文字 |
| `headingDivider` | `1` 到 `6` | 在此層級或更高層級的每個標題處開始新投影片 |
| `backgroundColor`、`color` | CSS 顏色 | 投影片和文字的顏色 |
| `class` | `lead`、`invert`、`columns` | 投影片的版面 |

## 版面 {#layouts}

類別（class）會改變單張投影片的版面。把它寫在投影片上的 HTML 註解中：

```markdown
<!-- _class: lead -->
# 謝謝！
```

- `lead` 會讓投影片內容置中：適合標題和章節分隔。
- `invert` 會對調淺色和深色。
- `columns` 會把每個子標題或區塊放進各自的欄。

帶底線的 `<!-- _class: … -->` 只套用於這張投影片。不帶底線的 `<!-- class: … -->` 會套用於這張及其後的所有投影片。

## 圖片 {#pictures}

| 你寫 | 你得到 |
|---|---|
| `![bg](photo.jpg)` | 圖片鋪滿投影片，位於文字後方 |
| `![bg contain](photo.jpg)` | 整張圖片完整顯示在投影片上 |
| `![bg left:40%](photo.jpg)` | 圖片佔滿左側 40%，文字位於右側 |
| `![bg right](photo.jpg)` | 圖片位於右半邊 |
| `![bg vertical](a.jpg)` | 多張背景由上到下堆疊，而不是左右並排 |
| `![w:300](chart.png)` | 圖片寬 300 像素 |

## 備忘稿 {#speaker-notes}

其他任何 HTML 註解都是備忘稿。它不會顯示在投影片上；播放時按 <kbd>n</kbd> 即可閱讀。

```markdown
## 價格

- 所有平台都免費

<!-- 提醒大家它是開放原始碼。 -->
```

## 所有簡報的預設值 {#defaults-for-every-deck}

「設定 → 投影片」可為沒有自行設定的簡報指定主題、深色投影片、尺寸、字體、投影片編號、頁首和頁尾。頁首或頁尾中的 `{title}` 會換成筆記名稱。請見[設定](/docs/settings/#slides)。
