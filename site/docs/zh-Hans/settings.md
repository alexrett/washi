---
title: Washi 设置：逐项说明，附示例
description: Washi 的每项设置、默认值及其作用：主题、字体、文本大小、栏宽、输入辅助、引号、幻灯片、助手和文件。
nav: 设置
h1: 设置
lead: Washi 设置中的每个选项、初始值及其作用。
---

按 <kbd>cmd-,</kbd> 打开设置，或在 Mac 上从 Washi 菜单、在 Windows 和 Linux 上从 ☰ 菜单打开。更改会立即生效，没有“存储”按钮。设置有两个页面：**通用**（本页介绍）和 **快捷键**（见[键盘快捷键](/docs/shortcuts/#change-a-shortcut)）。

## 外观 {#appearance}

| 设置 | 默认值 | 作用 |
|---|---|---|
| 主题 | 系统 | **系统** 跟随电脑的浅色或深色模式。**浅色** 和 **深色** 则固定使用其中一种。themes 文件夹中的自定主题也会出现在这里。 |
| 语言 | 系统 | 菜单和提示信息的语言。Washi 支持 34 种语言。 |

<kbd>cmd-shift-l</kbd> 随时在浅色和深色之间切换。要制作自己的主题，请参见[自定主题](/docs/views/#custom-themes)。

## 文本 {#text}

| 设置 | 默认值 | 作用 |
|---|---|---|
| 正文字体 | 系统 | 笔记正文的字体。可以是电脑上安装的任何字体。 |
| 代码字体 | 系统等宽字体 | 代码块、行内代码和源代码模式的字体。 |
| 文本大小 | 16 | 缩放为 100% 时的文字大小，单位为点，范围 10 到 32。 |
| 栏宽 | 48 | 文字栏的宽度，单位为 em，范围 30 到 120。1 em 约容纳两个西文字符，因此 48 时一行约 96 个西文字符。 |

示例：文本大小设为 18、栏宽设为 40 时，文字更大、行更短，在大屏幕上更易阅读。缩放（<kbd>cmd-=</kbd>、<kbd>cmd--</kbd>、<kbd>cmd-0</kbd>）只临时改变笔记的大小，不会更改这些设置。

## 输入 {#typing}

| 设置 | 默认值 | 作用 | 示例 |
|---|---|---|---|
| 代码块中的行号 | 关 | 为每个代码块的各行编号。 | |
| 上标 ^x^ | 开 | 两个脱字符之间的文字显示为上标。导出时写为 `<sup>`。 | `x^2^` → x² |
| 下标 ~x~ | 关 | 两个单波浪号之间的文字显示为下标。初始为关闭，因为 GitHub 会把单个 `~` 视为删除线。 | `H~2~O` → H₂O |
| 自动闭合括号和引号 | 开 | 输入左括号或左引号时自动补上右半边。选中文字时会将其包裹，而 `*`、`` ` `` 和 `~` 会为其设置格式。 | `(` → `()` |
| 智能标点 | 开 | 把打字机式符号转换为印刷用符号。代码中从不转换。 | `--` → —，`...` → …，`it's` → it’s |
| 引号 | 按语言 | 智能标点输入的引号样式。 | 见下文 |
| 表情符号短代码 | 开 | 把冒号之间的代码转换为表情符号，并在输入时显示列表。 | `:tada:` → 🎉 |
| 检查拼写 | 开 | 在拼错的单词下方显示红点。右键点按可查看建议，或选择 **学习拼写** 或 **忽略拼写**。 | |

### 引号 {#quotes}

| 选项 | 输入 `"quote"` 得到 |
|---|---|
| 按语言 | Washi 界面语言所用的引号，见下方列表 |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| 直引号 | "quote"，保持不变 |

**按语言** 跟随 Washi 菜单的语言（设置 → 语言），而不是笔记的语言。俄语、乌克兰语、法语、西班牙语、意大利语、葡萄牙语、加泰罗尼亚语、希腊语、挪威语、阿拉伯语、波斯语和越南语使用 « »。德语、捷克语、斯洛伐克语、波兰语、罗马尼亚语、克罗地亚语、匈牙利语、丹麦语、保加利亚语和立陶宛语使用 „ “。其他所有语言使用 “ ”。

### 拼写词典 {#spelling-dictionaries}

- **macOS** 使用 Mac 自带的词典。你学习的单词会与其他 Mac 应用共享。
- **Windows** 使用 Windows 自带的拼写检查器，适用于在 Windows 设置中添加的语言。
- **Linux** 使用 `/usr/share/hunspell` 及类似文件夹中的 Hunspell 词典。请安装你所用语言的词典，例如 `sudo apt install hunspell-de-de` 或 `sudo dnf install hunspell-de`。

每种文字系统都按其自身的语言检查，因此一篇笔记中的俄语和英语都会被检查。

## 幻灯片 {#slides}

所有幻灯片放映的默认设置。演示文稿在其 front matter 中的设置优先。参见[幻灯片](/docs/slides/)。

| 设置 | 默认值 | 作用 |
|---|---|---|
| 主题 | 经典 | **经典**、**暖色（Gaia）** 或 **居中（Uncover）**：Marp 的三种主题。 |
| 深色幻灯片 | 关 | 深色幻灯片上的浅色文字。此时带有 `invert` 类的幻灯片会变为浅色。 |
| 尺寸 | 16:9 | 16:9 或 4:3。 |
| 幻灯片字体 | 与正文相同 | 仅用于幻灯片的字体。 |
| 幻灯片编号 | 开 | 每张幻灯片角落的编号。 |
| 页眉 | 空 | 每张幻灯片顶部的文字。`{title}` 会替换为笔记名称。 |
| 页脚 | 空 | 每张幻灯片底部的文字，`{title}` 的用法与页眉相同。 |

示例：在名为 `Q4 review.md` 的笔记中把页脚设为 `{title} · ACME`，每张幻灯片上会显示“Q4 review · ACME”。

## 助手 {#assistant}

| 设置 | 默认值 | 作用 |
|---|---|---|
| 助手 | 自动 | 使用哪个 AI 工具：Claude Code、Codex、Gemini CLI 或 Ollama。**自动** 会选用在电脑上找到的第一个。 |
| … 的模型 | 空 | 该工具使用的模型名称。留空则使用该工具自己的默认模型。 |

你的文字只会发送给你选择的工具。参见[助手](/docs/assistant/)。

## 文件 {#files}

| 设置 | 作用 |
|---|---|
| Markdown 文件 | 显示 Washi 是否会在连按两次时打开 `.md` 文件，并提供一个按钮将其设为默认应用。仅在 Washi 能检查此项的系统上显示。 |
| Pandoc | 显示是否已安装 Pandoc，并提供下载按钮。只有导出 EPUB、LaTeX、OpenDocument 和 RTF 时才需要 Pandoc。 |

## 数据文件夹 {#data-folder}

设置、快捷键、自定主题和未保存的标签页都保存在同一个文件夹中：

| 系统 | 文件夹 |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

其中包含：

- `settings.json`：本页介绍的设置。
- `keymap.json`：你自己的快捷键。参见 [keymap.json](/docs/shortcuts/#keymapjson)。
- `themes/`：自定主题。

要恢复为默认设置，请退出 Washi 并删除 `settings.json`。如果该文件无法读取，Washi 会以默认设置启动，并把损坏的文件保留为 `settings.json.bad`。

### settings.json {#settingsjson}

Washi 关闭时，可以手动编辑此文件。每个键都是可选的：

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`：`"system"`、`"light"`、`"dark"` 或某个自定主题的名称。
- `quotes`：`"auto"`、`"curly"`、`"guillemets"`、`"low"` 或 `"straight"`。
- `font_family`、`mono_font_family`、`language`、`ai_provider`：`null` 表示由系统决定或“自动”。
- `offer_default_app`：`false` 会隐藏询问是否用 Washi 打开 Markdown 文件的横幅。

### 用于测试的独立设置 {#separate-settings-for-testing}

把环境变量 `WASHI_SESSION_DIR` 设为另一个文件夹，即可让 Washi 使用独立的设置和未保存标签页运行，例如在不影响自己设置的情况下试用新版本：

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
