---
title: iPhone、iPad 和 Android 版 Washi 使用指南
description: Washi 在 iPhone、iPad 和 Android 上把笔记存放在哪里，如何整理、搜索、设置格式和导出笔记，以及如何通过 iCloud Drive 或 Git 同步。
nav: 移动应用
h1: 移动应用
lead: iPhone、iPad 和 Android 版 Washi 使用与桌面应用相同的编辑器。在这里，笔记同样是普通的 Markdown 文件。
---

## 笔记存放位置 {#where-notes-are-kept}

在 设置 → **备忘录存储位置** 中选择：

| 选项 | 位置 | 适用于 |
|---|---|---|
| 在此 iPhone 上、在此 iPad 上、在此手机上或在此平板电脑上 | 设备上的一个文件夹。在 iOS 上，可以在“文件”App 的 Washi 下看到它。 | 仅在这台设备上使用的笔记 |
| iCloud 云盘（iPhone 和 iPad） | iCloud Drive 中的 Washi 文件夹 | 在 iPhone、iPad 和 Mac 上使用相同的笔记 |
| Git 仓库 | 你的仓库的克隆 | 在所有设备上使用相同的笔记，包括 Android、Windows 和 Linux |

要使用 iCloud Drive，请登录 iCloud，并在设备的“设置”中打开 iCloud 云盘。Git 的用法参见[在 iPhone、iPad 和 Android 上使用 Git](/docs/git/#on-iphone-ipad-and-android)。

## 笔记和文件夹 {#notes-and-folders}

- 轻点铅笔即可撰写新笔记。**新建文件夹** 用于创建文件夹。
- 轻点文件夹将其打开，轻点笔记进行编辑。
- 笔记或文件夹上的 **⋯** 按钮会打开它的菜单：**重新命名**、**移到文件夹**、**共享** 和 **删除**。
- 删除操作无法撤销，删除文件夹会同时删除其中的笔记。如果使用 Git，历史记录中仍保留着它们。

## 搜索 {#search}

笔记列表上的搜索栏会搜索所有文件夹：先显示笔记名称，再显示文字匹配项。

## 撰写 {#writing}

编辑器的用法与电脑上相同：输入 Markdown，它就会变成排版效果。参见[用 Markdown 写作](/docs/writing/)。

键盘上方的工具栏包含：

- 常用格式按钮，例如粗体、斜体和列表；
- **文本样式**：正文或 1 到 6 级标题；
- **插入**：表格、代码块、数学公式块、水平线、链接或剪贴板中的图片；
- 在表格中：**+ 行**、**+ 列**、**− 行** 和 **− 列**；
- 在拼错的单词上：建议、**学习拼写** 和 **忽略拼写**。

要添加图片，请先拷贝它（在“照片”中：共享 → 拷贝），然后选择 **插入 → 剪贴板中的图片**。

轻点链接或图片，然后轻点 **编辑** 进行修改，或轻点 **打开** 打开链接。

## 笔记菜单 {#a-notes-menu}

笔记顶部的菜单包含：

- **在备忘录中查找**
- **目录**：笔记中的标题；轻点某个标题即可跳转到那里。
- **Markdown 源码** 和 **格式化视图**，用于在原始 Markdown 和排版效果之间切换。
- **共享 Markdown 文件**、**导出为 PDF**、**导出为 Word** 和 **导出为 HTML**。

阅读时，笔记底部的栏会显示字数和阅读时间。

## iPad 和 Android 平板电脑 {#ipad-and-android-tablets}

- 笔记列表会一直显示在打开的笔记旁边。
- 连接硬件键盘时，Mac 的[键盘快捷键](/docs/shortcuts/)同样可用，例如在 iPad 上按 ⌘B、在 Android 上按 Ctrl+B 设置粗体。

## 设置 {#settings}

手机和平板电脑上的设置包括桌面应用中的外观、文本和输入辅助（自动闭合括号、智能标点、表情符号短代码、代码中的行号），以及笔记存放位置和 Git。各选项的作用参见[设置](/docs/settings/)。
