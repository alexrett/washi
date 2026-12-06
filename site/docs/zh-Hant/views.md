---
title: Washi 檢視：原始碼、專注與打字機模式、主題
description: Washi 的原始碼模式、專注模式、打字機模式、側邊欄、縮放和狀態列如何運作，以及如何製作自訂色彩主題。
nav: 檢視與主題
h1: 檢視與主題
lead: 查看筆記的各種方式：排版後或原始文字、周圍工具齊全或什麼都不留、淺色或深色。
---

## 視窗 {#the-window}

- **標籤頁** 在頂端：每則開啟的筆記一個。
- **側邊欄** 在左側，有三個分頁：**檔案**（<kbd>cmd-shift-1</kbd>）、**大綱**（<kbd>cmd-shift-2</kbd>）和 **搜尋**（<kbd>cmd-shift-f</kbd>）。<kbd>cmd-\</kbd> 可顯示或隱藏側邊欄。拖移其邊緣可調整寬度。
- **筆記** 在中間，欄的寬度依[欄寬](/docs/settings/#text)設定而定。
- **狀態列** 在底部：顯示筆記是否已儲存、字詞數、字元數、句子數和閱讀時間，以及原始碼模式、打字機模式、主題和助理的按鈕。
- **助理** 在右側，開啟時才會顯示（<kbd>cmd-shift-a</kbd>）。

## 原始碼模式 {#source-mode}

<kbd>cmd-/</kbd> 會以原始 Markdown 顯示筆記，每個 `#`、`*` 和 `|` 都看得見。再按一次即可回到排版後的檢視。開啟時，狀態列會顯示 **原始碼**。

原始碼模式是以標籤頁為單位：其他筆記仍維持排版顯示。格式快速鍵和「格式」選單只能在排版後的檢視中使用。

不是 Markdown 的檔案，例如 HTML、JSON 或原始碼，一律以原始碼模式開啟。Washi 絕不會把它們改寫成 Markdown。

## 打字機模式 {#typewriter-mode}

<kbd>f9</kbd> 可開啟或關閉打字機模式。它也在「顯示方式 → 打字機模式」中，狀態列上也有按鈕。

在打字機模式中：

- 你正在輸入的那一行會停在視窗中央，就像打字機一樣；
- 標籤頁、側邊欄、狀態列和助理都會隱藏，只留下文字。

> **若要讓一切恢復顯示，請再按一次 F9。** 在 Mac 上，也可以使用選單列中的「顯示方式 → 打字機模式」。在 Windows 和 Linux 上，選單會和標籤頁一起隱藏，所以要用 F9 離開。

## 專注模式 {#focus-mode}

<kbd>f8</kbd> 會讓你正在撰寫的段落以外的所有段落變淡。再按一次即可恢復。它也在「顯示方式 → 專注模式」中。

專注模式和打字機模式可以同時使用：兩者都開啟時，頁面中央只會有一個明亮的段落，其他什麼都沒有。

## 縮放 {#zoom}

| 動作 | 快速鍵 |
|---|---|
| 放大 | <kbd>cmd-=</kbd> |
| 縮小 | <kbd>cmd--</kbd> |
| 實際大小 | <kbd>cmd-0</kbd> |

縮放只會改變筆記：標籤頁和側邊欄維持原本大小。若要永久更改，請設定[文字大小](/docs/settings/#text)。

## 淺色與深色 {#light-and-dark}

<kbd>cmd-shift-l</kbd>，或狀態列中的太陽與月亮按鈕，可在淺色和深色主題之間切換。若要跟隨系統，或固定使用其中一種，請在「設定 → 主題」中選擇。

## 自訂主題 {#custom-themes}

主題是[資料檔案夾](/docs/settings/#data-folder)中 `themes` 資料夾裡的 JSON 檔案。Washi 執行時會讀取這個資料夾：把檔案存到那裡，其中的主題就會出現在「設定 → 主題」中。

請以原始碼中的範例 [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json) 為起點。一個檔案包含一組主題：

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` 為 `light` 或 `dark`。
- `colors` 使用十六進位色碼；像 `#C2410C33` 這樣的八位數色碼是半透明的。
- 你沒有指定的顏色會使用該模式的預設顏色。
- 範例檔案列出了所有顏色名稱，從 `title_bar.background` 到 `primary.background`。

## 拼字 {#spelling}

拼錯的字詞會顯示紅點。在字詞上按右鍵可查看建議，或選擇 **學習拼字** 或 **忽略拼字**。若要關閉此功能，請使用「設定 → [檢查拼字](/docs/settings/#typing)」。
