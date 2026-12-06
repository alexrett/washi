//! Small pieces the screens are built of, sized for a finger.

use gpui_kit::component::{ActiveTheme as _, Theme};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub use washi_shared::direction::{Mirror, rtl};

/// The chevron that goes back: it points to the start edge.
pub fn back_chevron() -> &'static str {
    if rtl() { "chevron-right" } else { "chevron-left" }
}

/// The chevron of a row that opens something: it points to the end edge.
pub fn forward_chevron() -> &'static str {
    if rtl() { "chevron-left" } else { "chevron-right" }
}

/// A Lucide icon from the bundled set (`icons/<name>.svg`).
pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg().path(SharedString::from(format!("icons/{name}.svg"))).size(px(size)).flex_none().text_color(color)
}

/// A square button with an icon, 44 pt: Apple's smallest touch target.
pub fn icon_button(id: impl Into<ElementId>, name: &str, color: Hsla) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex_none()
        .size(px(44.))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(name, 22., color))
}

/// A text button in a navigation bar.
pub fn text_button(id: impl Into<ElementId>, label: impl Into<SharedString>, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex_none()
        .h(px(44.))
        .px(px(8.))
        .flex()
        .items_center()
        .text_size(px(17.))
        .text_color(theme.primary)
        .child(label.into())
}

/// The bar at the top of a screen: leading items, a centered title,
/// trailing items. `top` is the status bar's height.
pub fn nav_bar(window: &Window, title: impl IntoElement, leading: Vec<AnyElement>, trailing: Vec<AnyElement>, theme: &Theme) -> Div {
    let row = div()
        .relative()
        .h(px(48.))
        .px(px(4.))
        .flex()
        .row_dir()
        .items_center()
        .child(div().flex().row_dir().items_center().children(leading))
        .child(div().flex_1())
        .child(div().flex().row_dir().items_center().children(trailing))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(110.))
                .right(px(110.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(17.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(div().truncate().child(title)),
        );
    let bar = match top_slot(window) {
        Some(slot) => slot_header(window, slot),
        None => div().flex_none().pt(top_inset(window)),
    };
    bar.bg(theme.background).border_b_1().border_color(theme.border).child(row)
}

/// Room the system keeps for an app's bars outside the safe area, in window
/// points. On the iPhone Duo the status bar is a column at the side: closed,
/// or open on its side, `side` is in that column under the status icons;
/// open upright, `top` is beside them, above the safe area. Elsewhere both
/// are `None` and screens keep their buttons in their own headers.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct BarSlots {
    pub side: Option<Bounds<Pixels>>,
    pub top: Option<Bounds<Pixels>>,
    /// Where a header starts when the status icons are in the side column.
    pub head: Option<Pixels>,
    /// The part of `side` the system leaves clear now, for the rail.
    pub rail: Option<Bounds<Pixels>>,
}

pub fn bar_slots(window: &Window) -> BarSlots {
    #[cfg(target_os = "ios")]
    return crate::ios::bar_slots(window);
    #[cfg(not(target_os = "ios"))]
    {
        let _ = window;
        BarSlots::default()
    }
}

/// The fold of a foldable's open screen and the margins either side of it,
/// in window points (the iPhone Duo); `None` elsewhere.
pub fn fold(window: &Window) -> Option<Bounds<Pixels>> {
    #[cfg(target_os = "ios")]
    return crate::ios::fold(window);
    #[cfg(not(target_os = "ios"))]
    {
        let _ = window;
        None
    }
}

/// A wide window on its side (a tablet or the iPhone Duo open, in
/// landscape): room for two pages side by side.
pub fn is_spread(window: &Window) -> bool {
    let viewport = window.viewport_size();
    is_wide(window) && viewport.width > viewport.height
}

/// Where a fold running top to bottom divides the content (inside the side
/// safe-area insets) into two pages: the start page's width, then the
/// fold's own. None when there is no such fold or a page would be too
/// narrow.
pub fn fold_split(window: &Window) -> Option<(Pixels, Pixels)> {
    let viewport = window.viewport_size();
    let safe = window.insets().safe_area;
    let (start, end) = (safe.left, viewport.width - safe.right);
    fold(window)
        .filter(|f| f.size.height > f.size.width && f.left() - start > px(200.) && end - f.right() > px(200.))
        .map(|f| (if rtl() { end - f.right() } else { f.left() - start }, f.size.width))
}

/// Where a screen's header starts: under the status bar, or on the iPhone
/// Duo with its status icons at the side, clear of the rounded corners.
pub fn top_inset(window: &Window) -> Pixels {
    let safe = window.insets().safe_area.top;
    bar_slots(window).head.map_or(safe, |head| head.max(safe))
}

/// The top slot, for a screen that spans the window: a tablet's split view
/// and centered column don't line up with it.
pub fn top_slot(window: &Window) -> Option<Bounds<Pixels>> {
    bar_slots(window).top.filter(|_| !is_wide(window))
}

/// A screen's header whose row sits in the top slot: the header covers the
/// band down to the safe area, and its child lines up with the slot.
pub fn slot_header(window: &Window, slot: Bounds<Pixels>) -> Div {
    let safe = window.insets().safe_area;
    // Side insets are the root's padding; the slot is in window points.
    let content_right = window.viewport_size().width - safe.right;
    div()
        .flex_none()
        .h(safe.top.max(slot.bottom()))
        .pt(slot.top())
        .pl((slot.left() - safe.left).max(px(0.)))
        .pr((content_right - slot.right()).max(px(0.)))
}

/// A grouped section of rows, as in iOS Settings.
pub fn section(title: Option<SharedString>, footer: Option<SharedString>, rows: Vec<AnyElement>, theme: &Theme) -> Div {
    let mut list = div().mx(px(16.)).rounded(px(12.)).bg(theme.secondary).overflow_hidden().flex().flex_col();
    let count = rows.len();
    for (i, row) in rows.into_iter().enumerate() {
        list = list.child(row);
        if i + 1 < count {
            list = list.child(div().margin_s(px(16.)).h(px(0.5)).bg(theme.border));
        }
    }
    div()
        .flex()
        .flex_col()
        .pt(px(24.))
        .children(title.map(|t| {
            div()
                .px(px(32.))
                .pb(px(6.))
                .align_start()
                .text_size(px(13.))
                .text_color(theme.muted_foreground)
                .child(t.to_uppercase())
        }))
        .child(list)
        .children(footer.map(|f| div().px(px(32.)).pt(px(6.)).align_start().text_size(px(13.)).text_color(theme.muted_foreground).child(f)))
}

/// One row of a section: a label and whatever goes on the right.
pub fn row(id: impl Into<ElementId>, label: impl Into<SharedString>, trailing: Option<AnyElement>) -> Stateful<Div> {
    div()
        .id(id.into())
        .min_h(px(48.))
        .px(px(16.))
        .py(px(8.))
        .flex()
        .row_dir()
        .items_center()
        .gap(px(12.))
        .child(div().flex_1().min_w_0().align_start().text_size(px(17.)).child(label.into()))
        .children(trailing)
}

/// A checkmark when `on`, for a choice in a list.
pub fn check(on: bool, theme: &Theme) -> Option<AnyElement> {
    on.then(|| icon("check", 20., theme.primary).into_any_element())
}

/// A muted value and a chevron: a row that opens something.
pub fn disclosure(value: impl Into<SharedString>, theme: &Theme) -> AnyElement {
    div()
        .flex()
        .row_dir()
        .items_center()
        .gap(px(6.))
        .text_size(px(17.))
        .text_color(theme.muted_foreground)
        .child(div().max_w(px(180.)).truncate().child(value.into()))
        .child(icon(forward_chevron(), 18., theme.muted_foreground))
        .into_any_element()
}

/// A pill button, for chips over the keyboard and sheet actions.
pub fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, primary: bool, theme: &Theme) -> Stateful<Div> {
    let (bg, fg) = if primary { (theme.primary, theme.primary_foreground) } else { (theme.secondary, theme.foreground) };
    div()
        .id(id.into())
        .flex_none()
        .h(px(34.))
        .px(px(14.))
        .flex()
        .row_dir()
        .items_center()
        .gap(px(6.))
        .rounded(px(17.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(15.))
        .child(label.into())
}

/// A wide button at the bottom of a sheet.
pub fn wide_button(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: ButtonKind, theme: &Theme) -> Stateful<Div> {
    let (bg, fg) = match kind {
        ButtonKind::Primary => (theme.primary, theme.primary_foreground),
        ButtonKind::Plain => (theme.secondary, theme.foreground),
        ButtonKind::Danger => (theme.secondary, theme.danger),
    };
    div()
        .id(id.into())
        .h(px(50.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(17.))
        .font_weight(FontWeight::MEDIUM)
        .child(label.into())
}

#[derive(Clone, Copy)]
pub enum ButtonKind {
    Primary,
    Plain,
    Danger,
}

/// A row of a sheet's action list: icon and label.
pub fn action_row(id: impl Into<ElementId>, icon_name: &str, label: impl Into<SharedString>, danger: bool, theme: &Theme) -> Stateful<Div> {
    let color = if danger { theme.danger } else { theme.foreground };
    div()
        .id(id.into())
        // A long menu scrolls; its rows keep their height.
        .flex_none()
        .h(px(52.))
        .px(px(20.))
        .flex()
        .row_dir()
        .items_center()
        .gap(px(16.))
        .text_size(px(17.))
        .text_color(color)
        .child(icon(icon_name, 22., if danger { theme.danger } else { theme.muted_foreground }))
        .child(label.into())
}

/// Screens at least this wide (a tablet, either way up) show the note list
/// beside the note, and sheets as cards in the middle.
pub const WIDE: Pixels = px(700.);
/// The note list's width beside a note.
pub const SIDEBAR_WIDTH: Pixels = px(340.);

pub fn is_wide(window: &Window) -> bool {
    window.viewport_size().width >= WIDE
}

/// Whether this is a tablet: on iOS an iPad by its interface idiom (the
/// iPhone Duo's inner screen is iPad-sized and still an iPhone), on Android a
/// screen whose shorter side is 600 pt or more, as Android's own `sw600dp`
/// has it. The app notes it as it draws; texts that name the device read it.
static TABLET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn note_device(window: &Window, cx: &App) {
    let _ = cx;
    #[cfg(target_os = "ios")]
    TABLET.store(crate::ios::is_pad(window), std::sync::atomic::Ordering::Relaxed);
    // The window's own size, in points and without the keyboard: Android's
    // display size is only nominal (1920x1080), so every phone was a tablet.
    #[cfg(not(target_os = "ios"))]
    {
        let size = window.window_bounds().get_bounds().size;
        TABLET.store(size.width.min(size.height) >= px(600.), std::sync::atomic::Ordering::Relaxed);
    }
}

fn is_tablet() -> bool {
    TABLET.load(std::sync::atomic::Ordering::Relaxed)
}

/// A sheet over the screen: a dimmed backdrop (tap to close) and a panel
/// from the bottom that rises above the keyboard (a card in the middle on a
/// tablet).
pub fn sheet(
    window: &Window,
    content: impl IntoElement,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let insets = window.insets();
    let bottom = insets.ime.bottom.max(insets.safe_area.bottom) + px(8.);
    let on_close = std::rc::Rc::new(on_close);
    let close = on_close.clone();
    let wide = is_wide(window);
    let card = div()
        .id("sheet")
        .occlude()
        .flex()
        .flex_col()
        .bg(theme.background)
        .text_color(theme.foreground)
        .pt(px(8.))
        .on_click(|_, _, cx| cx.stop_propagation());
    // A phone's sheet rises from the bottom edge; a tablet's is a card in
    // the middle, above the keyboard.
    let card = if wide {
        let room = window.viewport_size().height - insets.ime.bottom.max(insets.safe_area.bottom) - top_inset(window) - px(48.);
        card.w(px(460.)).max_h(room).rounded(px(16.)).shadow_lg().pb(px(16.))
    } else {
        card.max_h(window.viewport_size().height - top_inset(window) - px(24.))
            .rounded_t(px(16.))
            // The bottom padding already lifts the content above the keyboard.
            .pb(bottom)
            .child(div().mx_auto().mb(px(8.)).w(px(36.)).h(px(5.)).rounded(px(3.)).bg(theme.border))
    };
    div()
        .id("sheet-backdrop")
        .absolute()
        .inset_0()
        .occlude()
        .bg(hsla(0., 0., 0., 0.35))
        // The backdrop fills the screen; the panel keeps clear of side cutouts.
        .pl(insets.safe_area.left)
        .pr(insets.safe_area.right)
        .flex()
        .flex_col()
        .when(wide, |d| d.items_center().justify_center().pt(top_inset(window)).pb(insets.ime.bottom))
        .when(!wide, |d| d.justify_end())
        .on_click(move |_, window, cx| close(window, cx))
        .child(card.child(div().id("sheet-body").flex().flex_col().min_h_0().overflow_y_scroll().child(content)))
        .into_any_element()
}

/// A sheet's title line.
pub fn sheet_title(text: impl Into<SharedString>) -> Div {
    div().px(px(20.)).pb(px(8.)).align_start().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).child(text.into())
}

/// The string key for this kind of device: the text says "iPhone", and
/// `<key>.ipad` "iPad"; on Android `<key>.android` says "phone" (and has no
/// Keychain), `<key>.tablet` "tablet".
pub fn on_device(key: &'static str) -> &'static str {
    let tablet = is_tablet();
    if cfg!(target_os = "android") {
        match (key, tablet) {
            ("mobile.storage.local", false) => "mobile.storage.local.android",
            ("mobile.storage.local", true) => "mobile.storage.local.tablet",
            ("mobile.git.token_note", false) => "mobile.git.token_note.android",
            ("mobile.git.token_note", true) => "mobile.git.token_note.tablet",
            ("mobile.git.token_placeholder", false) => "mobile.git.token_placeholder.android",
            ("mobile.git.token_placeholder", true) => "mobile.git.token_placeholder.tablet",
            (other, _) => other,
        }
    } else if tablet {
        match key {
            "mobile.storage.local" => "mobile.storage.local.ipad",
            "mobile.git.token_note" => "mobile.git.token_note.ipad",
            "mobile.icloud_unavailable" => "mobile.icloud_unavailable.ipad",
            other => other,
        }
    } else {
        key
    }
}
