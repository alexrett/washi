---
title: 在 Washi 中用 Git 同步筆記：電腦與行動裝置
description: 在 Washi 中設定 Git：在 Mac、Windows 和 Linux 的側邊欄中提交、拉取、推送和同步，在 iPhone、iPad 和 Android 上透過 HTTPS 或 SSH 同步。
nav: Git 與同步
h1: Git 與同步
lead: 把筆記存放在 Git 儲存庫中，每部電腦和手機上就會出現同樣的筆記，並保留完整的歷史記錄。
---

Washi 沒有自己的雲端。若要在各處擁有同樣的筆記，請把它們存放在 Git 儲存庫中，例如 GitHub、GitLab 或你自己伺服器上的私人儲存庫。在 iPhone 和 iPad 上，也可以選擇 iCloud Drive。

## 在電腦上 {#on-the-computer}

### 你需要什麼 {#what-you-need}

Washi 會執行電腦上已安裝的 `git` 指令，因此你自己的 Git 設定、SSH 金鑰和已儲存的密碼都會套用。

| 系統 | 安裝 Git |
|---|---|
| macOS | 在「終端機」中執行 `xcode-select --install`，或 `brew install git` |
| Windows | 安裝 [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`、`sudo dnf install git`，或你的發行版所提供的套件 |

### 設定儲存庫 {#set-up-a-repository}

如果你的筆記已經在儲存庫中，請直接跳到步驟 3。

1. 建立一個空的私人儲存庫，例如在 GitHub 上：按 **New repository**，命名為 `notes`，選擇 **Private**。
2. 在終端機中複製（clone）它：
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. 在 Washi 中選擇「檔案 → 打開檔案夾」（<kbd>cmd-shift-o</kbd>），然後挑選該資料夾。

現在側邊欄 **檔案** 分頁的底部會顯示 Git 面板：分支、已更改的檔案數、提交訊息輸入框和四個按鈕。

尚未放進儲存庫的筆記，可以在其資料夾中執行 `git init`，再執行 `git remote add origin <address>`，將其變成儲存庫。

### Git 面板 {#the-git-panel}

| 按鈕 | 作用 | 相當於 |
|---|---|---|
| 提交 | 把資料夾中的所有更改存入歷史記錄。 | `git add -A` 和 `git commit` |
| 拉取 | 從伺服器取回提交，並保留你尚未提交的更改。 | `git pull --rebase --autostash` |
| 推送 | 把你的提交傳送到伺服器。 | `git push` |
| 同步 | 依序提交、拉取、推送，遇到第一個問題時停止。 | 以上三者 |

- **提交訊息** 可以不填。沒有填寫時，Washi 會根據檔名產生一則，例如「Update notes: Plan.md and Ideas.md」。
- 在訊息輸入框中按 <kbd>enter</kbd> 即可提交。
- **沒有遠端時**，「同步」只會提交。
- **從未推送過的分支** 會推送到 `origin`（或唯一的遠端），並設定為追蹤它，就像 `git push -u origin <branch>` 一樣。

大部分時候你只需要 **同步** 這個按鈕：寫完、按「同步」，另一部電腦下次同步時就會取得這些筆記。

### 側邊欄中的檔案字母 {#file-letters-in-the-sidebar}

| 字母 | 意義 |
|---|---|
| M | 自上次提交後已修改 |
| A | 已加入下一次提交 |
| U | 新檔案，尚未納入 Git |
| R | 已重新命名 |
| D | 已刪除 |
| ! | 有衝突 |

內含更改的資料夾也會被標示。

### 衝突 {#conflicts}

當兩部電腦上更改了相同的行，「拉取」或「同步」會停止並提示你，例如「重定基底已停止：1 個檔案有衝突。請解決後按「繼續」。」有衝突的檔案會標示為 `!`。

1. 開啟每則被標示的筆記。Git 已把兩個版本都放進筆記中，夾在標記行之間：
  ```text
  <<<<<<< HEAD
  伺服器上的文字
  =======
  你的文字
  >>>>>>> 你的提交
  ```
2. 編輯筆記，保留你想要的內容，刪除標記行，然後儲存。
3. 按 **繼續**。

**中止** 則會放棄，把一切恢復到拉取之前的狀態。

### 登入 {#signing-in}

如果 Washi 顯示「Git 無法登入遠端。」，表示這部電腦上的 Git 還沒有存取該儲存庫的權限。請在終端機中設定一次；之後 Washi 會使用同樣的登入資訊。以下任一種方式都可以：

- **GitHub CLI：**`gh auth login`，然後 `gh auth setup-git`。
- **SSH：**用 `ssh-keygen -t ed25519` 建立金鑰，把公開金鑰加入你的帳號（在 GitHub 上：Settings → SSH and GPG keys），並以 `git@github.com:you/notes.git` 位址進行複製。
- **憑證管理工具：**Git for Windows 和 Mac 的「鑰匙圈」會在終端機中第一次執行 `git pull` 後記住密碼或權杖。

## 在 iPhone、iPad 和 Android 上 {#on-iphone-ipad-and-android}

行動 App 不需要安裝 Git：同步功能已內建。

### 使用 GitHub 登入 {#sign-in-with-github}

1. 開啟「設定 → **備忘錄儲存位置** → **Git 儲存庫**」。
2. 點一下 **使用 GitHub 登入**，再點一下 **拷貝代碼並打開 GitHub**。
3. 在 GitHub 頁面上貼上代碼並允許存取。Washi 會等待，然後自動繼續。
4. 為筆記挑選一個儲存庫，或點一下 **新增儲存庫** 建立一個；它可以是私人的。

Washi 會把儲存庫複製到裝置上的資料夾，並把你的筆記存放在那裡。

### 任何其他 Git 伺服器 {#any-other-git-server}

選擇 **其他伺服器** 或 **手動設定**，然後填寫：

- **位址**：`https://…/notes.git` 或 `git@…:you/notes.git`。
- **分支**：留空則使用儲存庫的預設分支。
- 若是 HTTPS 位址，請填寫 **使用者名稱** 和 **存取權杖**：對儲存庫具有讀寫權限的個人存取權杖。權杖在 iPhone 和 iPad 上儲存在「鑰匙圈」中，在 Android 上則加密儲存。
- 若是 SSH 位址，需要 **SSH 金鑰**：點一下 **建立金鑰**，再點一下 **拷貝公開金鑰**，然後將其加入伺服器。在 GitHub 上是 Settings → SSH and GPG keys，或儲存庫中具有寫入權限的部署金鑰（deploy keys）。也可以點一下 **貼上私密金鑰** 來使用你已有的金鑰，如果它有密碼，也一併輸入。
- 用於提交的 **作者姓名** 和 **作者電子郵件**。

然後點一下 **複製並使用**。

### 行動裝置同步的運作方式 {#how-mobile-sync-works}

- 開啟 **自動同步** 時，Washi 會在打開時以及你離開筆記後同步。
- 「設定」中的 **同步** 按鈕可隨時同步。
- 同步會提交你的更改、取回伺服器上的更改，再傳送你的更改。
- 同步絕不會因衝突而停止。當一則筆記在兩邊都被更改時，你的版本會保留，伺服器上的版本則以 `Plan (conflict 3f2a9c1).md` 的名稱存在旁邊。比較兩者，保留你想要的內容，然後刪除副本。
- 如果伺服器的 SSH 金鑰與之前的不同，Washi 會拒絕連線並告訴你，以防你連到假冒的伺服器。

## 不使用 Git {#without-git}

- **iCloud Drive**（iPhone、iPad 和 Mac）：在 iOS 上，選擇「設定 → 備忘錄儲存位置 → **iCloud 雲碟**」。在 Mac 上，用「檔案 → 打開檔案夾」在 Washi 中開啟 iCloud Drive 資料夾。
- **任何同步資料夾**：Dropbox、OneDrive、Google Drive 或 Syncthing 資料夾，和電腦上的其他資料夾一樣都能使用。用「檔案 → 打開檔案夾」開啟它們。
