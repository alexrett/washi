---
title: Washi 入门：安装、打开、撰写、保存
description: 在 Mac、Windows 或 Linux 上安装 Washi，打开 Markdown 笔记文件夹，撰写第一篇笔记，并了解保存、标签页和快速打开的用法。
nav: 入门
h1: 入门
lead: 安装 Washi，打开笔记文件夹，几分钟内写好第一篇笔记。
---

## 安装 {#install}

| 系统 | 方法 |
|---|---|
| macOS 13 或更高版本 | 下载 DMG，或运行 `brew install --cask alexrett/tap/washi`。参见 [Washi Mac 版](/mac/)。 |
| Windows 10 或更高版本，64 位 | 从 [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0) 获取，运行安装程序，或使用便携版 `washi.exe`。参见 [Washi Windows 版](/windows/)。 |
| Linux（Ubuntu 22.04、Debian 12、Fedora 36 或更高版本） | 安装 `.deb` 或 `.rpm` 软件包，或解压归档文件。参见 [Washi Linux 版](/linux/)。 |
| iPhone 和 iPad，iOS 17 或更高版本 | [App Store](https://apps.apple.com/app/id6842877409)。 |
| Android 12 或更高版本 | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi)。 |

Washi 在所有平台上都免费。无需账户，没有广告，也没有跟踪。

## 打开笔记 {#open-your-notes}

Washi 直接处理磁盘上已有的文件，不需要导入任何资料库。

- **文件夹。** 文件 → 打开文件夹（<kbd>cmd-shift-o</kbd>）会在侧边栏中显示该文件夹。点按笔记即可打开。
- **单个文件。** 文件 → 打开（<kbd>cmd-o</kbd>），或把文件拖到窗口上。
- **最近使用的文件或文件夹。** 文件 → 打开最近使用。
- **在 Mac 的终端中打开。** `open -a Washi notes.md folder/` 会把文件作为标签页打开，并在侧边栏中显示文件夹。

要让 Washi 在连按两次时打开 `.md` 文件，请在询问“默认用 Washi 打开 Markdown 文件？”的横幅中点按 **设为默认**，或使用 设置 → 文件 → Markdown 文件。点按 **以后再说** 会永久隐藏该横幅，但设置中的按钮仍然保留。

## 撰写 {#write}

按 <kbd>cmd-n</kbd> 新建标签页，然后开始输入。Markdown 会在你输入时变成排版效果：

```markdown
# 购物清单

- [ ] 面包
- [x] **新鲜**牛奶
```

这里 `# ` 变成标题，`- [ ] ` 变成复选框，`**新鲜**` 变成粗体。文件中保存的仍是 Markdown，因此其他任何编辑器都能读取。可以输入的全部内容见[用 Markdown 写作](/docs/writing/)。

## 保存 {#save}

- <kbd>cmd-s</kbd> 保存。第一次保存时，Washi 会询问文件名和文件夹。
- <kbd>cmd-shift-s</kbd> 以另一个名称保存副本。
- 笔记有未保存的更改时，状态栏显示 **已编辑**；写入磁盘后显示 **已存储**。

退出应用不会丢失未保存的文字。未保存的标签页会被保留，下次启动时恢复，即使发生崩溃也不例外。

保存时，Washi 只写回你更改过的部分。你没有编辑的块逐字节保持原样，因此在其他编辑器中写的文件会保留原有风格。

如果某篇笔记在 Washi 中有未保存的编辑，同时磁盘上的文件也被更改，横幅会询问保留哪个版本：**从磁盘载入** 或 **保留我的版本**。

## 查找笔记 {#find-a-note}

- **快速打开**（<kbd>cmd-p</kbd>）：输入笔记名称的一部分，然后按 <kbd>enter</kbd>。
- **在文件夹中搜索**（<kbd>cmd-shift-f</kbd>）：在侧边栏所示文件夹的所有笔记中查找文字。
- **在笔记中查找**（<kbd>cmd-f</kbd>）：边输入边高亮所有匹配项。

## 标签页 {#tabs}

- 每篇笔记都在自己的标签页中打开。<kbd>cmd-w</kbd> 关闭标签页。
- <kbd>ctrl-tab</kbd> 和 <kbd>ctrl-shift-tab</kbd>，或 <kbd>cmd-shift-]</kbd> 和 <kbd>cmd-shift-[</kbd>，可在标签页之间切换。
- 右键点按标签页或使用“窗口”菜单，可以关闭其他标签页、右侧或左侧的标签页，或所有标签页。

## 下一步 {#next}

- [键盘快捷键](/docs/shortcuts/)
- [设置](/docs/settings/)
- [问答](/docs/faq/)
