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
    UIActivityViewController, UIApplication, UIPasteboard, UITextChecker, UITraitEnvironment as _,
    UIUserInterfaceIdiom, UIView, UIViewController, UIWindowScene,
};

const PLAIN: &str = "public.utf8-plain-text";
const HTML: &str = "public.html";

fn mtm() -> MainThreadMarker {
    MainThreadMarker::new().expect("UIKit is used from the main thread")
}

/// Whether the window runs on an iPad, read from its own view's traits.
/// Screen size can't tell: the iPhone Duo's inner screen is as wide as a
/// small iPad and the device is still an iPhone.
pub fn is_pad(window: &gpui_kit::Window) -> bool {
    let Some(view) = native_view(window) else { return false };
    // SAFETY: read on the main thread, where the window draws.
    unsafe { view.traitCollection().userInterfaceIdiom() == UIUserInterfaceIdiom::Pad }
}

/// The window's own UIView.
fn native_view(window: &gpui_kit::Window) -> Option<&UIView> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    // GPUI's `Window::window_handle` is its own id; this is the native one.
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::UiKit(handle) = handle.as_raw() else { return None };
    // SAFETY: GPUI's iOS window hands out its own view, alive while the window is.
    Some(unsafe { handle.ui_view.cast::<UIView>().as_ref() })
}

/// Where iOS keeps room for an app's bars outside the safe area, from the
/// bar layout regions of iOS 27.1 (`UIViewLayoutRegion
/// layoutRegionForBarOnEdge:`). A region is taken only where it leaves the
/// safe area: in the iPhone Duo's status column (the side edge), or beside
/// its status icons above the safe area (the top edge, open upright). On
/// other devices every region lies inside the safe area, and on older
/// systems there are none.
pub fn bar_slots(window: &gpui_kit::Window) -> crate::ui::BarSlots {
    use gpui_kit::{Bounds, Pixels, point, px, size};
    use objc2::runtime::AnyClass;
    use objc2::{msg_send, sel};
    use objc2_ui_kit::UIEdgeInsets;

    let mut slots = crate::ui::BarSlots::default();
    let Some(view) = native_view(window) else { return slots };
    let Some(class) = AnyClass::get(c"UIViewLayoutRegion") else { return slots };
    // SAFETY: an NSObject method, on the main thread.
    let has_bars: bool = unsafe { msg_send![class, respondsToSelector: sel!(layoutRegionForBarOnEdge:extent:)] };
    if !has_bars {
        return slots;
    }
    let bounds = view.bounds();
    let safe = view.safeAreaInsets();
    let (w, h) = (bounds.size.width, bounds.size.height);
    let pt = |v: f64| px(v as f32);
    // UIRectEdge: top 1, left 2, right 8. A bar is 48 points thick, the
    // system's own default (the call without `extent` is iOS 27.2 only).
    let region = |edge: usize| -> Option<Bounds<Pixels>> {
        // SAFETY: both exist from iOS 27.1 on, checked above; the region is
        // an object, the insets a plain struct.
        let region: Option<Retained<AnyObject>> = unsafe { msg_send![class, layoutRegionForBarOnEdge: edge, extent: 48.0f64] };
        let region = region?;
        let i: UIEdgeInsets = unsafe { msg_send![view, edgeInsetsForLayoutRegion: &*region] };
        let (width, height) = (w - i.left - i.right, h - i.top - i.bottom);
        (width > 0. && height > 0.).then(|| Bounds { origin: point(pt(i.left), pt(i.top)), size: size(pt(width), pt(height)) })
    };
    // Half a point of slack for rounding.
    let right = region(8).filter(|r| safe.right > 0. && r.left() >= pt(w - safe.right - 0.5));
    let left = region(2).filter(|r| safe.left > 0. && r.right() <= pt(safe.left + 0.5));
    // Room for a column of buttons.
    slots.side = right.or(left).filter(|r| r.size.width >= px(44.) && r.size.height >= px(200.));
    // What the system covers now (a Live Activity in the Dynamic Island,
    // say) the rail leaves alone; with too little left, screens keep their
    // buttons in their headers.
    let covers = occlusions(view);
    slots.rail = slots.side.map(|side| clear_stretch(side, &covers, true));
    if slots.rail.is_some_and(|rail| rail.size.height < px(100.)) {
        slots.side = None;
        slots.rail = None;
    }
    let top = region(1).map(|top| clear_stretch(top, &covers, false));
    // Room for a title and a row of buttons.
    slots.top = top.filter(|r| r.top() < pt(safe.top - 0.5) && r.size.width >= px(300.) && r.size.height >= px(44.));
    // With the status icons in the side column nothing is above the safe
    // area, yet the system keeps top bars down from the rounded corners.
    slots.head = slots.side.and(top).map(|r| r.top()).filter(|t| *t > pt(safe.top));
    slots
}

/// The longest stretch of a slot (along it: down a column when `down`,
/// else across a row) that none of `covers` reaches into.
fn clear_stretch(slot: gpui_kit::Bounds<gpui_kit::Pixels>, covers: &[gpui_kit::Bounds<gpui_kit::Pixels>], down: bool) -> gpui_kit::Bounds<gpui_kit::Pixels> {
    use gpui_kit::{Bounds, Pixels, point, px, size};

    // A slot's span along and across it.
    let along = |b: &Bounds<Pixels>| if down { (b.top(), b.bottom()) } else { (b.left(), b.right()) };
    let across = |b: &Bounds<Pixels>| if down { (b.left(), b.right()) } else { (b.top(), b.bottom()) };
    let (start, end) = along(&slot);
    let (low, high) = across(&slot);
    let mut cuts: Vec<(Pixels, Pixels)> = covers
        .iter()
        // A point's overlap is rounding.
        .filter(|c| across(c).0 < high - px(1.) && across(c).1 > low + px(1.))
        .map(|c| (along(c).0.max(start), along(c).1.min(end)))
        .filter(|(a, b)| b > a)
        .collect();
    cuts.sort_by(|a, b| f32::from(a.0).total_cmp(&f32::from(b.0)));
    let (mut best, mut from) = ((start, start), start);
    for (a, b) in cuts {
        if a - from > best.1 - best.0 {
            best = (from, a);
        }
        from = from.max(b);
    }
    if end - from > best.1 - best.0 {
        best = (from, end);
    }
    if down {
        Bounds { origin: point(slot.left(), best.0), size: size(slot.size.width, best.1 - best.0) }
    } else {
        Bounds { origin: point(best.0, slot.top()), size: size(best.1 - best.0, slot.size.height) }
    }
}

/// Where the system covers the view now (iOS 27.1 occlusion regions, with
/// the margins it wants kept clear): the camera, the Dynamic Island grown
/// with a Live Activity and the like. The iOS backend reads them in its
/// layout pass too, so a change draws the window again.
fn occlusions(view: &UIView) -> Vec<gpui_kit::Bounds<gpui_kit::Pixels>> {
    use gpui_kit::{Bounds, point, px, size};
    use objc2::runtime::AnyClass;
    use objc2::{msg_send, sel};

    let Some(kinds) = AnyClass::get(c"UIViewReservedRegionKind") else { return Vec::new() };
    // SAFETY: NSObject and UIView methods, on the main thread; the
    // reserved-region calls exist from iOS 27.1 on, checked first.
    let has: bool = unsafe { msg_send![view, respondsToSelector: sel!(reservedRegionsOfKind:)] };
    if !has {
        return Vec::new();
    }
    let kind: Option<Retained<AnyObject>> = unsafe { msg_send![kinds, occlusionRegionKind] };
    let Some(kind) = kind else { return Vec::new() };
    let regions: Retained<NSArray<AnyObject>> = unsafe { msg_send![view, reservedRegionsOfKind: &*kind] };
    let pt = |v: f64| px(v as f32);
    regions
        .iter()
        .map(|region| {
            let frame = like(view.bounds(), unsafe { msg_send![&*region, frame] });
            Bounds { origin: point(pt(frame.origin.x), pt(frame.origin.y)), size: size(pt(frame.size.width), pt(frame.size.height)) }
        })
        .collect()
}

/// `value`, typed as `_`: a `msg_send!` reply takes the type it is given.
fn like<T>(_: T, value: T) -> T {
    value
}

/// The fold of the iPhone Duo's open screen, in window points, with the
/// margins iOS keeps clear either side of it: a "division" reserved region
/// (iOS 27.1), where a layout should divide in two. Taken while inactive
/// too, as when the device lies flat open.
pub fn fold(window: &gpui_kit::Window) -> Option<gpui_kit::Bounds<gpui_kit::Pixels>> {
    use gpui_kit::{Bounds, point, px, size};
    use objc2::runtime::AnyClass;
    use objc2::{msg_send, sel};

    let view = native_view(window)?;
    let kinds = AnyClass::get(c"UIViewReservedRegionKind")?;
    // SAFETY: NSObject and UIView methods, on the main thread; the
    // reserved-region calls exist from iOS 27.1 on, checked first.
    let has: bool = unsafe { msg_send![view, respondsToSelector: sel!(reservedRegionsOfKind:options:)] };
    if !has {
        return None;
    }
    let kind: Option<Retained<AnyObject>> = unsafe { msg_send![kinds, divisionRegionKind] };
    // Options: include inactive regions.
    let regions: Option<Retained<NSArray<AnyObject>>> = unsafe { msg_send![view, reservedRegionsOfKind: &*kind?, options: 1usize] };
    let region = regions?.iter().next()?;
    // The reply is a CGRect, the type `bounds` has.
    let frame = like(view.bounds(), unsafe { msg_send![&*region, frame] });
    let pt = |v: f64| px(v as f32);
    Some(Bounds { origin: point(pt(frame.origin.x), pt(frame.origin.y)), size: size(pt(frame.size.width), pt(frame.size.height)) })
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

