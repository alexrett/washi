---
title: Washi 问答：快速解决办法和操作方法
description: Washi 常见问题快速解答：退出打字机或专注模式、找回侧边栏、查看原始 Markdown、撤销格式、查找文件、同步、导出等。
nav: 问答
h1: 问答
lead: 对最常见问题的简短回答。快捷键按你的系统显示。
faq: true
---

## 有东西不见了 {#something-disappeared}

### 标签页、侧边栏和状态栏都不见了。怎样找回来？ {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

你处于打字机模式。按 <kbd>escape</kbd> 或 <kbd>f9</kbd> 退出，或点按窗口右上角的淡色按钮。参见[打字机模式](/docs/views/#typewriter-mode)。

### 除了一个段落，其余内容都变淡了。怎样恢复？ {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

这是专注模式。按 <kbd>f8</kbd>，或选择 显示 → 专注模式。

### 侧边栏不见了。怎样重新显示？ {#the-sidebar-is-gone-how-do-i-show-it-again}

按 <kbd>cmd-\</kbd>，或选择 显示 → 显示或隐藏边栏。如果标签页也不见了，请先按 <kbd>escape</kbd>。

### 看到的是 `#`、`**` 和 `|`，而不是排版效果。怎样恢复？ {#i-see-and-instead-of-formatting-how-do-i-go-back}

这篇笔记处于源代码模式。按 <kbd>cmd-/</kbd> 即可重新看到排版效果。不是 Markdown 的文件，例如 `.txt`、`.json` 或 `.html`，总是以源代码方式打开。

### 文字突然变得很大或很小。 {#the-text-suddenly-got-very-big-or-very-small}

按 <kbd>cmd-0</kbd> 恢复实际大小。要永久更改大小，请使用 设置 → 文本大小。

### 助手面板挡住了视线。 {#the-assistant-panel-is-in-the-way}

按 <kbd>cmd-shift-a</kbd> 隐藏它。

## 撰写 {#writing}

### 我输入了 `**` 或 `#`，想把它保留为文字而不是格式。 {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

在它变成格式之后立即按 <kbd>cmd-z</kbd>：撤销一次就能准确恢复你输入的内容。

### 怎样离开代码块？ {#how-do-i-get-out-of-a-code-block}

在代码块空白的最后一行按 <kbd>enter</kbd>，或在笔记末尾按下箭头键。

### 怎样离开表格？ {#how-do-i-get-out-of-a-table}

按 <kbd>cmd-enter</kbd>。光标会移到表格后面的一行。

### 怎样结束列表？ {#how-do-i-end-a-list}

在空列表项上按 <kbd>enter</kbd>。

### 怎样换行而不开始新段落？ {#how-do-i-make-a-line-break-without-a-new-paragraph}

按 <kbd>shift-enter</kbd>。

### 怎样把标题变回正文？ {#how-do-i-turn-a-heading-back-into-normal-text}

按 <kbd>cmd-alt-0</kbd>，或选择 格式 → 段落。

### 输入时破折号和引号会自动改变。怎样停止？ {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

关闭 设置 → **智能标点**。如果想保留此功能但更换引号样式，请使用 设置 → **引号**。在发生转换后立即按 <kbd>cmd-z</kbd>，可以只撤销这一处。

### 输入一个括号会自动多出一个。怎样停止？ {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

关闭 设置 → **自动闭合括号和引号**。

### `H~2~O` 显示为删除线或纯文本。怎样得到下标？ {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

打开 设置 → **下标 ~x~**。它初始为关闭，因为 GitHub 会把单个 `~` 视为删除线。

### 怎样粘贴而不带格式？ {#how-do-i-paste-without-formatting}

按 <kbd>cmd-shift-v</kbd>。

### 单词下方有红色标记。怎样关闭拼写检查？ {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

关闭 设置 → **检查拼写**。要接受某个单词，请右键点按它并选择 **学习拼写**。

### 拼写检查在 Linux 上不起作用。 {#spell-checking-doesnt-work-on-linux}

Washi 使用系统中的 Hunspell 词典。请安装你所用语言的词典，例如 `sudo apt install hunspell-en-us hunspell-ru`，然后重新启动 Washi。

## 文件 {#files}

### 我的笔记保存在哪里？ {#where-are-my-notes-saved}

保存在你保存它们的地方：Washi 处理的是你自己文件夹中的普通 `.md` 文件。新笔记会在你第一次按 <kbd>cmd-s</kbd> 时询问保存位置。笔记从不保存在隐藏的数据库中。

### 我没保存就退出了。文字丢了吗？ {#i-quit-without-saving-is-my-text-lost}

没有。未保存的标签页会被保留，下次启动 Washi 时恢复，即使发生崩溃也不例外。

### 笔记打开期间，磁盘上的文件被更改了。怎么办？ {#a-note-changed-on-disk-while-i-had-it-open-what-now}

如果你没有未保存的编辑，Washi 会自动载入新版本。如果有，横幅会让你选择：**从磁盘载入** 使用磁盘上的文件，**保留我的版本** 保留你的编辑。

### 怎样让 Washi 在连按两次时打开 Markdown 文件？ {#how-do-i-make-washi-open-markdown-files-on-double-click}

在提供此选项的横幅中点按 **设为默认**，或前往 设置 → 文件 → Markdown 文件。

### 拖放到笔记中的图片存放在哪里？ {#where-do-pictures-go-when-i-drop-them-into-a-note}

存放在笔记旁边的 `assets` 文件夹中，笔记里会插入指向它的链接。笔记和它的图片始终放在一起。

### 不记得笔记放在哪里时，怎样找到它？ {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

在侧边栏中打开它所在的文件夹，然后按 <kbd>cmd-p</kbd> 按名称查找，或按 <kbd>cmd-shift-f</kbd> 搜索所有笔记的文字。

### 设置和快捷键存储在哪里？ {#where-are-the-settings-and-shortcuts-stored}

存储在数据文件夹中：Mac 上为 `~/Library/Application Support/dev.malikov.washi`，Windows 上为 `%APPDATA%\dev.malikov.washi`，Linux 上为 `~/.local/share/dev.malikov.washi`。参见[数据文件夹](/docs/settings/#data-folder)。

### 怎样重置所有设置？ {#how-do-i-reset-all-settings}

退出 Washi，从数据文件夹中删除 `settings.json`，然后重新启动 Washi。如果只想重置快捷键，请使用设置中“快捷键”页面上的 **全部还原**。

## 快捷键 {#shortcuts}

### 怎样更改快捷键？ {#how-do-i-change-a-shortcut}

打开 设置 → 快捷键，找到该命令，点按 **更改**，然后按下新的按键。参见[更改快捷键](/docs/shortcuts/#change-a-shortcut)。

### 某个快捷键不起作用。 {#a-shortcut-doesnt-work}

可能是其他应用先占用了它，或者 Washi 的另一个命令用了相同的按键：对于这样的按键，设置 → 快捷键 会显示“也用于”。格式快捷键在源代码模式中不起作用；按 <kbd>cmd-/</kbd> 退出源代码模式。

### 我的键盘上 F8 和 F9 不起作用。 {#f8-and-f9-dont-work-on-my-keyboard}

在许多笔记本电脑上，F 键用于控制亮度和音量。按住 Fn 再按它们，或在 设置 → 快捷键 中为“打字机模式”和“专注模式”这两个命令指定其他按键。要退出打字机模式，也可以按 <kbd>escape</kbd>。

## 同步和 Git {#sync-and-git}

### 怎样在电脑和手机上使用相同的笔记？ {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

把它们放在 Git 仓库中并使用 [Git 同步](/docs/git/)；如果只在 Apple 设备之间同步，也可以放在 iCloud Drive 中。

### 提示“未安装 Git”。怎么办？ {#git-isnt-installed-what-do-i-do}

安装 Git：在 Mac 上，在“终端”中运行 `xcode-select --install`；在 Windows 上，安装 Git for Windows；在 Linux 上，安装 `git` 软件包。

### 提示“Git 无法登录远程仓库”。怎么办？ {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

这台电脑上的 Git 还没有访问该仓库的权限。请在终端中登录一次，例如运行 `gh auth login` 和 `gh auth setup-git`，或设置 SSH 密钥。参见[登录](/docs/git/#signing-in)。

### 拉取因冲突而停止。 {#pull-stopped-with-conflicts}

打开标记为 `!` 的笔记，在 `<<<<<<<` 和 `>>>>>>>` 行之间保留你想要的文字，删除标记行，保存，然后点按 **继续**。**中止** 会取消这次拉取。

### 手机上出现了一个名为“(conflict …)”的文件。 {#my-phone-made-a-file-called-conflict}

这篇笔记在两台设备同步之前都被更改过。你的版本保留在原处，另一个版本另存在旁边。比较两者，保留你想要的内容，然后删除副本。

## 导出和幻灯片 {#export-and-slides}

### 导出为 EPUB 时提示要下载东西。 {#export-to-epub-asks-to-download-something}

EPUB、LaTeX、OpenDocument 和 RTF 需要 Pandoc，这是一个约 40 MB 的免费转换工具。Washi 只需下载一次并会保留它。PDF、Word 和 HTML 不需要 Pandoc。

### 怎样打印？ {#how-do-i-print}

选择 文件 → 打印。在 Windows 和 Linux 上，笔记会以 PDF 形式在系统的查看器中打开，请从那里打印。

### 怎样把笔记变成幻灯片？ {#how-do-i-turn-a-note-into-slides}

显示 → 播放幻灯片（<kbd>cmd-alt-p</kbd>）。含 `---` 的行用于分隔幻灯片；没有这样的行时，每个 `#` 和 `##` 标题开始一张幻灯片。参见[幻灯片](/docs/slides/)。

### 放映幻灯片时怎样查看演讲者备注？ {#how-do-i-see-my-speaker-notes-during-a-slideshow}

按 <kbd>n</kbd>。演讲者备注是幻灯片上的 HTML 注释：`<!-- like this -->`。

## 助手 {#assistant}

### 助手提示未找到助手。 {#the-assistant-says-no-assistant-was-found}

安装并登录 Claude Code、Codex、Gemini CLI 或 Ollama 中的任意一个，然后重新打开 Washi。参见[助手](/docs/assistant/)。

### Washi 会把我的笔记发送到别处吗？ {#does-washi-send-my-notes-anywhere}

只有在你使用助手时才会，而且只会以你自己的账户发送给你选择的 AI 工具。使用 Ollama 时，任何内容都不会离开电脑。Washi 本身没有服务器、账户，也不做跟踪。

### 助手的“替换”按钮不起作用。 {#the-assistants-replace-button-doesnt-work}

助手工作期间文字被更改了，或者笔记处于源代码模式。按 <kbd>cmd-/</kbd> 退出源代码模式，或拷贝回答后自己粘贴。
