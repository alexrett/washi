<p align="center">
  <img src="assets/icon.png" width="128" alt="Washi">
</p>

<h1 align="center">Washi</h1>

<p align="center">
  A native Markdown editor that shows formatted text as you type.<br>
  Every note stays a plain <code>.md</code> file.
</p>

<p align="center">
  <a href="https://washi.malikov.tech/">Website</a> ·
  <a href="https://github.com/alexrett/washi/releases/latest">Download</a> ·
  <a href="docs/user-guide.md">User guide</a> ·
  <a href="docs/README.md">Documentation</a>
</p>

---

Washi is a free, open-source editor for Mac, Windows, Linux, iPhone, iPad
and Android. It is written in Rust on
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), with
no web view: text, tables, math and diagrams are drawn natively.

- **What you see is Markdown.** Headings, lists, tasks, quotes, tables,
  code, math and Mermaid diagrams render in place while the file stays
  Markdown. Blocks you did not touch are saved back byte for byte.
- **Nothing is lost.** Unsaved tabs survive quitting, crashes and
  `kill -9`, and come back on the next launch.
- **Plain files.** Notes are ordinary files in ordinary folders. Washi has
  no database, no account and no updater.
- **Writing tools.** Find and replace, search across a folder, wiki links,
  footnotes, spelling, word count, focus and typewriter modes, themes.
- **Export** to HTML, Word, PDF and slides, and through
  [Pandoc](https://pandoc.org) to EPUB, LaTeX, OpenDocument and RTF.
- **Assistant.** Improve, translate or summarize text with the AI
  command-line tool you already use: Claude Code, Codex, Gemini CLI or
  Ollama.
- **Git.** Commit, pull, push and sync a notes repository from the sidebar.
- **34 languages,** right-to-left scripts included.

## Install

| Platform | How |
|---|---|
| macOS 13+ (Apple silicon) | `brew install --cask alexrett/tap/washi`, or `Washi.dmg` from [Releases](https://github.com/alexrett/washi/releases/latest) |
| Windows 10+ (x64) | `winget install AlexMalikov.Washi`; `Washi-windows-x64.msi` (installer) or `Washi-windows-x64.zip` (portable) from [Releases](https://github.com/alexrett/washi/releases/latest) |
| Linux (x86_64, aarch64) | `.deb` (Debian, Ubuntu), `.rpm` (Fedora, openSUSE) or `.tar.gz` from [Releases](https://github.com/alexrett/washi/releases/latest) |
| iPhone and iPad (iOS 17+) | [App Store](https://apps.apple.com/app/id6842877409) |
| Android 12+ | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi), or `Washi-android.apk` from [Releases](https://github.com/alexrett/washi/releases/latest) |

On Linux, install a package with `sudo apt install ./Washi-linux-x86_64.deb`
or `sudo dnf install ./Washi-linux-x86_64.rpm`; the archive has an
`install.sh` that installs for your user only. Linux needs glibc 2.35 or
newer (Ubuntu 22.04, Debian 12, Fedora 36 and later).

The Windows build is not code-signed yet: SmartScreen asks you to confirm
the first time you open a downloaded file (More info → Run anyway). An
install with winget skips that question.

## Build from source

```sh
cargo run -p washi
```

CI builds with Rust 1.100.1. System libraries, tests, mobile builds and
packaging are described in [docs/building.md](docs/building.md).

## Documentation

- [User guide](docs/user-guide.md): features, shortcuts, slides.
- [Building](docs/building.md): desktop, iOS and Android builds.
- [Architecture](docs/architecture.md): crates, vendored dependencies, how
  saving and recovery work.
- [Releasing](docs/releasing.md): the release workflow and its secrets.
- [Store listings](docs/store-listings.md): screenshots and texts for the
  App Store and Google Play.
- [Contributing](CONTRIBUTING.md): bug reports, pull requests,
  translations.

## License

[Apache License 2.0](LICENSE). The editor in `crates/editor` is a fork of
[gpui-kit-markdown-editor](https://github.com/wabzqem/gpui-kit-markdown-editor)
(see its [NOTICE](crates/editor/NOTICE)). Patched copies of third-party
crates in `vendor/` keep their own licenses, listed in each crate's
`WASHI.md`.
