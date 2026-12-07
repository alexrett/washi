---
title: 在 Washi 中用 Markdown 写作：语法与示例
description: 在 Washi 中如何输入标题、列表、任务、表格、代码、数学公式、图表、链接、维基链接、图片、脚注和提示块，附示例。
nav: 用 Markdown 写作
h1: 用 Markdown 写作
lead: 输入 Markdown，Washi 会随之排版。文件中保存的仍是 Markdown，因此其他任何应用都能读取。
---

## 工作原理 {#how-it-works}

Washi 没有单独的预览。在行首输入 `## `，这一行会立即变成标题。输入完 `**bold**` 的结束符号后，星号消失，文字变为粗体。如果你确实想要星号，按一次 <kbd>cmd-z</kbd> 即可恢复原样文字。

你也可以用快捷键和“格式”菜单设置格式，完全不必输入 Markdown。要查看和编辑原始 Markdown，请按 <kbd>cmd-/</kbd> 进入[源代码模式](/docs/views/#source-mode)。

## 文字 {#text}

| 输入 | 效果 | 或按 |
|---|---|---|
| `**bold**` | **粗体** | <kbd>cmd-b</kbd> |
| `*italic*` | *斜体* | <kbd>cmd-i</kbd> |
| `~~struck~~` | 删除线 | <kbd>cmd-shift-x</kbd> |
| 两侧各一个反引号 | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | 高亮 | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x²（上标） | |
| `H~2~O` | H₂O（下标，需在设置中打开） | |
| `[Washi](https://washi.malikov.tech)` | 链接 | <kbd>cmd-k</kbd> |

选中文字后输入 `*`、`` ` `` 或 `~`，会用该符号包裹所选内容。括号和引号也会包裹所选内容。

<kbd>shift-enter</kbd> 在同一段落内另起一行。

## 标题 {#headings}

在行首输入一到六个 `#` 和一个空格：

```markdown
# 标题 1
## 标题 2
### 标题 3
```

或按 <kbd>cmd-1</kbd> 到 <kbd>cmd-6</kbd>。<kbd>cmd-alt-0</kbd> 将标题变回正文。标题会出现在侧边栏的“大纲”（<kbd>cmd-shift-2</kbd>）中；点按某个标题即可跳转到那里。

## 列表和任务 {#lists-and-tasks}

| 在行首输入 | 效果 |
|---|---|
| `- `、`* ` 或 `+ ` | 项目符号列表 |
| `1. ` | 编号列表 |
| `[ ] ` 或 `- [ ] ` | 未完成的任务 |
| `[x] ` | 已完成的任务 |
| `> ` | 引用 |
| `---` 再按 <kbd>enter</kbd> | 水平线 |

- <kbd>tab</kbd> 增加列表项的缩进，<kbd>shift-tab</kbd> 减少缩进。
- 在空列表项上按 <kbd>enter</kbd> 结束列表。
- 点按复选框即可勾选。
- “格式”菜单的快捷键：项目符号列表 <kbd>cmd-alt-u</kbd>，编号列表 <kbd>cmd-alt-o</kbd>，任务列表 <kbd>cmd-alt-x</kbd>，引用 <kbd>cmd-alt-q</kbd>。

## 提示块 {#alerts}

GitHub 风格的提示块是第一行带有标签的引用：

```markdown
> [!TIP]
> 按 Esc 退出打字机模式。
```

标签有 `[!NOTE]`、`[!TIP]`、`[!IMPORTANT]`、`[!WARNING]` 和 `[!CAUTION]`，每种以各自的颜色显示。

## 表格 {#tables}

输入表头行，然后按 <kbd>enter</kbd>：

```markdown
| 名称 | 价格 |
```

Washi 会生成一个带有该表头和一个空行的表格。也可以按 <kbd>cmd-alt-t</kbd> 插入表格。之后：

- <kbd>tab</kbd> 和 <kbd>shift-tab</kbd> 在单元格之间移动。在最后一个单元格中按 <kbd>tab</kbd> 会添加一行。
- <kbd>cmd-alt-up</kbd> 和 <kbd>cmd-alt-down</kbd> 在上方或下方插入行。
- <kbd>cmd-alt-left</kbd> 和 <kbd>cmd-alt-right</kbd> 在左侧或右侧插入列。
- <kbd>cmd-alt-backspace</kbd> 删除行或列。
- 行旁边或列上方的手柄会打开菜单：插入、删除和列对齐。
- <kbd>cmd-enter</kbd> 离开表格，跳到表格后面的一行。

从 Excel、Numbers 或 Google Sheets 拷贝的单元格会粘贴为表格。

## 代码 {#code}

输入三个反引号和语言名称，然后按 <kbd>enter</kbd>：

````markdown
```python
print("hello")
```
````

或按 <kbd>cmd-alt-c</kbd>。代码会按其语言着色。光标位于代码块中时，代码块角落会出现语言按钮。行号可在[设置](/docs/settings/#typing)中打开。

要离开代码块，请在其空白的最后一行按 <kbd>enter</kbd>，或在笔记末尾按下箭头键。

## 数学公式 {#math}

公式使用 LaTeX 语法，由 KaTeX 绘制：

```markdown
行内：$E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> 插入数学公式块。化学式可用 `\ce{…}`，例如 `$\ce{H2O}$`。

## 图表 {#diagrams}

Mermaid 代码块会绘制成图表：

````markdown
```mermaid
graph LR
  想法 --> 草稿 --> 完成
```
````

流程图、时序图、甘特图、饼图以及 Mermaid 的其他图表类型都可以使用。

## 链接 {#links}

- 选中文字并按 <kbd>cmd-k</kbd> 添加链接。光标位于链接中时，一个小面板会显示其地址；<kbd>cmd-k</kbd> 打开它进行编辑。
- 按住 <kbd>cmd|ctrl</kbd> 点按链接，或将光标放在链接中并按 <kbd>cmd-enter</kbd>，即可打开链接。
- 指向其他笔记的链接相对于当前笔记：`[Plan](notes/plan.md)`。`[Plan](notes/plan.md#step-2)` 会打开该笔记并定位到相应标题。`[Ideas](ideas)` 会找到 `ideas.md`。
- `[Up](#top)` 跳转到同一笔记中的标题。
- 指向其他文件的链接会用对应的应用打开这些文件。

### 维基链接 {#wiki-links}

用双方括号括起笔记名称，即可链接到文件夹中任意位置的该笔记：

```markdown
参见 [[Plan]]、[[Plan#Step 2]] 或 [[Plan|计划]]。
```

输入 `[[` 会列出文件夹中的笔记。如果没有这个名称的笔记，打开链接时会新建它。导出时，维基链接会变成普通链接。

## 图片 {#pictures}

```markdown
![键盘上的猫](assets/cat.jpg)
```

- 把图片拖放到笔记上：图片会被拷贝到笔记旁边的 `assets` 文件夹中，并插入链接。
- 也可以选择 格式 → 图片… 来挑选一张图片：它会插入到光标处，并以同样的方式拷贝到 `assets` 中。
- 点按图片可设置其大小（原始大小，或栏宽的 25% 到 100%）和描述。
- 来自网络的图片可以用 **存储到 assets** 保存到 `assets` 中，这样笔记离线也能正常显示。

## 脚注和目录 {#footnotes-and-contents}

```markdown
Washi 保存的是普通文件。[^1]

[^1]: 准确地说，是 Markdown 文件。
```

只含 `[TOC]` 的一行会显示根据标题生成的目录。

## HTML {#html}

README 文件常用的 HTML 会像在 GitHub 上一样显示：`<p align="center">`、`<img width="200">`、`<details>` 和 `<summary>`、`<kbd>`、`<b>`、`<br>`、链接和表格。`<video>`、`<audio>` 和 `<iframe>` 显示为卡片，点按即可打开。点按 HTML 块可编辑其源代码。

## 输入辅助 {#typing-help}

以下每项都可以在[设置](/docs/settings/#typing)中关闭。

| 功能 | 示例 |
|---|---|
| 自动闭合括号和引号 | `(` 会补上 `)`；`"` 会补上右引号 |
| 智能标点 | `--` 变为 —，`...` 变为 …，`"text"` 变为 “text” |
| 表情符号短代码 | `:smile:` 变为 😄；输入 `:sm` 会显示列表 |
| 拼写 | 拼错的单词下方出现红点；右键点按可查看建议 |

智能标点从不更改代码中的文字。

## 右键菜单 {#right-click-menu}

在页面任意位置右键点按，即可使用写作时需要的命令：

- 在拼错的单词上，先显示拼写建议，然后是 **学习拼写** 和 **忽略拼写**；
- 剪切、拷贝、粘贴和粘贴为纯文本；
- **格式**：粗体、斜体、删除线、高亮、行内代码和链接；
- **段落样式**：正文、标题 1 到 6、引用和列表；
- **插入**：表格、图片、代码块、数学公式块和水平线；
- **表格**（在表格中）：添加行和列，或删除光标所在的行或列。

右键点按不会移动光标：命令作用于所选内容，或插入到光标处。

## 粘贴 {#pasting}

- 从 Word、Google Docs、Pages 或网页拷贝的文字会粘贴为干净的 Markdown。
- <kbd>cmd-shift-v</kbd> 粘贴为纯文本，不带格式。
- 从 Washi 拷贝的内容在其他应用中是带格式的文字。
