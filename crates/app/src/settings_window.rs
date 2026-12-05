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
use l10n::{t, tf};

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
                title: Some(t("settings.title").into()),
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
                    .title(t("settings.keymap_errors"))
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
                        .keywords([command.label(), command.action.to_string()])
                })
                .collect();
            groups.push(SettingGroup::new().title(group.title()).items(items));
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
                    .child(t("settings.keymap_note"))
                    .child(
                        button("reset-all", t("settings.reset_all"), &theme).on_click(move |_, _, cx| {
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
        SettingPage::new(t("settings.page.shortcuts")).groups(groups)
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

/// "Markdown files: [Make Default]", or that Washi already opens them.
fn default_app_row(cx: &mut App) -> AnyElement {
    let theme = cx.theme().clone();
    let state = crate::default_app::get(cx);
    let (is_default, busy, error) = (state.is_default == Some(true), state.busy, state.error.clone());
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
                .child(t("settings.default_app"))
                .child(div().text_xs().text_color(theme.muted_foreground).child(if is_default {
                    t("settings.default_app.yes").to_string()
                } else {
                    t("settings.default_app.no").to_string()
                }))
                .when_some(error, |d, e| {
                    d.child(div().text_xs().text_color(theme.danger).child(tf("default_app.failed", &[("error", &e)])))
                }),
        )
        .when(!is_default, |d| {
            d.child(
                button("make-default", t("default_app.make"), &theme)
                    .when(busy, |b| b.opacity(0.5))
                    .on_click(|_, _, cx| crate::default_app::make_default(cx)),
            )
        })
        .into_any_element()
}

fn pandoc_row(cx: &mut App) -> AnyElement {
    let theme = cx.theme().clone();
    let state = crate::pandoc_setup::state(cx);
    let (busy, mb, error, version) = (state.busy, state.progress_mb, state.error.clone(), state.version.clone().flatten());
    let line = if busy {
        tf("status.pandoc_progress", &[("mb", &mb)])
    } else {
        match &version {
            Some(v) => tf("settings.pandoc.installed", &[("version", v)]),
            None => t("settings.pandoc.missing").to_string(),
        }
    };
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
                .child(t("settings.pandoc"))
                .child(div().text_xs().text_color(theme.muted_foreground).child(line))
                .when_some(error, |d, e| {
                    d.child(div().text_xs().text_color(theme.danger).child(tf("status.pandoc_failed", &[("error", &e)])))
                }),
        )
        .when(version.is_none(), |d| {
            d.child(
                button("pandoc-download", t("dialog.pandoc.download"), &theme)
                    .when(busy, |b| b.opacity(0.5))
                    .on_click(|_, _, cx| crate::pandoc_setup::install_from_settings(cx)),
            )
        })
        .into_any_element()
}

fn shortcut_row(
    command: &'static Command,
    this: &WeakEntity<SettingsWindow>,
    conflicts: &HashMap<String, Vec<String>>,
    cx: &mut App,
) -> AnyElement {
    let theme = cx.theme().clone();
    let label = command.label();
    let keys = Keymap::shortcuts(command.action, cx);
    let overridden = Keymap::overrides(cx).get(command.action).is_some();
    let recording = this
        .upgrade()
        .is_some_and(|w| w.read(cx).recording == Some(command.action));
    let clash: Vec<String> = keys
        .iter()
        .filter_map(|k| conflicts.get(&note_core::keymap::normalize(k)))
        .flatten()
        .filter(|other| **other != label)
        .cloned()
        .collect();
    let shown = if recording {
        t("settings.press_shortcut").to_string()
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
                .child(label.clone())
                .when(!clash.is_empty(), |d| {
                    d.child(
                        div()
                            .text_xs()
                            .text_color(theme.danger)
                            .child(tf("settings.conflict", &[("list", &clash.join(", "))])),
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
            button(SharedString::from(format!("edit-{}", command.action)), t("settings.change"), &theme).on_click(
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
            button(SharedString::from(format!("clear-{}", command.action)), t("settings.remove"), &theme).on_click(
                move |_, _, cx| {
                    Keymap::update(cx, |o| o.set(command.action, vec![]));
                    let _ = clear.update(cx, |_, cx| cx.notify());
                },
            ),
        )
        .when(overridden, |d| {
            d.child(
                button(SharedString::from(format!("reset-{}", command.action)), t("settings.reset"), &theme).on_click(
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title(t("settings.title"));
        let mut themes: Vec<(SharedString, SharedString)> = vec![
            (THEME_SYSTEM.into(), t("settings.theme.system").into()),
            (THEME_LIGHT.into(), t("settings.theme.light").into()),
            (THEME_DARK.into(), t("settings.theme.dark").into()),
        ];
        themes.extend(custom_themes(cx).into_iter().map(|n| (n.clone(), n)));

        let appearance = SettingGroup::new().title(t("settings.group.appearance")).items([
            SettingItem::new(
                t("settings.theme"),
                SettingField::scrollable_dropdown(
                    themes,
                    |cx: &App| SharedString::from(AppSettings::get(cx).theme.clone()),
                    |value: SharedString, cx: &mut App| {
                        AppSettings::update(cx, |s| s.theme = value.to_string())
                    },
                ),
            )
            .description(t("settings.theme.description")),
            SettingItem::new(
                t("settings.language"),
                SettingField::scrollable_dropdown(
                    std::iter::once((SharedString::default(), SharedString::from(t("settings.language.system"))))
                        .chain(l10n::LANGUAGES.iter().map(|(code, name)| ((*code).into(), (*name).into())))
                        .collect::<Vec<(SharedString, SharedString)>>(),
                    |cx: &App| SharedString::from(AppSettings::get(cx).language.clone().unwrap_or_default()),
                    |value: SharedString, cx: &mut App| {
                        AppSettings::update(cx, |s| s.language = (!value.is_empty()).then(|| value.to_string()))
                    },
                ),
            ),
        ]);

        let text = SettingGroup::new().title(t("settings.group.text")).items([
            SettingItem::new(
                t("settings.font"),
                SettingField::scrollable_dropdown(
                    self.font_options(t("settings.font.system")),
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
                t("settings.mono_font"),
                SettingField::scrollable_dropdown(
                    self.font_options(t("settings.mono_font.system")),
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
                t("settings.font_size"),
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
            .description(t("settings.font_size.description")),
            SettingItem::new(
                t("settings.width"),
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
            .description(t("settings.width.description")),
        ]);

        let found: Vec<ai::Provider> = cx
            .try_global::<crate::assistant::Providers>()
            .and_then(|p| p.0.clone())
            .unwrap_or_default();
        let providers: Vec<(SharedString, SharedString)> =
            std::iter::once((SharedString::default(), SharedString::from(t("settings.ai_provider.auto"))))
                .chain(found.iter().map(|p| (p.id().into(), p.label().into())))
                .collect();
        let mut ai_items = vec![
            SettingItem::new(
                t("settings.ai_provider"),
                SettingField::dropdown(
                    providers,
                    |cx: &App| SharedString::from(AppSettings::get(cx).ai_provider.clone().unwrap_or_default()),
                    |value: SharedString, cx: &mut App| {
                        AppSettings::update(cx, |s| s.ai_provider = (!value.is_empty()).then(|| value.to_string()))
                    },
                ),
            )
            .description(t("settings.ai_provider.description")),
        ];
        // The model for the assistant in use (Ollama's models are listed as
        // assistants of their own).
        if let Some(provider) = crate::assistant::current_provider(cx).filter(|p| p.kind != ai::Kind::Ollama) {
            let kind = provider.kind.id();
            ai_items.push(
                SettingItem::new(
                    tf("settings.ai_model", &[("name", &provider.kind.name())]),
                    SettingField::input(
                        move |cx: &App| SharedString::from(AppSettings::get(cx).ai_models.get(kind).cloned().unwrap_or_default()),
                        move |value: SharedString, cx: &mut App| {
                            AppSettings::update(cx, |s| {
                                if value.trim().is_empty() {
                                    s.ai_models.remove(kind);
                                } else {
                                    s.ai_models.insert(kind.to_string(), value.trim().to_string());
                                }
                            })
                        },
                    ),
                )
                .description(t("settings.ai_model.description")),
            );
        }
        let assistant = SettingGroup::new().title(t("settings.group.ai")).items(ai_items);

        let option = |value: &str, label: &'static str| (SharedString::from(value.to_string()), SharedString::from(label));
        let slides = SettingGroup::new()
            .title(t("settings.group.slides"))
            .description(t("settings.slides.description"))
            .items([
                SettingItem::new(
                    t("settings.slides.theme"),
                    SettingField::dropdown(
                        vec![
                            option("default", t("settings.slides.theme.default")),
                            option("gaia", t("settings.slides.theme.gaia")),
                            option("uncover", t("settings.slides.theme.uncover")),
                        ],
                        |cx: &App| SharedString::from(AppSettings::get(cx).slides.theme.clone()),
                        |value: SharedString, cx: &mut App| AppSettings::update(cx, |s| s.slides.theme = value.to_string()),
                    ),
                ),
                SettingItem::new(
                    t("settings.slides.dark"),
                    SettingField::switch(
                        |cx: &App| AppSettings::get(cx).slides.dark,
                        |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.slides.dark = value),
                    ),
                ),
                SettingItem::new(
                    t("settings.slides.size"),
                    SettingField::dropdown(
                        vec![option("16:9", "16:9"), option("4:3", "4:3")],
                        |cx: &App| SharedString::from(AppSettings::get(cx).slides.size.clone()),
                        |value: SharedString, cx: &mut App| AppSettings::update(cx, |s| s.slides.size = value.to_string()),
                    ),
                ),
                SettingItem::new(
                    t("settings.slides.font"),
                    SettingField::scrollable_dropdown(
                        self.font_options(t("settings.slides.font.same")),
                        |cx: &App| SharedString::from(AppSettings::get(cx).slides.font_family.clone().unwrap_or_default()),
                        |value: SharedString, cx: &mut App| {
                            AppSettings::update(cx, |s| s.slides.font_family = (!value.is_empty()).then(|| value.to_string()))
                        },
                    ),
                ),
                SettingItem::new(
                    t("settings.slides.paginate"),
                    SettingField::switch(
                        |cx: &App| AppSettings::get(cx).slides.paginate,
                        |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.slides.paginate = value),
                    ),
                ),
                SettingItem::new(
                    t("settings.slides.header"),
                    SettingField::input(
                        |cx: &App| SharedString::from(AppSettings::get(cx).slides.header.clone()),
                        |value: SharedString, cx: &mut App| AppSettings::update(cx, |s| s.slides.header = value.to_string()),
                    ),
                )
                .description(t("settings.slides.header_footer.description")),
                SettingItem::new(
                    t("settings.slides.footer"),
                    SettingField::input(
                        |cx: &App| SharedString::from(AppSettings::get(cx).slides.footer.clone()),
                        |value: SharedString, cx: &mut App| AppSettings::update(cx, |s| s.slides.footer = value.to_string()),
                    ),
                ),
            ]);

        let typing = SettingGroup::new().title(t("settings.group.typing")).items([
            SettingItem::new(
                t("settings.code_line_numbers"),
                SettingField::switch(
                    |cx: &App| AppSettings::get(cx).code_line_numbers,
                    |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.code_line_numbers = value),
                ),
            ),
            SettingItem::new(
                t("settings.superscript"),
                SettingField::switch(
                    |cx: &App| AppSettings::get(cx).superscript,
                    |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.superscript = value),
                ),
            )
            .description(t("settings.superscript.description")),
            SettingItem::new(
                t("settings.subscript"),
                SettingField::switch(
                    |cx: &App| AppSettings::get(cx).subscript,
                    |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.subscript = value),
                ),
            )
            .description(t("settings.subscript.description")),
            SettingItem::new(
                t("settings.auto_pair"),
                SettingField::switch(
                    |cx: &App| AppSettings::get(cx).auto_pair,
                    |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.auto_pair = value),
                ),
            )
            .description(t("settings.auto_pair.description")),
            SettingItem::new(
                t("settings.smart_punctuation"),
                SettingField::switch(
                    |cx: &App| AppSettings::get(cx).smart_punctuation,
                    |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.smart_punctuation = value),
                ),
            )
            .description(t("settings.smart_punctuation.description")),
            SettingItem::new(
                t("settings.emoji_shortcodes"),
                SettingField::switch(
                    |cx: &App| AppSettings::get(cx).emoji_shortcodes,
                    |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.emoji_shortcodes = value),
                ),
            )
            .description(t("settings.emoji_shortcodes.description")),
            SettingItem::new(
                t("settings.spell_check"),
                SettingField::switch(
                    |cx: &App| AppSettings::get(cx).spell_check,
                    |value: bool, cx: &mut App| AppSettings::update(cx, |s| s.spell_check = value),
                ),
            )
            .description(t("settings.spell_check.description")),
            SettingItem::new(
                t("settings.quotes"),
                SettingField::dropdown(
                    vec![
                        option("auto", t("settings.quotes.auto")),
                        option("curly", "“ ”"),
                        option("guillemets", "« »"),
                        option("low", "„ “"),
                        option("straight", t("settings.quotes.straight")),
                    ],
                    |cx: &App| SharedString::from(AppSettings::get(cx).quotes.clone()),
                    |value: SharedString, cx: &mut App| AppSettings::update(cx, |s| s.quotes = value.to_string()),
                ),
            ),
        ]);

        let mut groups = vec![appearance, text, typing, slides, assistant];
        let mut files = vec![SettingItem::render(|_, _, cx| pandoc_row(cx))];
        if crate::default_app::get(cx).is_default.is_some() {
            files.insert(0, SettingItem::render(|_, _, cx| default_app_row(cx)));
        }
        groups.push(SettingGroup::new().title(t("settings.group.files")).items(files));

        let shortcuts = self.shortcuts_page(cx);
        // Where the system draws no title bar: a strip to move the window
        // by, with its buttons.
        let frame = crate::decorations::window_buttons(window, cx, |window, _| window.remove_window()).map(|buttons| {
            div()
                .flex()
                .flex_row()
                .flex_none()
                .items_center()
                .h(px(36.))
                .px(px(8.))
                .child(
                    div()
                        .id("settings-drag")
                        .flex_1()
                        .h_full()
                        .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
                        .on_mouse_down(MouseButton::Right, |event, window, _| window.show_window_menu(event.position)),
                )
                .child(buttons)
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::on_key))
            .children(frame)
            .child(
                div().flex_1().min_h_0().child(
                    Settings::new("settings")
                        .page(
                            SettingPage::new(t("settings.page.general"))
                                .default_open(true)
                                .groups(groups),
                        )
                        .page(shortcuts),
                ),
            )
            .children(crate::decorations::resize_edges(window))
    }
}
