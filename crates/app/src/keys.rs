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

use l10n::{t, tf};

use crate::APP_NAME;
use crate::actions::*;

/// A command the user can rebind, with its label's text key (and the
/// heading level, for "Heading {n}").
pub struct Command {
    pub action: &'static str,
    key: &'static str,
    n: Option<u8>,
}

impl Command {
    pub fn label(&self) -> String {
        match self.n {
            Some(n) => tf(self.key, &[("n", &n)]),
            None => t(self.key).to_string(),
        }
    }
}

pub struct Group {
    title: &'static str,
    pub commands: &'static [Command],
}

impl Group {
    pub fn title(&self) -> &'static str {
        t(self.title)
    }
}

macro_rules! cmd {
    ($action:literal, $key:literal) => {
        Command { action: $action, key: $key, n: None }
    };
    ($action:literal, $key:literal, $n:literal) => {
        Command { action: $action, key: $key, n: Some($n) }
    };
}

/// Everything shown in the shortcut settings, in menu order.
pub const GROUPS: &[Group] = &[
    Group {
        title: "menu.file",
        commands: &[
            cmd!("washi::NewFile", "menu.file.new_tab"),
            cmd!("washi::NewWindow", "menu.file.new_window"),
            cmd!("washi::NewPresentation", "menu.file.new_presentation"),
            cmd!("washi::Open", "menu.file.open"),
            cmd!("washi::QuickOpen", "menu.file.quick_open"),
            cmd!("washi::OpenFolder", "menu.file.open_folder"),
            cmd!("washi::CloseFolder", "menu.file.close_folder"),
            cmd!("washi::CloneRepository", "menu.file.clone_repo"),
            cmd!("washi::Save", "menu.file.save"),
            cmd!("washi::SaveAs", "menu.file.save_as"),
            cmd!("washi::CloseTab", "menu.file.close_tab"),
            cmd!("washi::CloseOtherTabs", "menu.tab.close_others"),
            cmd!("washi::CloseTabsToRight", "menu.tab.close_right"),
            cmd!("washi::CloseTabsToLeft", "menu.tab.close_left"),
            cmd!("washi::CloseAllTabs", "menu.tab.close_all"),
            cmd!("washi::CloseWindow", "menu.window.close_window"),
            cmd!("washi::MoveTabToNewWindow", "menu.window.move_tab_to_new_window"),
            cmd!("washi::ExportHtml", "command.export_html"),
            cmd!("washi::ExportDocx", "command.export_docx"),
            cmd!("washi::ExportPdf", "command.export_pdf"),
            cmd!("washi::ExportSlides", "command.export_slides"),
            cmd!("washi::Share", "menu.file.share"),
            cmd!("washi::Print", "menu.file.print"),
            cmd!("washi::OpenSettings", "command.settings"),
            cmd!("washi::Quit", "command.quit"),
        ],
    },
    Group {
        title: "menu.edit",
        commands: &[
            cmd!("washi::Undo", "menu.edit.undo"),
            cmd!("washi::Redo", "menu.edit.redo"),
            cmd!("washi::Cut", "menu.edit.cut"),
            cmd!("washi::Copy", "menu.edit.copy"),
            cmd!("washi::Paste", "menu.edit.paste"),
            cmd!("washi::PastePlain", "menu.edit.paste_plain"),
            cmd!("washi::SelectAll", "menu.edit.select_all"),
            cmd!("washi::Find", "menu.edit.find"),
            cmd!("washi::FindReplace", "menu.edit.find_replace"),
            cmd!("washi::FindNext", "menu.edit.find_next"),
            cmd!("washi::FindPrevious", "menu.edit.find_previous"),
            cmd!("washi::SearchFolder", "menu.edit.search_folder"),
        ],
    },
    Group {
        title: "menu.format",
        commands: &[
            cmd!("block_editor::ToggleBold", "menu.format.bold"),
            cmd!("block_editor::ToggleItalic", "menu.format.italic"),
            cmd!("washi::Strikethrough", "menu.format.strikethrough"),
            cmd!("washi::Highlight", "menu.format.highlight"),
            cmd!("block_editor::ToggleCode", "menu.format.inline_code"),
            cmd!("block_editor::EditLink", "menu.format.link"),
            cmd!("washi::OpenLink", "menu.format.open_link"),
            cmd!("block_editor::NormalText", "menu.format.paragraph"),
            cmd!("washi::Heading1", "menu.format.heading", 1),
            cmd!("washi::Heading2", "menu.format.heading", 2),
            cmd!("washi::Heading3", "menu.format.heading", 3),
            cmd!("washi::Heading4", "menu.format.heading", 4),
            cmd!("washi::Heading5", "menu.format.heading", 5),
            cmd!("washi::Heading6", "menu.format.heading", 6),
            cmd!("washi::Quote", "menu.format.quote"),
            cmd!("washi::BulletList", "menu.format.bullet_list"),
            cmd!("washi::NumberedList", "menu.format.numbered_list"),
            cmd!("washi::TaskList", "menu.format.task_list"),
            cmd!("washi::CodeBlock", "menu.format.code_block"),
            cmd!("washi::MathBlock", "menu.format.math_block"),
            cmd!("washi::InsertTable", "menu.format.table"),
            cmd!("washi::InsertPicture", "menu.format.picture"),
            cmd!("washi::HorizontalRule", "menu.format.horizontal_rule"),
            cmd!("washi::SlideTitle", "menu.format.slide.title"),
            cmd!("washi::SlideBullets", "menu.format.slide.bullets"),
            cmd!("washi::SlideColumns", "menu.format.slide.columns"),
            cmd!("washi::SlidePictureLeft", "menu.format.slide.picture_left"),
            cmd!("washi::SlidePictureRight", "menu.format.slide.picture_right"),
            cmd!("washi::SlideSection", "menu.format.slide.section"),
            cmd!("washi::SlideNotes", "menu.format.slide.notes"),
        ],
    },
    Group {
        title: "menu.view",
        commands: &[
            cmd!("washi::ToggleSource", "menu.view.source_mode"),
            cmd!("washi::ToggleTypewriter", "menu.view.typewriter_mode"),
            cmd!("washi::ToggleFocusMode", "menu.view.focus_mode"),
            cmd!("washi::ToggleAssistant", "menu.view.assistant"),
            cmd!("washi::OpenBesideTab", "command.beside_tab"),
            cmd!("washi::OpenBesideMarkdown", "command.beside_markdown"),
            cmd!("washi::OpenBesidePreview", "command.beside_preview"),
            cmd!("washi::CloseSplit", "menu.view.close_split"),
            cmd!("washi::Present", "menu.view.present"),
            cmd!("washi::ToggleSidebar", "menu.view.toggle_sidebar"),
            cmd!("washi::ShowFiles", "menu.view.files"),
            cmd!("washi::ShowOutline", "menu.view.outline"),
            cmd!("washi::ZoomIn", "menu.view.zoom_in"),
            cmd!("washi::ZoomOut", "menu.view.zoom_out"),
            cmd!("washi::ZoomReset", "menu.view.actual_size"),
            cmd!("washi::ToggleTheme", "menu.view.toggle_theme"),
            cmd!("washi::NextTab", "menu.window.next_tab"),
            cmd!("washi::PrevTab", "menu.window.previous_tab"),
        ],
    },
];

/// Our default bindings (the editor and gpui-kit bind their own).
/// Written the macOS way: `cmd` becomes Ctrl on Linux and Windows (see
/// [`bind`]).
pub fn default_bindings() -> Vec<KeyBinding> {
    let mut bindings = vec![
        bind("cmd-q", Quit, None),
        bind("cmd-n", NewFile, None),
        bind("cmd-t", NewFile, None),
        bind("cmd-shift-n", NewWindow, None),
        bind("cmd-shift-w", CloseWindow, None),
        bind("cmd-o", Open, None),
        bind("cmd-shift-o", OpenFolder, None),
        bind("cmd-s", Save, None),
        bind("cmd-shift-s", SaveAs, None),
        bind("cmd-w", CloseTab, None),
        bind("cmd-,", OpenSettings, None),
        bind("cmd-shift-]", NextTab, None),
        bind("cmd-shift-[", PrevTab, None),
        KeyBinding::new("ctrl-tab", NextTab, None),
        KeyBinding::new("ctrl-shift-tab", PrevTab, None),
        bind("cmd-\\", ToggleSidebar, None),
        bind("cmd-shift-1", ShowFiles, None),
        bind("cmd-shift-2", ShowOutline, None),
        bind("cmd-=", ZoomIn, None),
        bind("cmd-+", ZoomIn, None),
        bind("cmd--", ZoomOut, None),
        bind("cmd-0", ZoomReset, None),
        bind("cmd-shift-l", ToggleTheme, None),
        bind("cmd-/", ToggleSource, None),
        KeyBinding::new("f9", ToggleTypewriter, None),
        KeyBinding::new("f8", ToggleFocusMode, None),
        // Esc leaves typewriter mode, unless the editor has a use for it.
        KeyBinding::new("escape", ExitTypewriter, Some("BlockEditor && !table_menu")),
        bind("cmd-shift-a", ToggleAssistant, None),
        // Edit: the editors' own bindings in their key contexts win; these
        // show the shortcuts in the menu and act where nothing else does.
        bind("cmd-z", Undo, None),
        bind("cmd-shift-z", Redo, None),
        bind("cmd-x", Cut, None),
        bind("cmd-c", Copy, None),
        bind("cmd-v", Paste, None),
        bind("cmd-shift-v", PastePlain, None),
        bind("cmd-a", SelectAll, None),
        bind("cmd-f", Find, None),
        bind("alt-cmd-f", FindReplace, None),
        bind("cmd-g", FindNext, None),
        bind("cmd-shift-g", FindPrevious, None),
        bind("cmd-shift-f", SearchFolder, None),
        bind("cmd-p", QuickOpen, None),
        // Format, Typora-style.
        bind("cmd-1", Heading1, None),
        bind("cmd-2", Heading2, None),
        bind("cmd-3", Heading3, None),
        bind("cmd-4", Heading4, None),
        bind("cmd-5", Heading5, None),
        bind("cmd-6", Heading6, None),
        bind("alt-cmd-q", Quote, None),
        bind("alt-cmd-u", BulletList, None),
        bind("alt-cmd-o", NumberedList, None),
        bind("alt-cmd-x", TaskList, None),
        bind("alt-cmd-c", CodeBlock, None),
        bind("alt-cmd-b", MathBlock, None),
        bind("alt-cmd-t", InsertTable, None),
        bind("cmd-shift-x", Strikethrough, None),
        bind("cmd-shift-h", Highlight, None),
        bind("cmd-shift-e", ExportPdf, None),
        bind("alt-cmd-p", Present, None),
        // Only in the document: ⌘↩ in a text field is that field's.
        bind("cmd-enter", OpenLink, Some("BlockEditor")),
    ];
    if cfg!(target_os = "macos") {
        bindings.extend([bind("cmd-h", Hide, None), bind("alt-cmd-h", HideOthers, None)]);
    } else {
        // Windows' and Linux's usual Redo.
        bindings.push(KeyBinding::new("ctrl-y", Redo, None));
    }
    bindings
}

/// A binding whose `cmd` is ⌘ on macOS and Ctrl elsewhere. (GPUI's own
/// `secondary-` only parses in JSON keymaps, which know the OS; in
/// `KeyBinding::new` it panics.)
fn bind<A: Action>(keystrokes: &'static str, action: A, context: Option<&str>) -> KeyBinding {
    if cfg!(any(target_os = "macos", target_os = "ios")) {
        KeyBinding::new(keystrokes, action, context)
    } else {
        // `KeyBinding::new` wants a 'static str; the defaults are built once
        // at launch, so the few rewritten ones are leaked.
        let keystrokes: &'static str = Box::leak(keystrokes.replace("cmd-", "ctrl-").into_boxed_str());
        KeyBinding::new(keystrokes, action, context)
    }
}

pub fn menus(cx: &App) -> Vec<Menu> {
    let editor_action = |name: &str| -> Box<dyn Action> {
        cx.build_action(name, None).unwrap_or_else(|_| Box::new(NoAction))
    };
    let action = |key: &'static str, action: Box<dyn Action>| MenuItem::Action {
        name: t(key).into(),
        action,
        os_action: None,
        checked: false,
        disabled: false,
    };
    let os_item = |key: &'static str, action: Box<dyn Action>, os: OsAction| MenuItem::Action {
        name: t(key).into(),
        action,
        os_action: Some(os),
        checked: false,
        disabled: false,
    };
    let heading = |n: u8, action: Box<dyn Action>| MenuItem::Action {
        name: tf("menu.format.heading", &[("n", &n)]).into(),
        action,
        os_action: None,
        checked: false,
        disabled: false,
    };
    let app = &[("app", &APP_NAME as &dyn std::fmt::Display)];
    vec![
        // Services and hiding are macOS things; elsewhere this menu ends up
        // at the bottom of the title bar's ☰ menu.
        Menu::new(APP_NAME).items(if cfg!(target_os = "macos") {
            vec![
                action("menu.app.settings", Box::new(OpenSettings)),
                MenuItem::separator(),
                MenuItem::os_submenu(t("menu.app.services"), SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action(tf("menu.app.hide", app), Hide),
                action("menu.app.hide_others", Box::new(HideOthers)),
                action("menu.app.show_all", Box::new(ShowAll)),
                MenuItem::separator(),
                MenuItem::action(tf("menu.app.quit", app), Quit),
            ]
        } else {
            vec![
                action("menu.app.settings", Box::new(OpenSettings)),
                MenuItem::action(tf("menu.app.quit", app), Quit),
            ]
        }),
        Menu::new(t("menu.file")).items([
            action("menu.file.new_tab", Box::new(NewFile)),
            action("menu.file.new_window", Box::new(NewWindow)),
            action("menu.file.new_presentation", Box::new(NewPresentation)),
            action("menu.file.open", Box::new(Open)),
            action("menu.file.quick_open", Box::new(QuickOpen)),
            MenuItem::submenu(Menu::new(t("menu.file.open_recent")).items(recent_items(cx))),
            action("menu.file.open_folder", Box::new(OpenFolder)),
            action("menu.file.close_folder", Box::new(CloseFolder)),
            action("menu.file.clone_repo", Box::new(CloneRepository)),
            MenuItem::separator(),
            action("menu.file.save", Box::new(Save)),
            action("menu.file.save_as", Box::new(SaveAs)),
            MenuItem::submenu(Menu::new(t("menu.file.export")).items([
                action("menu.file.export_html", Box::new(ExportHtml)),
                action("menu.file.export_docx", Box::new(ExportDocx)),
                action("menu.file.export_pdf", Box::new(ExportPdf)),
                action("menu.file.export_slides", Box::new(ExportSlides)),
                MenuItem::separator(),
                action("menu.file.export_epub", Box::new(ExportEpub)),
                action("menu.file.export_latex", Box::new(ExportLatex)),
                action("menu.file.export_odt", Box::new(ExportOdt)),
                action("menu.file.export_rtf", Box::new(ExportRtf)),
            ])),
        ]
        .into_iter()
        .chain(crate::share::AVAILABLE.then(|| action("menu.file.share", Box::new(Share))))
        .chain([
            action("menu.file.print", Box::new(Print)),
            MenuItem::separator(),
            action("menu.file.close_tab", Box::new(CloseTab)),
            action("menu.window.close_window", Box::new(CloseWindow)),
        ])),
        Menu::new(t("menu.edit")).items([
            os_item("menu.edit.undo", Box::new(Undo), OsAction::Undo),
            os_item("menu.edit.redo", Box::new(Redo), OsAction::Redo),
            MenuItem::separator(),
            os_item("menu.edit.cut", Box::new(Cut), OsAction::Cut),
            os_item("menu.edit.copy", Box::new(Copy), OsAction::Copy),
            os_item("menu.edit.paste", Box::new(Paste), OsAction::Paste),
            action("menu.edit.paste_plain", Box::new(PastePlain)),
            os_item("menu.edit.select_all", Box::new(SelectAll), OsAction::SelectAll),
            MenuItem::separator(),
            MenuItem::submenu(Menu::new(t("menu.edit.find_menu")).items([
                action("menu.edit.find", Box::new(Find)),
                action("menu.edit.find_replace", Box::new(FindReplace)),
                action("menu.edit.find_next", Box::new(FindNext)),
                action("menu.edit.find_previous", Box::new(FindPrevious)),
                MenuItem::separator(),
                action("menu.edit.search_folder", Box::new(SearchFolder)),
            ])),
        ]),
        Menu::new(t("menu.format")).items([
            action("menu.format.bold", editor_action("block_editor::ToggleBold")),
            action("menu.format.italic", editor_action("block_editor::ToggleItalic")),
            action("menu.format.strikethrough", Box::new(Strikethrough)),
            action("menu.format.highlight", Box::new(Highlight)),
            action("menu.format.inline_code", editor_action("block_editor::ToggleCode")),
            action("menu.format.link", editor_action("block_editor::EditLink")),
            action("menu.format.open_link", Box::new(OpenLink)),
            MenuItem::separator(),
            action("menu.format.paragraph", editor_action("block_editor::NormalText")),
            heading(1, Box::new(Heading1)),
            heading(2, Box::new(Heading2)),
            heading(3, Box::new(Heading3)),
            heading(4, Box::new(Heading4)),
            heading(5, Box::new(Heading5)),
            heading(6, Box::new(Heading6)),
            MenuItem::separator(),
            action("menu.format.quote", Box::new(Quote)),
            action("menu.format.bullet_list", Box::new(BulletList)),
            action("menu.format.numbered_list", Box::new(NumberedList)),
            action("menu.format.task_list", Box::new(TaskList)),
            MenuItem::separator(),
            action("menu.format.code_block", Box::new(CodeBlock)),
            action("menu.format.math_block", Box::new(MathBlock)),
            action("menu.format.table", Box::new(InsertTable)),
            action("menu.format.picture", Box::new(InsertPicture)),
            action("menu.format.horizontal_rule", Box::new(HorizontalRule)),
            MenuItem::separator(),
            MenuItem::submenu(Menu::new(t("menu.format.slide")).items([
                action("menu.format.slide.title", Box::new(SlideTitle)),
                action("menu.format.slide.bullets", Box::new(SlideBullets)),
                action("menu.format.slide.columns", Box::new(SlideColumns)),
                action("menu.format.slide.picture_left", Box::new(SlidePictureLeft)),
                action("menu.format.slide.picture_right", Box::new(SlidePictureRight)),
                action("menu.format.slide.section", Box::new(SlideSection)),
                MenuItem::separator(),
                action("menu.format.slide.notes", Box::new(SlideNotes)),
            ])),
        ]),
        Menu::new(t("menu.view")).items([
            action("menu.view.source_mode", Box::new(ToggleSource)),
            action("menu.view.typewriter_mode", Box::new(ToggleTypewriter)),
            action("menu.view.focus_mode", Box::new(ToggleFocusMode)),
            action("menu.view.assistant", Box::new(ToggleAssistant)),
            MenuItem::separator(),
            MenuItem::submenu(Menu::new(t("menu.view.open_beside")).items([
                action("menu.view.beside_tab", Box::new(OpenBesideTab)),
                action("menu.view.beside_markdown", Box::new(OpenBesideMarkdown)),
                action("menu.view.beside_preview", Box::new(OpenBesidePreview)),
                MenuItem::separator(),
                action("menu.view.close_split", Box::new(CloseSplit)),
            ])),
            MenuItem::separator(),
            action("menu.view.present", Box::new(Present)),
            MenuItem::separator(),
            action("menu.view.toggle_sidebar", Box::new(ToggleSidebar)),
            action("menu.view.files", Box::new(ShowFiles)),
            action("menu.view.outline", Box::new(ShowOutline)),
            MenuItem::separator(),
            action("menu.view.zoom_in", Box::new(ZoomIn)),
            action("menu.view.zoom_out", Box::new(ZoomOut)),
            action("menu.view.actual_size", Box::new(ZoomReset)),
            MenuItem::separator(),
            action("menu.view.toggle_theme", Box::new(ToggleTheme)),
        ]),
        Menu::new(t("menu.window")).items([
            action("menu.file.new_window", Box::new(NewWindow)),
            action("menu.window.close_window", Box::new(CloseWindow)),
            MenuItem::separator(),
            action("menu.window.next_tab", Box::new(NextTab)),
            action("menu.window.previous_tab", Box::new(PrevTab)),
            action("menu.window.move_tab_to_new_window", Box::new(MoveTabToNewWindow)),
            MenuItem::separator(),
            action("menu.tab.close_others", Box::new(CloseOtherTabs)),
            action("menu.tab.close_right", Box::new(CloseTabsToRight)),
            action("menu.tab.close_left", Box::new(CloseTabsToLeft)),
            action("menu.tab.close_all", Box::new(CloseAllTabs)),
        ]),
    ]
}

/// What File → Open Recent lists; the workspace keeps it current.
#[derive(Default)]
pub struct RecentMenu {
    pub files: Vec<PathBuf>,
    pub folders: Vec<PathBuf>,
}

impl Global for RecentMenu {}

impl RecentMenu {
    /// Store the lists and rebuild the menu bar.
    pub fn set(files: Vec<PathBuf>, folders: Vec<PathBuf>, cx: &mut App) {
        let same = cx
            .try_global::<RecentMenu>()
            .is_some_and(|m| m.files == files && m.folders == folders);
        if same {
            return;
        }
        cx.set_global(RecentMenu { files, folders });
        if cx.try_global::<Keymap>().is_some() {
            let menus = menus(cx);
            cx.set_menus(menus);
        }
    }
}

/// `name — ~/folder`, so two `README.md`s tell apart.
fn recent_label(path: &std::path::Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let parent = path.parent().map(|p| {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        match p.strip_prefix(&home) {
            Ok(rest) if !home.as_os_str().is_empty() => format!("~/{}", rest.display()),
            _ => p.display().to_string(),
        }
    });
    match parent {
        Some(parent) => format!("{name} — {}", parent.trim_end_matches('/')),
        None => name,
    }
}

fn recent_items(cx: &App) -> Vec<MenuItem> {
    let Some(recent) = cx.try_global::<RecentMenu>() else {
        return vec![disabled(t("menu.file.no_recent"))];
    };
    let open = |p: &PathBuf| MenuItem::Action {
        name: recent_label(p).into(),
        action: Box::new(OpenRecent { path: p.to_string_lossy().into_owned() }),
        os_action: None,
        checked: false,
        disabled: false,
    };
    let mut items: Vec<MenuItem> = recent.files.iter().take(15).map(open).collect();
    if !recent.folders.is_empty() {
        if !items.is_empty() {
            items.push(MenuItem::separator());
        }
        items.extend(recent.folders.iter().map(open));
    }
    if items.is_empty() {
        return vec![disabled(t("menu.file.no_recent"))];
    }
    items.push(MenuItem::separator());
    items.push(MenuItem::Action {
        name: t("menu.file.clear_recent").into(),
        action: Box::new(ClearRecent),
        os_action: None,
        checked: false,
        disabled: false,
    });
    items
}

fn disabled(name: &str) -> MenuItem {
    MenuItem::Action {
        name: name.to_string().into(),
        action: Box::new(NoAction),
        os_action: None,
        checked: false,
        disabled: true,
    }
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
                errors.push(tf("keymap.unknown_command", &[("name", name)]));
                continue;
            };
            let context = contexts.get(name).cloned().flatten();
            for keys in binding.as_ref().map(|b| b.keystrokes()).unwrap_or_default() {
                match KeyBinding::load(&keys, action.boxed_clone(), context.clone(), false, None, cx) {
                    Ok(b) => bindings.push(b),
                    Err(_) => errors.push(tf("keymap.bad_keys", &[("name", name), ("keys", &keys)])),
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
                    pairs.push((command.label(), keys));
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

#[cfg(test)]
mod tests {
    /// Every default keystroke parses (`KeyBinding::new` panics otherwise,
    /// at startup).
    #[test]
    fn default_bindings_parse() {
        assert!(super::default_bindings().len() > 40);
    }
}
