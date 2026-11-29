# Note Writer

Нативный WYSIWYG-редактор Markdown для macOS на Rust (GPUI). Без WebView,
без обновлятора, текст не теряется даже при `kill -9`.

## Сборка

```sh
scripts/bundle.sh
```

Собирает `dist/Note Writer.app` и `dist/NoteWriter-<версия>.dmg` (release,
подпись ad hoc). Чтобы поставить — перетащить приложение в «Программы».

`.md` по двойному клику: Finder → «Свойства» любого `.md` → «Открывать в
программе» → Note Writer → «Изменить все…».

Из терминала: `"/Applications/Note Writer.app/Contents/MacOS/note-writer" файл.md папка/` —
если приложение уже открыто, файлы уйдут в него вкладками, папка станет
корнем боковой панели.

## Разработка

```sh
scripts/dev-bundle.sh [файл.md]   # debug-сборка как .app (id app.notewriter.dev)
cargo test --workspace
cargo run -p xtask -- icon        # assets/icon.svg → assets/AppIcon.icns
```

`NOTE_WRITER_SESSION_DIR=<папка>` — отдельная сессия (и настройки рядом с
ней), чтобы не трогать рабочую.

## Устройство

| Крейт | Что делает |
|---|---|
| `crates/app` | окно, вкладки, сайдбар, меню, настройки, шорткаты, буфер обмена |
| `crates/editor` | форк `gpui-kit-markdown-editor`: блоки, формулы, превью диаграмм |
| `crates/core` | сессия (hot exit), сохранение без переформатирования, настройки, keymap, HTML → Markdown |
| `crates/render` | Mermaid (merman) и формулы (RaTeX) в SVG |
| `crates/export` | HTML, DOCX, PDF (Typst) |
| `crates/xtask` | иконка |
