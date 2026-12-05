//! The interface's reading direction. Arabic and Hebrew lay Washi out
//! right to left: rows run from the right, sidebars and chevrons swap
//! sides. Text inside a note follows its own direction instead (GPUI's
//! `bidi.rs` and gpui-base's list and table mirroring).

use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::base::LayoutDirection;
use gpui_kit::*;

static RTL: AtomicBool = AtomicBool::new(false);

/// Sets the direction for `language` (Washi's own setting, not the
/// system's): for Washi's screens ([`rtl`]) and for gpui-kit's components,
/// which read their own global.
pub fn apply(language: &str, cx: &mut App) {
    let direction = LayoutDirection::from_locale(language);
    RTL.store(direction.is_rtl(), Ordering::Relaxed);
    direction.set_global(cx);
}

/// Whether the interface reads right to left.
pub fn rtl() -> bool {
    RTL.load(Ordering::Relaxed)
}

/// Styles by the reading direction ([`rtl`]): `s` is the start edge (left,
/// or right in Arabic and Hebrew), `e` the end edge.
pub trait Mirror: Styled + Sized {
    /// A row whose first child sits on the start edge.
    fn row_dir(self) -> Self {
        if rtl() { self.flex_row_reverse() } else { self.flex_row() }
    }
    fn pad_s(self, length: impl Into<DefiniteLength> + Clone) -> Self {
        if rtl() { self.pr(length) } else { self.pl(length) }
    }
    fn pad_e(self, length: impl Into<DefiniteLength> + Clone) -> Self {
        if rtl() { self.pl(length) } else { self.pr(length) }
    }
    fn margin_s(self, length: impl Into<Length> + Clone) -> Self {
        if rtl() { self.mr(length) } else { self.ml(length) }
    }
    fn margin_e(self, length: impl Into<Length> + Clone) -> Self {
        if rtl() { self.ml(length) } else { self.mr(length) }
    }
    fn inset_s(self, length: impl Into<Length> + Clone) -> Self {
        if rtl() { self.right(length) } else { self.left(length) }
    }
    fn inset_e(self, length: impl Into<Length> + Clone) -> Self {
        if rtl() { self.left(length) } else { self.right(length) }
    }
    /// Pinned to the start edge.
    fn start_0(self) -> Self {
        if rtl() { self.right_0() } else { self.left_0() }
    }
    /// Pinned to the end edge.
    fn end_0(self) -> Self {
        if rtl() { self.left_0() } else { self.right_0() }
    }
    /// A hairline on the start edge.
    fn border_s1(self) -> Self {
        if rtl() { self.border_r_1() } else { self.border_l_1() }
    }
    /// A hairline on the end edge.
    fn border_e1(self) -> Self {
        if rtl() { self.border_l_1() } else { self.border_r_1() }
    }
    /// The top corner on the start edge.
    fn rounded_ts(self, radius: impl Into<AbsoluteLength> + Clone) -> Self {
        if rtl() { self.rounded_tr(radius) } else { self.rounded_tl(radius) }
    }
    /// The top corner on the end edge.
    fn rounded_te(self, radius: impl Into<AbsoluteLength> + Clone) -> Self {
        if rtl() { self.rounded_tl(radius) } else { self.rounded_tr(radius) }
    }
    /// Children packed against the end edge.
    fn justify_e(self) -> Self {
        if rtl() { self.justify_start() } else { self.justify_end() }
    }
    fn align_start(self) -> Self {
        if rtl() { self.text_right() } else { self.text_left() }
    }
}

impl<T: Styled> Mirror for T {}
