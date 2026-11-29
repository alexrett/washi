//! The settings window (⌘,): appearance and text, saved as you change them.

use gpui_kit::component::setting::{
    NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage, Settings,
};
use gpui_kit::*;
use note_core::settings::{Settings as S, THEME_DARK, THEME_LIGHT, THEME_SYSTEM};

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder as _;

use crate::appearance::{AppSettings, custom_themes, font_families};
use crate::keys::{Command, GROUPS, Keymap, pretty_list};

pub struct SettingsWindow {
    fonts: Vec<String>,
    focus: FocusHandle,
    /// The command whose new shortcut the next key press records.
    recording: Option<&'static str>,
}

const DEFAULT_FONT: &str = "";

impl SettingsWindow {
    /// Bring the settings window forward, opening it if needed.
    pub fn open(cx: &mut App) {
        if let Some(handle) = cx.try_global::<OpenSettings>().map(|g| g.0)
            && handle.update(cx, |_, window, _| window.activate_window()).is_ok()
        {
            return;
        }
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(720.), px(520.)), cx)),
            titlebar: Some(TitlebarOptions {
                title: Some("Настройки".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        if let Ok((handle, _)) = gpui_kit::open_window(options, cx, |_, cx| {
            let fonts = font_families(cx);
            cx.new(|cx| SettingsWindow {
                fonts,
                focus: cx.focus_handle(),
                recording: None,
            })
        }) {
            cx.set_global(OpenSettings(handle));
        }
    }

    fn font_options(&self, default_label: &str) -> Vec<(SharedString, SharedString)> {
        std::iter::once((SharedString::from(DEFAULT_FONT), SharedString::from(default_label.to_string())))
            .chain(
                self.fonts
                    .iter()
                    .map(|f| (SharedString::from(f.clone()), SharedString::from(f.clone()))),
            )
            .collect()
    }
}

struct OpenSettings(AnyWindowHandle);
impl Global for OpenSettings {}

impl SettingsWindow {
    /// While recording, the next shortcut pressed anywhere in this window
    /// becomes the command's shortcut. Escape cancels.
    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(action) = self.recording else { return };
        let keystroke = &event.keystroke;
        if keystroke.is_modifier_key() {
            return;
        }
        cx.stop_propagation();
        let plain = !keystroke.modifiers.modified();
        if plain && keystroke.key == "escape" {
            self.recording = None;
            cx.notify();
            return;
        }
        let keys = keystroke.unparse(cx.platform_info().os);
        Keymap::update(cx, |o| o.set(action, vec![keys]));
        self.recording = None;
        cx.notify();
    }

    fn shortcuts_page(&self, cx: &mut Context<Self>) -> SettingPage {
        let this = cx.entity().downgrade();
        let conflicts: Rc<HashMap<String, Vec<String>>> = Rc::new(Keymap::conflicts(cx));
        let errors = cx.global::<Keymap>().errors.clone();
        let mut groups = Vec::new();
        if !errors.is_empty() {
            groups.push(
                SettingGroup::new()
                    .title("Ошибки в keymap.json")
                    .items(errors.into_iter().map(|e| SettingItem::render(move |_, _, _| div().text_sm().child(e.clone())))),
            );
        }
        for group in GROUPS {
            let items: Vec<SettingItem> = group
                .commands
                .iter()
                .map(|command| {
                    let this = this.clone();
                    let conflicts = conflicts.clone();
                    SettingItem::render(move |_, _, cx| shortcut_row(command, &this, &conflicts, cx))
                        .keywords([command.label, command.action])
                })
                .collect();
            groups.push(SettingGroup::new().title(group.title).items(items));
        }
        let reset_all = {
            let this = this.clone();
            SettingItem::render(move |_, _, cx| {
                let theme = cx.theme().clone();
                let this = this.clone();
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .w_full()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Свои сочетания хранятся в keymap.json рядом с настройками.")
                    .child(
                        button("reset-all", "Сбросить все", &theme).on_click(move |_, _, cx| {
                            Keymap::update(cx, |o| o.0.clear());
                            let _ = this.update(cx, |this, cx| {
                                this.recording = None;
                                cx.notify();
                            });
                        }),
                    )
            })
        };
        groups.push(SettingGroup::new().items([reset_all]));
        SettingPage::new("Шорткаты").groups(groups)
    }
}

fn button(id: impl Into<ElementId>, label: &'static str, theme: &gpui_kit::component::Theme) -> Stateful<Div> {
    div()
        .id(id)
        .px(rems(0.5))
        .py(rems(0.1))
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .text_xs()
        .cursor_pointer()
        .hover(|s| s.bg(theme.secondary_hover))
        .child(label)
}

fn shortcut_row(
    command: &'static Command,
    this: &WeakEntity<SettingsWindow>,
    conflicts: &HashMap<String, Vec<String>>,
    cx: &mut App,
) -> AnyElement {
    let theme = cx.theme().clone();
    let keys = Keymap::shortcuts(command.action, cx);
    let overridden = Keymap::overrides(cx).get(command.action).is_some();
    let recording = this
        .upgrade()
        .is_some_and(|w| w.read(cx).recording == Some(command.action));
    let clash: Vec<String> = keys
        .iter()
        .filter_map(|k| conflicts.get(&note_core::keymap::normalize(k)))
        .flatten()
        .filter(|label| label.as_str() != command.label)
        .cloned()
        .collect();
    let shown = if recording {
        "Нажмите сочетание… (Esc — отмена)".to_string()
    } else if keys.is_empty() {
        "—".to_string()
    } else {
        pretty_list(&keys)
    };
    let (start, clear, reset) = (this.clone(), this.clone(), this.clone());
    div()
        .flex()
        .items_center()
        .gap(rems(0.5))
        .w_full()
        .text_sm()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(command.label)
                .when(!clash.is_empty(), |d| {
                    d.child(
                        div()
                            .text_xs()
                            .text_color(theme.danger)
                            .child(format!("то же у: {}", clash.join(", "))),
                    )
                }),
        )
        .child(
            div()
                .flex_none()
                .min_w(rems(6.))
                .px(rems(0.5))
                .py(rems(0.1))
                .rounded_md()
                .text_center()
                .bg(if recording { theme.accent } else { theme.secondary })
                .when(!clash.is_empty(), |d| d.text_color(theme.danger))
                .child(shown),
        )
        .child(
            button(SharedString::from(format!("edit-{}", command.action)), "Изменить", &theme).on_click(
                move |_, window, cx| {
                    let _ = start.update(cx, |this, cx| {
                        this.recording = Some(command.action);
                        window.focus(&this.focus, cx);
                        cx.notify();
                    });
                },
            ),
        )
        .child(
            button(SharedString::from(format!("clear-{}", command.action)), "Убрать", &theme).on_click(
                move |_, _, cx| {
                    Keymap::update(cx, |o| o.set(command.action, vec![]));
                    let _ = clear.update(cx, |_, cx| cx.notify());
                },
            ),
        )
        .when(overridden, |d| {
            d.child(
                button(SharedString::from(format!("reset-{}", command.action)), "Сбросить", &theme).on_click(
                    move |_, _, cx| {
                        Keymap::update(cx, |o| o.reset(command.action));
                        let _ = reset.update(cx, |_, cx| cx.notify());
                    },
                ),
            )
        })
        .into_any_element()
}

impl Render for SettingsWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut themes: Vec<(SharedString, SharedString)> = vec![
            (THEME_SYSTEM.into(), "Как в системе".into()),
            (THEME_LIGHT.into(), "Светлая".into()),
            (THEME_DARK.into(), "Тёмная".into()),
        ];
        themes.extend(custom_themes(cx).into_iter().map(|n| (n.clone(), n)));

        let appearance = SettingGroup::new().title("Внешний вид").items([
            SettingItem::new(
                "Тема",
                SettingField::scrollable_dropdown(
                    themes,
                    |cx: &App| SharedString::from(AppSettings::get(cx).theme.clone()),
                    |value: SharedString, cx: &mut App| {
                        AppSettings::update(cx, |s| s.theme = value.to_string())
                    },
                ),
            )
            .description("Свои темы — JSON-файлы в папке themes рядом с настройками."),
        ]);

        let text = SettingGroup::new().title("Текст").items([
            SettingItem::new(
                "Шрифт текста",
                SettingField::scrollable_dropdown(
                    self.font_options("Системный"),
                    |cx: &App| {
                        SharedString::from(AppSettings::get(cx).font_family.clone().unwrap_or_default())
                    },
                    |value: SharedString, cx: &mut App| {
                        AppSettings::update(cx, |s| {
                            s.font_family = (!value.is_empty()).then(|| value.to_string())
                        })
                    },
                ),
            ),
            SettingItem::new(
                "Шрифт кода",
                SettingField::scrollable_dropdown(
                    self.font_options("Системный моноширинный"),
                    |cx: &App| {
                        SharedString::from(
                            AppSettings::get(cx).mono_font_family.clone().unwrap_or_default(),
                        )
                    },
                    |value: SharedString, cx: &mut App| {
                        AppSettings::update(cx, |s| {
                            s.mono_font_family = (!value.is_empty()).then(|| value.to_string())
                        })
                    },
                ),
            ),
            SettingItem::new(
                "Размер текста",
                SettingField::number_input(
                    NumberFieldOptions {
                        min: S::FONT_SIZE_RANGE.0 as f64,
                        max: S::FONT_SIZE_RANGE.1 as f64,
                        step: 1.0,
                        ..Default::default()
                    },
                    |cx: &App| AppSettings::get(cx).font_size as f64,
                    |value: f64, cx: &mut App| AppSettings::update(cx, |s| s.font_size = value as f32),
                ),
            )
            .description("В пунктах при масштабе 100 %. Масштаб всего окна — ⌘+ / ⌘− / ⌘0."),
            SettingItem::new(
                "Ширина колонки",
                SettingField::number_input(
                    NumberFieldOptions {
                        min: S::WIDTH_RANGE.0 as f64,
                        max: S::WIDTH_RANGE.1 as f64,
                        step: 2.0,
                        ..Default::default()
                    },
                    |cx: &App| AppSettings::get(cx).content_width as f64,
                    |value: f64, cx: &mut App| AppSettings::update(cx, |s| s.content_width = value as f32),
                ),
            )
            .description("В em: сколько примерно символов помещается в строку, делённое на два."),
        ]);

        let shortcuts = self.shortcuts_page(cx);
        div()
            .size_full()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::on_key))
            .child(
                Settings::new("settings")
                    .page(
                        SettingPage::new("Основные")
                            .default_open(true)
                            .groups([appearance, text]),
                    )
                    .page(shortcuts),
            )
    }
}
