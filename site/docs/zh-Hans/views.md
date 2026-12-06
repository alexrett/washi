---
title: Washi 视图：源代码、专注和打字机模式，主题
description: Washi 中的源代码模式、专注模式、打字机模式、侧边栏、缩放和状态栏如何使用，以及如何制作自定颜色主题。
nav: 视图和主题
h1: 视图和主题
lead: 查看笔记的多种方式：带排版或原始文本，周围有全部界面或什么都没有，浅色或深色。
---

## 窗口 {#the-window}

- **标签页** 位于顶部：每篇打开的笔记一个。
- **侧边栏** 位于左侧，有三个标签：**文件**（<kbd>cmd-shift-1</kbd>）、**大纲**（<kbd>cmd-shift-2</kbd>）和 **搜索**（<kbd>cmd-shift-f</kbd>）。<kbd>cmd-\</kbd> 显示或隐藏侧边栏。拖移它的边缘可改变宽度。
- **笔记** 位于中间，所在栏的宽度由[栏宽](/docs/settings/#text)设置决定。
- **状态栏** 位于底部：显示笔记是否已保存，它的字词数、字符数、句子数和阅读时间，以及源代码模式、打字机模式、主题和助手的按钮。
- **助手** 打开时位于右侧（<kbd>cmd-shift-a</kbd>）。

## 源代码模式 {#source-mode}

<kbd>cmd-/</kbd> 将笔记显示为原始 Markdown，每个 `#`、`*` 和 `|` 都可见。再按一次即回到排版视图。源代码模式打开时，状态栏显示 **源代码**。

源代码模式按标签页分别设置：其他笔记仍保持排版视图。格式快捷键和“格式”菜单只在排版视图中可用。

不是 Markdown 的文件，例如 HTML、JSON 或程序源代码，总是以源代码模式打开。Washi 绝不会把它们改写成 Markdown。

## 打字机模式 {#typewriter-mode}

<kbd>f9</kbd> 打开或关闭打字机模式。它也位于 显示 → 打字机模式，状态栏中也有对应按钮。

在打字机模式下：

- 你正在输入的那一行始终停在窗口中央，就像在打字机上一样；
- 标签页、侧边栏、状态栏和助手都会隐藏，只留下文字。

> **要恢复所有界面，请再按一次 F9。** 在 Mac 上，菜单栏中的 显示 → 打字机模式 也可以。在 Windows 和 Linux 上，菜单会与标签页一起隐藏，因此要用 F9 退出。

## 专注模式 {#focus-mode}

<kbd>f8</kbd> 会让除正在撰写的段落以外的所有段落变暗。再按一次即可恢复其余内容。它也位于 显示 → 专注模式。

专注模式和打字机模式可以同时使用：两者都打开后，页面上只剩中间一个明亮的段落。

## 缩放 {#zoom}

| 操作 | 快捷键 |
|---|---|
| 放大 | <kbd>cmd-=</kbd> |
| 缩小 | <kbd>cmd--</kbd> |
| 实际大小 | <kbd>cmd-0</kbd> |

缩放只改变笔记：标签页和侧边栏保持原来的大小。要长期更改，请设置[文本大小](/docs/settings/#text)。

## 浅色和深色 {#light-and-dark}

<kbd>cmd-shift-l</kbd> 或状态栏中的太阳月亮按钮可在浅色和深色主题之间切换。要跟随系统或始终使用其中一种，请在 设置 → 主题 中选择。

## 自定主题 {#custom-themes}

主题是[数据文件夹](/docs/settings/#data-folder)中 `themes` 文件夹里的 JSON 文件。Washi 运行时会读取该文件夹：把文件保存到那里，其中的主题就会出现在 设置 → 主题 中。

可以从源代码中的示例 [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json) 开始。一个文件包含一组主题：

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

- `mode` 为 `light` 或 `dark`。
- `colors` 接受十六进制颜色；像 `#C2410C33` 这样的八位颜色是半透明的。
- 未指定的颜色使用该模式的默认颜色。
- 示例文件列出了所有颜色名称，从 `title_bar.background` 到 `primary.background`。

## 拼写 {#spelling}

拼错的单词下方会出现红点。右键点按它可查看建议，或选择 **学习拼写** 或 **忽略拼写**。要关闭此功能，请使用 设置 → [检查拼写](/docs/settings/#typing)。
