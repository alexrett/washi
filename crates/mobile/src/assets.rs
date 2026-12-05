//! The app's assets: gpui-kit's icons, plus the two fonts GPUI's SVG renderer
//! asks for. It draws an SVG's `<text>` (Mermaid labels, text in pictures)
//! with the fonts its font database knows, and on a phone that database is
//! empty: fontdb scans no font folder on iOS or Android, and gpui-kit
//! doesn't ship the IBM Plex Sans and Lilex GPUI loads as a backstop. So
//! those two paths are served from the system's own fonts.

use std::borrow::Cow;

use anyhow::Result;
use gpui_kit::{AssetSource, SharedString};
use gpui_kit::assets::AllAssets;

/// The system fonts to serve for one of GPUI's font paths, best first.
fn system_fonts(path: &str) -> &'static [&'static str] {
    match path {
        // Trebuchet MS is Mermaid's own font, so labels fit their boxes.
        #[cfg(target_os = "ios")]
        "fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf" => &[
            "/System/Library/Fonts/CoreUI/TrebuchetMS.ttf",
            "/System/Library/Fonts/Core/Helvetica.ttc",
        ],
        #[cfg(target_os = "ios")]
        "fonts/lilex/Lilex-Regular.ttf" => &[
            "/System/Library/Fonts/CoreUI/Menlo.ttc",
            "/System/Library/Fonts/Core/SFUIMono.ttf",
            "/System/Library/Fonts/Core/Courier.ttc",
        ],
        #[cfg(target_os = "android")]
        "fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf" => &["/system/fonts/Roboto-Regular.ttf"],
        #[cfg(target_os = "android")]
        "fonts/lilex/Lilex-Regular.ttf" => &["/system/fonts/DroidSansMono.ttf"],
        _ => &[],
    }
}

/// A font for SVG text in `language`'s script, when the Latin one lacks it.
/// It has Latin letters too (except Android's Arabic and Hebrew, whose
/// Latin falls back to the monospace font).
fn script_fonts(language: &str) -> &'static [&'static str] {
    #[cfg(target_os = "ios")]
    return match language {
        "ja" => &["/System/Library/Fonts/Core/HiraginoKakuGothic.ttc"],
        "ko" => &["/System/Library/Fonts/Core/AppleSDGothicNeo.ttc"],
        "zh-Hans" | "zh-Hant" => &[
            "/System/Library/PrivateFrameworks/FontServices.framework/CorePrivate/PingFangUI.ttc",
            "/System/Library/Fonts/Core/HiraginoKakuGothic.ttc",
        ],
        "ar" => &["/System/Library/Fonts/Core/GeezaPro.ttc"],
        "he" => &["/System/Library/Fonts/Core/ArialHB.ttc"],
        "th" => &["/System/Library/Fonts/Core/Thonburi.ttc"],
        "hi" => &["/System/Library/Fonts/LanguageSupport/Kohinoor.ttc"],
        _ => &[],
    };
    #[cfg(target_os = "android")]
    return match language {
        "ja" | "ko" | "zh-Hans" | "zh-Hant" => &["/system/fonts/NotoSansCJK-Regular.ttc"],
        "ar" => &["/system/fonts/NotoNaskhArabicUI-Regular.ttf"],
        "he" => &["/system/fonts/NotoSansHebrew-Regular.ttf"],
        "th" => &["/system/fonts/NotoSansThaiUI-Regular.ttf"],
        "hi" => &["/system/fonts/NotoSansDevanagariUI-VF.ttf"],
        _ => &[],
    };
    #[allow(unreachable_code)]
    {
        let _ = language;
        &[]
    }
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        // The simulator reads the Mac's disk; its iOS files are under this.
        let root = std::env::var("SIMULATOR_ROOT").unwrap_or_default();
        let read = |file: &&str| std::fs::read(format!("{root}{file}")).ok();
        // Labels in the UI language's script: GPUI's SVG renderer has these
        // two fonts only, and falls back to the first face it was given.
        let script = match path {
            "fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf" => script_fonts(l10n::language()),
            _ => &[],
        };
        if let Some(bytes) = script.iter().chain(system_fonts(path)).find_map(read) {
            return Ok(Some(Cow::Owned(bytes)));
        }
        AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        AllAssets.list(path)
    }
}
