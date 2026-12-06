---
title: 关于 Washi：适用于所有设备的免费 Markdown 编辑器
description: Washi 为何诞生、它的承诺、如何用 Rust 和 GPUI 构建，以及接下来的计划。在五个平台上免费，开源，不追踪。
nav: 关于
h1: 关于 Washi
lead: 这是我想给自己用的 Markdown 编辑器：在我所有的设备上都能用，免费，也不用注册任何东西。
---

## 我为什么做它 {#why}

我用了好几年 Typora，大体上很满意。后来我问自己：它是否给了我需要的一切？答案是“没有”，而且有两个原因。

- 我想在手机上也用同一个编辑器，而 Typora 没有移动应用。
- 一个许可证只能用在三台设备上。要添加新设备，就得放弃其中一台。再说了，文本编辑器凭什么要花钱？

当然，还有别的编辑器。Obsidian 很不错，但同步和发布是[付费服务](/obsidian-alternative/)。如今好像人人都写过自己的编辑器，可我试过的那些，要么收费，要么缺少我每天都要用的功能。

于是我写了 Washi。现在我每天都用它写作。

## Washi 的承诺 {#promises}

- **在所有平台上免费。** Mac、Windows、Linux、iPhone 和 iPad，以及 Android。没有试用期，没有付费版，没有许可证密钥。它不会变成商业产品。
- **你的笔记就是普通文件。** 每条笔记都是你所选文件夹中的一个 `.md` 文件。任何其他编辑器都能打开它们，今天能，二十年后也能。
- **没有账户，没有追踪。** 没有遥测，没有分析，没有广告。只有在你要求时，应用才会联网：用 Git 同步、显示笔记链接的网络图片，或者下载 Pandoc。
- **没有自动更新。** 新版本来自应用商店、Homebrew 或 GitHub，由你决定何时安装。
- **开源。** 代码在 [GitHub](https://github.com/alexrett/washi) 上。如果你不信任现成的构建，可以自己构建。

## 它能做什么 {#features}

- 边输入边呈现成品效果的 Markdown：表格、任务列表、带高亮的代码、脚注、笔记之间的链接。按一个键就能切换到源代码。
- LaTeX 公式，以及直接在笔记中绘制的 Mermaid 图表。
- 导出为 PDF、Word、HTML、EPUB 和 LaTeX。
- 使用你系统自带的拼写检查，支持你自己的语言。
- 用 Markdown 写的简单幻灯片，采用 [Marp](https://marp.app/) 的风格。
- 在桌面应用中直接使用的助手，它调用你已有的 AI 工具，例如 Claude Code、Codex、Gemini CLI 或 Ollama。Washi 没有自己的 AI 服务。
- 几乎没有干扰：几乎所有操作都有键盘快捷键，有专注模式和打字机模式，按一下键就能调整文字大小。
- 浅色和深色配色，以及你自己的主题。
- 无需手动保存。一开始输入，笔记就已保存在应用中，直到你在磁盘上为它选好位置，就像 Sublime Text 那样。
- 在多台设备上使用笔记的三种方式：
  - 通过设备上的任何应用发送笔记；
  - 把文件夹放在 iCloud Drive、Dropbox、OneDrive 或其他文件夹同步服务中；
  - 用 Git 同步。手机和平板应用内置了 Git。在电脑上，Washi 使用你已安装的 Git，并在应用中提供辅助。
- 开发中：为折叠屏 iPhone Duo 设计的布局。

所有功能都在[用户指南](/docs/)中有分步说明。

## 它是怎么做的 {#how}

Washi 用 Rust 编写，借助 [GPUI](https://www.gpui.rs/) 自己绘制界面，GPUI 也是 [Zed](https://zed.dev/) 编辑器背后的框架。它里面没有网页，所以启动快，运行也轻巧。

一套代码支持全部五个平台。GPUI 可以在 Mac、Windows 和 Linux 上运行；对于 iPhone、iPad 和 Android，Washi 使用自己的移植版本。界面已翻译成 34 种语言，这个网站也一样。

第一行代码写于 2026 年 11 月 29 日，1.0 版也在同一天发布。在第一周里，Washi 发布了 14 个版本。大部分代码是和 AI 编程助手一起写的：每个有追求的开发者迟早都要写一个文本编辑器，这就是我的那个。

每个版本都在 GitHub 的免费构建机器上为全部五个平台构建。这需要时间，所以新版本会每两到四周发布一次。

## 接下来的计划 {#next}

- 更小的应用：目前的构建中仍带有大量调试信息。
- 更快地打开大文件。
- 在每个平台上打磨细节。我的测试主要在 Mac 和 iPhone 上进行；Windows、Linux 和 Android 都能用，但还需要更多关注。
- 在各种小细节上提升整体使用感受。
- 在每个平台上增加更多自动化测试。

## 致谢 {#thanks}

没有 Zed 团队和社区以及他们的 GPUI，就不会有 Washi。它还依赖于：用于 PDF 和幻灯片的 [Typst](https://typst.app/)、用于公式的 RaTeX、用于 Mermaid 的 merman、用于文本的 cosmic-text、用于代码高亮的 syntect 和 tree-sitter、用于手机上 Git 的 libgit2、用于 EPUB 和 LaTeX 的 [Pandoc](https://pandoc.org/)，以及许多其他开源项目。

## 加入我们 {#join}

如果你认同这样的做法，欢迎加入。使用 Washi，[报告问题和想法](https://github.com/alexrett/washi/issues)，并在 [GitHub](https://github.com/alexrett/washi) 上提交修改。写作应该在任何设备上都舒适，而且免费。
