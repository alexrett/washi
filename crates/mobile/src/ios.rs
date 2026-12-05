//! What GPUI's iOS backend doesn't offer, straight from UIKit: the
//! pasteboard's HTML and pictures, the share sheet, spelling, the iCloud
//! container.

use std::ops::Range;
use std::path::PathBuf;

use crate::scripts::{byte_offset, runs, script};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly as _};
use objc2_foundation::{NSArray, NSDictionary, NSFileManager, NSRange, NSString, NSURL};
use objc2_ui_kit::{
    UIActivityViewController, UIApplication, UIPasteboard, UITextChecker, UIViewController,
    UIWindowScene,
};

const PLAIN: &str = "public.utf8-plain-text";
const HTML: &str = "public.html";

fn mtm() -> MainThreadMarker {
    MainThreadMarker::new().expect("UIKit is used from the main thread")
}

/// The pasteboard's HTML, if a page or another app put some there.
pub fn pasteboard_html() -> Option<String> {
    let data = UIPasteboard::generalPasteboard().dataForPasteboardType(&NSString::from_str(HTML))?;
    String::from_utf8(data.to_vec()).ok().filter(|s| !s.trim().is_empty())
}

/// The pasteboard's picture as PNG (or as the JPEG/GIF it is), with its
/// file extension.
pub fn pasteboard_picture() -> Option<(Vec<u8>, &'static str)> {
    let board = UIPasteboard::generalPasteboard();
    for (kind, ext) in [("public.png", "png"), ("public.jpeg", "jpg"), ("com.compuserve.gif", "gif")] {
        if let Some(data) = board.dataForPasteboardType(&NSString::from_str(kind)) {
            return Some((data.to_vec(), ext));
        }
    }
    // Photos and others offer a UIImage (HEIC and so on): as PNG.
    let image = unsafe { board.image() }?;
    let png = image.png_representation()?;
    Some((png.to_vec(), "png"))
}

/// The pasteboard's text.
pub fn pasteboard_text() -> Option<String> {
    unsafe { UIPasteboard::generalPasteboard().string() }.map(|s| s.to_string())
}

/// Put `text` on the pasteboard, with `html` beside it for apps that take
/// formatting.
pub fn set_pasteboard(text: &str, html: Option<&str>) {
    let board = UIPasteboard::generalPasteboard();
    let plain = NSString::from_str(text);
    let mut keys = vec![NSString::from_str(PLAIN)];
    let mut values: Vec<Retained<AnyObject>> = vec![Retained::into_super(Retained::into_super(plain))];
    if let Some(html) = html {
        keys.push(NSString::from_str(HTML));
        values.push(Retained::into_super(Retained::into_super(NSString::from_str(html))));
    }
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let values: Vec<&AnyObject> = values.iter().map(|v| &**v).collect();
    let item = NSDictionary::from_slices(&keys, &values);
    let items = NSArray::from_slice(&[&*item]);
    unsafe { board.setItems(&items) };
}

/// The view controller on top: the one a sheet is presented from.
fn top_controller(mtm: MainThreadMarker) -> Option<Retained<UIViewController>> {
    let app = UIApplication::sharedApplication(mtm);
    let scenes = app.connectedScenes();
    let mut root = None;
    for scene in scenes.iter() {
        if let Ok(scene) = scene.downcast::<UIWindowScene>() {
            let window = scene.keyWindow().or_else(|| scene.windows().firstObject());
            if let Some(controller) = window.and_then(|w| w.rootViewController()) {
                root = Some(controller);
                break;
            }
        }
    }
    let mut top = root?;
    while let Some(next) = top.presentedViewController() {
        top = next;
    }
    Some(top)
}

/// The share sheet for files: Save to Files, Mail, AirDrop and the rest.
pub fn share_files(paths: &[PathBuf]) {
    let mtm = mtm();
    let Some(top) = top_controller(mtm) else { return };
    let urls: Vec<Retained<NSURL>> = paths
        .iter()
        .map(|p| NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy())))
        .collect();
    let refs: Vec<&AnyObject> = urls.iter().map(|u| -> &AnyObject { u }).collect();
    let items = NSArray::from_slice(&refs);
    let controller = unsafe {
        UIActivityViewController::initWithActivityItems_applicationActivities(
            UIActivityViewController::alloc(mtm),
            &items,
            None,
        )
    };
    top.presentViewController_animated_completion(&controller, true, None);
}

// ---- spelling ---------------------------------------------------------------

/// The dictionary UITextChecker has for a script: the user's own
/// language first (`ru_RU`, `en_US`…).
fn language_for(kind: &str) -> Option<String> {
    thread_local! {
        static AVAILABLE: Vec<String> =
            UITextChecker::availableLanguages(mtm()).iter().map(|l| l.to_string()).collect();
    }
    let wanted = crate::scripts::languages(kind);
    AVAILABLE.with(|available| {
        let pick = |code: &str| available.iter().find(|a| *a == code || a.starts_with(&format!("{code}_"))).cloned();
        l10n::system_languages()
            .iter()
            .filter_map(|l| l.split(['-', '_']).next().map(str::to_string))
            .filter(|l| wanted.contains(&l.as_str()))
            .chain(wanted.iter().map(|s| s.to_string()))
            .find_map(|l| pick(&l))
    })
}

thread_local! {
    static CHECKER: Retained<UITextChecker> = UITextChecker::new(mtm());
}

/// The misspelled words of `text`, as byte ranges. Each stretch of one
/// script is checked with its own dictionary, so Russian and English mix.
pub fn misspelled(text: &str) -> Vec<Range<usize>> {
    // Atoms (pictures, inline HTML) are U+FFFC: a space for the checker.
    let clean: String = text.chars().map(|c| if c == '\u{FFFC}' { ' ' } else { c }).collect();
    let mut out = Vec::new();
    CHECKER.with(|checker| {
        for (run, kind) in runs(&clean) {
            let Some(language) = language_for(kind) else { continue };
            let language = NSString::from_str(&language);
            let piece = &clean[run.clone()];
            let string = NSString::from_str(piece);
            let total = piece.encode_utf16().count();
            let mut from = 0usize;
            while from < total {
                let found = checker.rangeOfMisspelledWordInString_range_startingAt_wrap_language(
                    &string,
                    NSRange::new(0, total),
                    from as isize,
                    false,
                    &language,
                );
                if found.length == 0 || found.location == usize::MAX || found.location < from {
                    break;
                }
                let start = byte_offset(piece, found.location);
                let end = byte_offset(piece, found.location + found.length);
                out.push(run.start + start..run.start + end);
                from = found.location + found.length;
            }
        }
    });
    out
}

/// What the dictionary suggests for `word`.
pub fn guesses(word: &str) -> Vec<String> {
    let kind = word.chars().find_map(script).unwrap_or("latin");
    let Some(language) = language_for(kind) else { return Vec::new() };
    let string = NSString::from_str(word);
    let len = word.encode_utf16().count();
    CHECKER.with(|checker| {
        checker
            .guessesForWordRange_inString_language(NSRange::new(0, len), &string, &NSString::from_str(&language))
            .map(|list| list.iter().map(|s| s.to_string()).take(5).collect())
            .unwrap_or_default()
    })
}

/// Add `word` to the user's dictionary.
pub fn learn(word: &str) {
    UITextChecker::learnWord(&NSString::from_str(word), mtm());
}

/// Stop flagging `word` while the app runs.
pub fn ignore(word: &str) {
    CHECKER.with(|checker| checker.ignoreWord(&NSString::from_str(word)));
}

// ---- iCloud -----------------------------------------------------------------

/// Ask iCloud for the newest version of `path` (a file in the iCloud
/// container); it arrives in the background. Nothing happens for a file
/// that is already current or not in iCloud.
pub fn start_downloading(path: &std::path::Path) {
    let Some(path) = path.to_str() else { return };
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    let _ = NSFileManager::defaultManager().startDownloadingUbiquitousItemAtURL_error(&url);
}

/// The app's iCloud Drive folder (`…/Documents` of its ubiquity container),
/// when the user is signed in to iCloud and the app is entitled to it.
/// Blocks for a moment the first time: call off the main thread.
pub fn icloud_documents() -> Option<PathBuf> {
    let manager = NSFileManager::defaultManager();
    let url = manager.URLForUbiquityContainerIdentifier(None)?;
    let path = PathBuf::from(url.path()?.to_string()).join("Documents");
    std::fs::create_dir_all(&path).ok()?;
    Some(path)
}
