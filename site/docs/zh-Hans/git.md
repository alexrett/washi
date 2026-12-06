---
title: 在 Washi 中用 Git 同步笔记（桌面版和移动版）
description: 在 Washi 中设置 Git：在 Mac、Windows 和 Linux 的侧边栏中提交、拉取、推送和同步，在 iPhone、iPad 和 Android 上通过 HTTPS 或 SSH 同步。
nav: Git 和同步
h1: Git 和同步
lead: 把笔记放在 Git 仓库中，每台电脑和手机上都会出现相同的笔记，并保留完整的历史记录。
---

Washi 没有自己的云服务。要在所有设备上使用相同的笔记，请把它们放在 Git 仓库中，例如 GitHub、GitLab 或你自己服务器上的私有仓库。在 iPhone 和 iPad 上，也可以选择 iCloud Drive。

## 在电脑上 {#on-the-computer}

### 准备工作 {#what-you-need}

Washi 运行电脑上已安装的 `git` 命令，因此你自己的 Git 设置、SSH 密钥和已保存的密码都会生效。

| 系统 | 安装 Git |
|---|---|
| macOS | 在“终端”中运行 `xcode-select --install`，或运行 `brew install git` |
| Windows | 安装 [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`、`sudo dnf install git` 或你所用发行版的软件包 |

### 设置仓库 {#set-up-a-repository}

如果你的笔记已经在仓库中，请直接跳到第 3 步。

1. 创建一个空的私有仓库，例如在 GitHub 上：点按 **New repository**，命名为 `notes`，选择 **Private**。
2. 在终端中克隆它：
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. 在 Washi 中选择 文件 → 打开文件夹（<kbd>cmd-shift-o</kbd>），然后选取该文件夹。

此时侧边栏 **文件** 标签的底部会显示 Git 面板：分支、已更改文件的数量、提交信息输入框和四个按钮。

尚未放入仓库的笔记，可以在其文件夹中运行 `git init`，再运行 `git remote add origin <address>`，将其变成仓库。

### Git 面板 {#the-git-panel}

| 按钮 | 作用 | 相当于 |
|---|---|---|
| 提交 | 把文件夹中的所有更改保存到历史记录。 | `git add -A` 和 `git commit` |
| 拉取 | 从服务器获取提交，同时保留你未提交的更改。 | `git pull --rebase --autostash` |
| 推送 | 把你的提交发送到服务器。 | `git push` |
| 同步 | 依次提交、拉取、推送，遇到第一个问题即停止。 | 以上三项 |

- **提交信息** 是可选的。不填写时，Washi 会根据文件名生成一条，例如“Update notes: Plan.md and Ideas.md”。
- 在提交信息框中按 <kbd>enter</kbd> 即可提交。
- **没有远程仓库** 时，“同步”只执行提交。
- **从未推送过的分支** 会推送到 `origin`（或唯一的远程仓库），并设置为跟踪它，与 `git push -u origin <branch>` 的效果相同。

大多数时候，你只需要 **同步** 这一个按钮：写完后按“同步”，另一台电脑在下次同步时就会获得这些笔记。

### 侧边栏中的文件字母 {#file-letters-in-the-sidebar}

| 字母 | 含义 |
|---|---|
| M | 自上次提交以来已修改 |
| A | 已添加到下一次提交 |
| U | 新文件，尚未纳入 Git |
| R | 已重新命名 |
| D | 已删除 |
| ! | 存在冲突 |

内部有更改的文件夹也会被标记。

### 冲突 {#conflicts}

如果两台电脑上更改了相同的行，“拉取”或“同步”会停止并给出提示，例如“变基已停止：1 个文件存在冲突。请解决后点按“继续”。”存在冲突的文件会标记为 `!`。

1. 打开每篇被标记的笔记。Git 已把两个版本都放在其中，用标记行隔开：
  ```text
  <<<<<<< HEAD
  来自服务器的文字
  =======
  你的文字
  >>>>>>> Your commit
  ```
2. 编辑笔记，保留你想要的内容，删除标记行，然后保存。
3. 点按 **继续**。

**中止** 则放弃合并，把一切恢复到拉取之前的状态。

### 登录 {#signing-in}

如果 Washi 提示“Git 无法登录远程仓库。”，说明这台电脑上的 Git 还没有访问该仓库的权限。请在终端中设置一次，之后 Washi 会使用同样的登录信息。以下任一方式都可以：

- **GitHub CLI：** 运行 `gh auth login`，再运行 `gh auth setup-git`。
- **SSH：** 用 `ssh-keygen -t ed25519` 生成密钥，把公钥添加到你的账户（在 GitHub 上：Settings → SSH and GPG keys），然后用 `git@github.com:you/notes.git` 形式的地址克隆。
- **凭据管理器：** 在终端中首次运行 `git pull` 后，Git for Windows 和 Mac 的钥匙串会记住密码或令牌。

## 在 iPhone、iPad 和 Android 上 {#on-iphone-ipad-and-android}

移动应用无需安装 Git：同步功能是内置的。

### 使用 GitHub 登录 {#sign-in-with-github}

1. 打开 设置 → **备忘录存储位置** → **Git 仓库**。
2. 轻点 **使用 GitHub 登录**，再轻点 **拷贝代码并打开 GitHub**。
3. 在 GitHub 页面上粘贴代码并允许访问。Washi 会等待并自动继续。
4. 选取一个用于存放笔记的仓库，或轻点 **新建仓库** 创建一个；它可以是私有的。

Washi 会把仓库克隆到设备上的一个文件夹中，并把笔记保存在那里。

### 其他 Git 服务器 {#any-other-git-server}

选择 **其他服务器** 或 **手动设置**，然后填写：

- **地址**：`https://…/notes.git` 或 `git@…:you/notes.git`。
- **分支**：留空则使用仓库的默认分支。
- 对于 HTTPS 地址，填写 **用户名** 和 **访问令牌**：对仓库具有读写权限的个人访问令牌。令牌在 iPhone 和 iPad 上保存在钥匙串中，在 Android 上加密保存。
- 对于 SSH 地址，需要 **SSH 密钥**：轻点 **创建密钥**，再轻点 **拷贝公钥**，然后把它添加到服务器。在 GitHub 上，位置是 Settings → SSH and GPG keys，或仓库中具有写权限的 deploy keys。也可以轻点 **粘贴私钥** 使用已有的密钥，如有密码一并填写。
- 用于提交的 **作者姓名** 和 **作者电子邮件**。

然后轻点 **克隆并使用**。

### 移动端同步的工作方式 {#how-mobile-sync-works}

- 打开 **自动同步** 后，Washi 会在打开时以及你离开一篇笔记后同步。
- 设置中的 **同步** 按钮可以随时同步。
- 同步会提交你的更改，获取服务器上的更改，并发送你的更改。
- 同步从不因冲突而停止。如果一篇笔记在两边都被更改，你的版本保持不变，服务器上的版本会另存在旁边，名为 `Plan (conflict 3f2a9c1).md`。比较两者，保留你想要的内容，然后删除副本。
- 如果服务器的 SSH 密钥与之前的不同，Washi 会拒绝连接并给出提示，以免你连到冒充的服务器。

## 不使用 Git {#without-git}

- **iCloud Drive**（iPhone、iPad 和 Mac）：在 iOS 上，选择 设置 → 备忘录存储位置 → **iCloud 云盘**。在 Mac 上，用 文件 → 打开文件夹 在 Washi 中打开 iCloud Drive 文件夹。
- **任何同步文件夹**：Dropbox、OneDrive、Google Drive 或 Syncthing 文件夹与电脑上的其他文件夹用法一样。用 文件 → 打开文件夹 打开它们。
