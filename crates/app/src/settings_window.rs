//! The settings window (⌘,): appearance and text, saved as you change them.

use gpui_kit::component::setting::{
    NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage, Settings,
};
use gpui_kit::*;
use note_core::settings::{Settings as S, THEME_DARK, THEME_LIGHT, THEME_SYSTEM};

use crate::appearance::{AppSettings, custom_themes, font_families};

pub struct SettingsWindow {
    fonts: Vec<String>,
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
            cx.new(|_| SettingsWindow { fonts })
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

        Settings::new("settings").page(
            SettingPage::new("Основные")
                .default_open(true)
                .groups([appearance, text]),
        )
    }
}
