---
title: 在 Washi 中用 Markdown 制作幻灯片
description: 把任意 Washi 笔记作为幻灯片放映：用 Marp 语法设置分页、版式、主题、图片、分栏和演讲者备注，并将幻灯片导出为 PDF。
nav: 幻灯片
h1: 幻灯片
lead: 任何笔记都能作为幻灯片放映。用 Markdown 写好，按一个键，就可以演示了。
---

## 将笔记作为幻灯片放映 {#play-a-note-as-slides}

显示 → 播放幻灯片（<kbd>cmd-alt-p</kbd>）。放映期间：

| 按键 | 操作 |
|---|---|
| <kbd>right</kbd> 或 <kbd>space</kbd> | 下一张幻灯片 |
| <kbd>left</kbd> | 上一张幻灯片 |
| <kbd>n</kbd> | 显示或隐藏演讲者备注 |
| <kbd>escape</kbd> | 结束放映 |

文件 → 导出 → 幻灯片（PDF） 会把演示文稿存储为 PDF，每页一张幻灯片。

## 幻灯片从哪里开始 {#where-slides-start}

- 单独一行的 `---` 开始一张新幻灯片。
- 没有任何 `---` 的笔记，每个 `#` 和 `##` 标题各成一张幻灯片，因此普通笔记可以直接作为幻灯片放映。
- 幻灯片上放不下的文字会自动缩小。

```markdown
# 第四季度回顾

销售与计划

---

## 做得好的地方

- 两个新市场
- 流失率降至 2%
```

## 从模板开始 {#start-from-a-template}

- 文件 → **新建演示文稿** 会打开一个展示所有版式的演示文稿。修改文字，保留你需要的部分即可。
- 格式 → **幻灯片** 会在光标处插入一种版式：标题幻灯片、项目符号、两栏、左侧图片、右侧图片、章节分隔或演讲者备注。
- [助手](/docs/assistant/)的 **转为幻灯片** 操作可以把笔记或所选内容变成演示文稿。

## 指令 {#directives}

幻灯片使用 [Marp](https://marp.app) 的语法。整个演示文稿的设置写在笔记顶部的 front matter 中：

```markdown
---
theme: gaia
paginate: true
footer: 第四季度回顾
---
```

| 指令 | 取值 | 作用 |
|---|---|---|
| `theme` | `default`、`gaia`、`uncover` | 演示文稿的外观 |
| `paginate` | `true`、`false` | 幻灯片编号 |
| `size` | `16:9`、`4:3` | 幻灯片的比例 |
| `header`、`footer` | 任意文字 | 每张幻灯片上的文字 |
| `headingDivider` | `1` 到 `6` | 在该级别或更高级别的每个标题处开始新幻灯片 |
| `backgroundColor`、`color` | CSS 颜色 | 幻灯片和文字的颜色 |
| `class` | `lead`、`invert`、`columns` | 幻灯片的版式 |

## 版式 {#layouts}

类可以改变单张幻灯片的版式。把它写在幻灯片上的 HTML 注释中：

```markdown
<!-- _class: lead -->
# 谢谢！
```

- `lead` 让幻灯片内容居中：适合标题页和章节分隔。
- `invert` 互换浅色和深色。
- `columns` 让每个小标题或块各占一栏。

带下划线的 `<!-- _class: … -->` 只作用于当前幻灯片。不带下划线的 `<!-- class: … -->` 作用于当前幻灯片及其后的所有幻灯片。

## 图片 {#pictures}

| 写法 | 效果 |
|---|---|
| `![bg](photo.jpg)` | 图片铺满幻灯片，位于文字后面 |
| `![bg contain](photo.jpg)` | 整张图片完整显示在幻灯片上 |
| `![bg left:40%](photo.jpg)` | 图片占据左侧 40%，文字位于右侧 |
| `![bg right](photo.jpg)` | 图片位于右半边 |
| `![bg vertical](a.jpg)` | 多张背景从上到下堆叠，而不是左右并排 |
| `![w:300](chart.png)` | 图片宽 300 像素 |

## 演讲者备注 {#speaker-notes}

其他 HTML 注释都是演讲者备注。它们不会显示在幻灯片上；放映时按 <kbd>n</kbd> 即可查看。

```markdown
## 价格

- 所有平台均免费

<!-- 提醒大家它是开源的。 -->
```

## 所有演示文稿的默认设置 {#defaults-for-every-deck}

设置 → 幻灯片 为未自行设置的演示文稿指定主题、深色幻灯片、尺寸、字体、幻灯片编号、页眉和页脚。页眉或页脚中的 `{title}` 会替换为笔记名称。参见[设置](/docs/settings/#slides)。
