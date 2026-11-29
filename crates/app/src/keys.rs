//! Shortcuts: defaults, user overrides from `keymap.json`, and the menus
//! that show them.
//!
//! At startup every binding (gpui-kit's, the editor's, ours) is snapshotted
//! as the defaults. Applying the overrides rebuilds the keymap from that
//! snapshot: an overridden action loses its default bindings and gets the
//! user's, in the same key context (so an editor action stays an editor
//! action). The menus are rebuilt after, so they show the new shortcuts.

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::SystemTime;

use gpui_kit::*;
use note_core::keymap::{Overrides, conflicts, pretty};

use crate::actions::*;

/// A command the user can rebind, with its menu-style label.
pub struct Command {
    pub action: &'static str,
    pub label: &'static str,
}

pub struct Group {
    pub title: &'static str,
    pub commands: &'static [Command],
}

macro_rules! cmd {
    ($action:literal, $label:literal) => {
        Command { action: $action, label: $label }
    };
}

/// Everything shown in the shortcut settings, in menu order.
pub const GROUPS: &[Group] = &[
    Group {
        title: "Файл",
        commands: &[
            cmd!("note_writer::NewFile", "Новая вкладка"),
            cmd!("note_writer::Open", "Открыть…"),
            cmd!("note_writer::OpenFolder", "Открыть папку…"),
            cmd!("note_writer::Save", "Сохранить"),
            cmd!("note_writer::SaveAs", "Сохранить как…"),
            cmd!("note_writer::CloseTab", "Закрыть вкладку"),
            cmd!("note_writer::ExportHtml", "Экспорт в HTML…"),
            cmd!("note_writer::ExportDocx", "Экспорт в Word…"),
            cmd!("note_writer::ExportPdf", "Экспорт в PDF…"),
            cmd!("note_writer::OpenSettings", "Настройки"),
            cmd!("note_writer::Quit", "Выйти"),
        ],
    },
    Group {
        title: "Правка",
        commands: &[
            cmd!("note_writer::Undo", "Отменить"),
            cmd!("note_writer::Redo", "Повторить"),
            cmd!("note_writer::Cut", "Вырезать"),
            cmd!("note_writer::Copy", "Копировать"),
            cmd!("note_writer::Paste", "Вставить"),
            cmd!("note_writer::PastePlain", "Вставить без форматирования"),
            cmd!("note_writer::SelectAll", "Выделить всё"),
        ],
    },
    Group {
        title: "Формат",
        commands: &[
            cmd!("block_editor::ToggleBold", "Жирный"),
            cmd!("block_editor::ToggleItalic", "Курсив"),
            cmd!("note_writer::Strikethrough", "Зачёркнутый"),
            cmd!("note_writer::Highlight", "Выделение цветом"),
            cmd!("block_editor::ToggleCode", "Код в строке"),
            cmd!("block_editor::EditLink", "Ссылка"),
            cmd!("block_editor::NormalText", "Обычный текст"),
            cmd!("note_writer::Heading1", "Заголовок 1"),
            cmd!("note_writer::Heading2", "Заголовок 2"),
            cmd!("note_writer::Heading3", "Заголовок 3"),
            cmd!("note_writer::Heading4", "Заголовок 4"),
            cmd!("note_writer::Heading5", "Заголовок 5"),
            cmd!("note_writer::Heading6", "Заголовок 6"),
            cmd!("note_writer::Quote", "Цитата"),
            cmd!("note_writer::BulletList", "Маркированный список"),
            cmd!("note_writer::NumberedList", "Нумерованный список"),
            cmd!("note_writer::TaskList", "Список задач"),
            cmd!("note_writer::CodeBlock", "Блок кода"),
            cmd!("note_writer::MathBlock", "Блок формулы"),
            cmd!("note_writer::InsertTable", "Таблица"),
            cmd!("note_writer::HorizontalRule", "Горизонтальная линия"),
        ],
    },
    Group {
        title: "Вид",
        commands: &[
            cmd!("note_writer::ToggleSource", "Режим исходника"),
            cmd!("note_writer::ToggleTypewriter", "Режим пишущей машинки"),
            cmd!("note_writer::ToggleSidebar", "Боковая панель"),
            cmd!("note_writer::ShowFiles", "Файлы"),
            cmd!("note_writer::ShowOutline", "Оглавление"),
            cmd!("note_writer::ZoomIn", "Крупнее"),
            cmd!("note_writer::ZoomOut", "Мельче"),
            cmd!("note_writer::ZoomReset", "Реальный размер"),
            cmd!("note_writer::ToggleTheme", "Светлая / тёмная тема"),
            cmd!("note_writer::NextTab", "Следующая вкладка"),
            cmd!("note_writer::PrevTab", "Предыдущая вкладка"),
        ],
    },
];

/// Our default bindings (the editor and gpui-kit bind their own).
pub fn default_bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-n", NewFile, None),
        KeyBinding::new("cmd-t", NewFile, None),
        KeyBinding::new("cmd-o", Open, None),
        KeyBinding::new("cmd-shift-o", OpenFolder, None),
        KeyBinding::new("cmd-s", Save, None),
        KeyBinding::new("cmd-shift-s", SaveAs, None),
        KeyBinding::new("cmd-w", CloseTab, None),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("cmd-shift-]", NextTab, None),
        KeyBinding::new("cmd-shift-[", PrevTab, None),
        KeyBinding::new("ctrl-tab", NextTab, None),
        KeyBinding::new("ctrl-shift-tab", PrevTab, None),
        KeyBinding::new("cmd-\\", ToggleSidebar, None),
        KeyBinding::new("cmd-shift-1", ShowFiles, None),
        KeyBinding::new("cmd-shift-2", ShowOutline, None),
        KeyBinding::new("cmd-=", ZoomIn, None),
        KeyBinding::new("cmd-+", ZoomIn, None),
        KeyBinding::new("cmd--", ZoomOut, None),
        KeyBinding::new("cmd-0", ZoomReset, None),
        KeyBinding::new("cmd-shift-l", ToggleTheme, None),
        KeyBinding::new("cmd-/", ToggleSource, None),
        KeyBinding::new("f9", ToggleTypewriter, None),
        // Edit: the editors' own bindings in their key contexts win; these
        // show the shortcuts in the menu and act where nothing else does.
        KeyBinding::new("cmd-z", Undo, None),
        KeyBinding::new("cmd-shift-z", Redo, None),
        KeyBinding::new("cmd-x", Cut, None),
        KeyBinding::new("cmd-c", Copy, None),
        KeyBinding::new("cmd-v", Paste, None),
        KeyBinding::new("cmd-shift-v", PastePlain, None),
        KeyBinding::new("cmd-a", SelectAll, None),
        // Format, Typora-style.
        KeyBinding::new("cmd-1", Heading1, None),
        KeyBinding::new("cmd-2", Heading2, None),
        KeyBinding::new("cmd-3", Heading3, None),
        KeyBinding::new("cmd-4", Heading4, None),
        KeyBinding::new("cmd-5", Heading5, None),
        KeyBinding::new("cmd-6", Heading6, None),
        KeyBinding::new("alt-cmd-q", Quote, None),
        KeyBinding::new("alt-cmd-u", BulletList, None),
        KeyBinding::new("alt-cmd-o", NumberedList, None),
        KeyBinding::new("alt-cmd-x", TaskList, None),
        KeyBinding::new("alt-cmd-c", CodeBlock, None),
        KeyBinding::new("alt-cmd-b", MathBlock, None),
        KeyBinding::new("alt-cmd-t", InsertTable, None),
        KeyBinding::new("cmd-shift-x", Strikethrough, None),
        KeyBinding::new("cmd-shift-h", Highlight, None),
        KeyBinding::new("cmd-shift-e", ExportPdf, None),
    ]
}

pub fn menus(cx: &App) -> Vec<Menu> {
    let editor_action = |name: &str| -> Box<dyn Action> {
        cx.build_action(name, None).unwrap_or_else(|_| Box::new(NoAction))
    };
    let item = |label: &str, action: Box<dyn Action>| MenuItem::Action {
        name: label.to_string().into(),
        action,
        os_action: None,
        checked: false,
        disabled: false,
    };
    let os_item = |label: &str, action: Box<dyn Action>, os: OsAction| MenuItem::Action {
        name: label.to_string().into(),
        action,
        os_action: Some(os),
        checked: false,
        disabled: false,
    };
    vec![
        Menu::new("Note Writer").items([
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("Quit Note Writer", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("New Tab", NewFile),
            MenuItem::action("Open…", Open),
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::separator(),
            MenuItem::action("Save", Save),
            MenuItem::action("Save As…", SaveAs),
            MenuItem::submenu(Menu::new("Export").items([
                MenuItem::action("HTML…", ExportHtml),
                MenuItem::action("Word (.docx)…", ExportDocx),
                MenuItem::action("PDF…", ExportPdf),
            ])),
            MenuItem::separator(),
            MenuItem::action("Close Tab", CloseTab),
        ]),
        Menu::new("Edit").items([
            os_item("Undo", Box::new(Undo), OsAction::Undo),
            os_item("Redo", Box::new(Redo), OsAction::Redo),
            MenuItem::separator(),
            os_item("Cut", Box::new(Cut), OsAction::Cut),
            os_item("Copy", Box::new(Copy), OsAction::Copy),
            os_item("Paste", Box::new(Paste), OsAction::Paste),
            MenuItem::action("Paste as Plain Text", PastePlain),
            os_item("Select All", Box::new(SelectAll), OsAction::SelectAll),
        ]),
        Menu::new("Format").items([
            item("Bold", editor_action("block_editor::ToggleBold")),
            item("Italic", editor_action("block_editor::ToggleItalic")),
            MenuItem::action("Strikethrough", Strikethrough),
            MenuItem::action("Highlight", Highlight),
            item("Inline Code", editor_action("block_editor::ToggleCode")),
            item("Link…", editor_action("block_editor::EditLink")),
            MenuItem::separator(),
            item("Paragraph", editor_action("block_editor::NormalText")),
            MenuItem::action("Heading 1", Heading1),
            MenuItem::action("Heading 2", Heading2),
            MenuItem::action("Heading 3", Heading3),
            MenuItem::action("Heading 4", Heading4),
            MenuItem::action("Heading 5", Heading5),
            MenuItem::action("Heading 6", Heading6),
            MenuItem::separator(),
            MenuItem::action("Quote", Quote),
            MenuItem::action("Bulleted List", BulletList),
            MenuItem::action("Numbered List", NumberedList),
            MenuItem::action("Task List", TaskList),
            MenuItem::separator(),
            MenuItem::action("Code Block", CodeBlock),
            MenuItem::action("Math Block", MathBlock),
            MenuItem::action("Table", InsertTable),
            MenuItem::action("Horizontal Rule", HorizontalRule),
        ]),
        Menu::new("View").items([
            MenuItem::action("Source Mode", ToggleSource),
            MenuItem::action("Typewriter Mode", ToggleTypewriter),
            MenuItem::separator(),
            MenuItem::action("Toggle Sidebar", ToggleSidebar),
            MenuItem::action("Files", ShowFiles),
            MenuItem::action("Outline", ShowOutline),
            MenuItem::separator(),
            MenuItem::action("Zoom In", ZoomIn),
            MenuItem::action("Zoom Out", ZoomOut),
            MenuItem::action("Actual Size", ZoomReset),
            MenuItem::separator(),
            MenuItem::action("Toggle Dark Theme", ToggleTheme),
        ]),
        Menu::new("Window").items([
            MenuItem::action("Next Tab", NextTab),
            MenuItem::action("Previous Tab", PrevTab),
        ]),
    ]
}

pub struct Keymap {
    defaults: Vec<KeyBinding>,
    path: PathBuf,
    loaded_at: Option<SystemTime>,
    /// Problems from the last apply (unknown actions, bad keystrokes).
    pub errors: Vec<String>,
}

impl Global for Keymap {}

impl Keymap {
    /// Call once, after every default binding is in place.
    pub fn init(path: PathBuf, cx: &mut App) {
        let defaults: Vec<KeyBinding> = cx.key_bindings().borrow().bindings().cloned().collect();
        cx.set_global(Keymap {
            defaults,
            path,
            loaded_at: None,
            errors: Vec::new(),
        });
        Self::apply(cx);
    }

    pub fn overrides(cx: &App) -> Overrides {
        Overrides::load(&cx.global::<Keymap>().path)
    }

    /// Change the overrides, save them and apply them.
    pub fn update(cx: &mut App, change: impl FnOnce(&mut Overrides)) {
        let path = cx.global::<Keymap>().path.clone();
        let mut overrides = Overrides::load(&path);
        change(&mut overrides);
        if let Err(e) = overrides.save(&path) {
            eprintln!("note-writer: cannot save keymap: {e}");
        }
        Self::apply(cx);
    }

    /// Re-apply if `keymap.json` was edited outside the app.
    pub fn reload_if_changed(cx: &mut App) {
        let this = cx.global::<Keymap>();
        let modified = std::fs::metadata(&this.path).and_then(|m| m.modified()).ok();
        if modified != this.loaded_at {
            Self::apply(cx);
        }
    }

    pub fn apply(cx: &mut App) {
        let this = cx.global::<Keymap>();
        let overrides = Overrides::load(&this.path);
        let loaded_at = std::fs::metadata(&this.path).and_then(|m| m.modified()).ok();
        let mut bindings = Vec::new();
        let mut contexts: HashMap<String, Option<Rc<KeyBindingContextPredicate>>> = HashMap::new();
        for binding in &this.defaults {
            let name = binding.action().name();
            if overrides.get(name).is_some() {
                contexts.entry(name.to_string()).or_insert_with(|| binding.predicate());
            } else {
                bindings.push(binding.clone());
            }
        }
        let mut errors = Vec::new();
        for (name, binding) in &overrides.0 {
            let Ok(action) = cx.build_action(name, None) else {
                errors.push(format!("неизвестная команда {name}"));
                continue;
            };
            let context = contexts.get(name).cloned().flatten();
            for keys in binding.as_ref().map(|b| b.keystrokes()).unwrap_or_default() {
                match KeyBinding::load(&keys, action.boxed_clone(), context.clone(), false, None, cx) {
                    Ok(b) => bindings.push(b),
                    Err(_) => errors.push(format!("{name}: не понял сочетание «{keys}»")),
                }
            }
        }
        cx.clear_key_bindings();
        cx.bind_keys(bindings);
        let menus = menus(cx);
        cx.set_menus(menus);
        let this = cx.global_mut::<Keymap>();
        this.loaded_at = loaded_at;
        this.errors = errors;
        cx.refresh_windows();
    }

    /// The current shortcuts of an action, in keymap syntax.
    pub fn shortcuts(action: &str, cx: &App) -> Vec<String> {
        let os = cx.platform_info().os;
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        let mut out: Vec<String> = keymap
            .bindings()
            .filter(|b| b.action().name() == action)
            .map(|b| {
                b.keystrokes()
                    .iter()
                    .map(|k| k.inner().unparse(os))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        out.dedup();
        out
    }

    /// Shortcuts shared by more than one listed command: keystroke → labels.
    pub fn conflicts(cx: &App) -> HashMap<String, Vec<String>> {
        let mut pairs: Vec<(String, String)> = Vec::new();
        for group in GROUPS {
            for command in group.commands {
                for keys in Self::shortcuts(command.action, cx) {
                    pairs.push((command.label.to_string(), keys));
                }
            }
        }
        conflicts(pairs.iter().map(|(a, k)| (a.as_str(), k.as_str())))
    }
}

/// Shortcuts as the menus show them: `⇧⌘S, F2`.
pub fn pretty_list(keys: &[String]) -> String {
    keys.iter().map(|k| pretty(k)).collect::<Vec<_>>().join(", ")
}
