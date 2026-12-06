---
title: Washi iPhone、iPad 和 Android 版使用方式
description: Washi 在 iPhone、iPad 和 Android 上把筆記存放在哪裡，如何整理、搜尋、排版和輸出筆記，以及如何用 iCloud Drive 或 Git 同步。
nav: 行動 App
h1: 行動 App
lead: Washi 的 iPhone、iPad 和 Android 版使用與桌面 App 相同的編輯器。在那裡，筆記同樣是一般的 Markdown 檔案。
---

## 筆記存放在哪裡 {#where-notes-are-kept}

在「設定 → **備忘錄儲存位置**」中選擇：

| 選項 | 位置 | 適合 |
|---|---|---|
| 在這部 iPhone／iPad 上、在這支手機上或在這台平板電腦上 | 裝置上的資料夾。在 iOS 上，可以在「檔案」App 的 Washi 底下看到。 | 只在這部裝置上使用的筆記 |
| iCloud 雲碟（iPhone 和 iPad） | iCloud Drive 中的 Washi 資料夾 | 在 iPhone、iPad 和 Mac 上使用同樣的筆記 |
| Git 儲存庫 | 你的儲存庫的複本 | 在所有裝置上使用同樣的筆記，包括 Android、Windows 和 Linux |

若要使用 iCloud Drive，請登入 iCloud，並在裝置的「設定」中開啟 iCloud 雲碟。若要使用 Git，請見[在 iPhone、iPad 和 Android 上使用 Git](/docs/git/#on-iphone-ipad-and-android)。

## 筆記與資料夾 {#notes-and-folders}

- 點一下鉛筆即可撰寫新筆記。**新增資料夾** 會建立資料夾。
- 點一下資料夾即可開啟，點一下筆記即可編輯。
- 筆記或資料夾上的 **⋯** 按鈕會開啟其選單：**重新命名**、**移到資料夾**、**分享** 和 **刪除**。
- 刪除無法還原，刪除資料夾也會刪除其中的筆記。使用 Git 時，歷史記錄中仍保有它們。

## 搜尋 {#search}

筆記列表上的搜尋欄位會搜尋所有資料夾：先列出筆記名稱，再列出文字相符項目。

## 撰寫 {#writing}

編輯器的用法和電腦上一樣：輸入 Markdown，就會轉成排版。請見[撰寫 Markdown](/docs/writing/)。

鍵盤上方的工具列有：

- 常用格式的按鈕，例如粗體、斜體和清單；
- **文字樣式**：一般文字或 1 到 6 級標題；
- **插入**：表格、程式碼區塊、數學公式區塊、水平線、連結，或剪貼簿中的圖片；
- 在表格中，有 **+ 列**、**+ 欄**、**− 列** 和 **− 欄**；
- 在拼錯的字詞上，有建議、**學習拼字** 和 **忽略拼字**。

若要加入圖片，請先拷貝圖片（在「照片」中：分享 → 拷貝），然後選擇「**插入 → 剪貼簿中的圖片**」。

點一下連結或圖片，再點一下 **編輯** 進行修改，或點一下 **打開** 前往連結。

## 筆記的選單 {#a-notes-menu}

筆記頂端的選單有：

- **在備忘錄中尋找**
- **目錄**：筆記的標題；點一下即可跳到該處。
- **Markdown 原始碼** 和 **格式化檢視**，用來在原始 Markdown 和排版之間切換。
- **分享 Markdown 檔案**、**輸出為 PDF**、**輸出為 Word** 和 **輸出為 HTML**。

閱讀時，筆記底部的列會顯示字數和閱讀時間。

## iPad 和 Android 平板 {#ipad-and-android-tablets}

- 筆記列表會一直顯示在開啟的筆記旁邊。
- 使用實體鍵盤時，可以使用 Mac 的[鍵盤快速鍵](/docs/shortcuts/)，例如在 iPad 上按 ⌘B、在 Android 上按 Ctrl+B 設為粗體。

## 設定 {#settings}

手機和平板上的「設定」包含桌面 App 的外觀、文字和輸入輔助選項（自動閉合括號、智慧型標點符號、表情符號短代碼、程式碼中的行號），以及筆記存放位置和 Git。各選項的作用請見[設定](/docs/settings/)。
