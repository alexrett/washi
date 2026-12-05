//! Windows the system leaves undecorated (GNOME on Wayland draws no title
//! bar for apps) get Washi's own window buttons and resize edges. Under
//! server-side decorations, and on Windows and macOS, nothing is added.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Whether Washi has to draw this window's frame itself.
pub fn client_decorated(window: &Window) -> bool {
    cfg!(target_os = "linux") && matches!(window.window_decorations(), Decorations::Client { .. })
}

/// Minimize, maximize and close for the end of a title bar; `close` runs
/// for the close button.
pub fn window_buttons(window: &Window, cx: &App, close: impl Fn(&mut Window, &mut App) + 'static) -> Option<AnyElement> {
    if !client_decorated(window) {
        return None;
    }
    let theme = cx.theme();
    let (muted, foreground, hover) = (theme.muted_foreground, theme.foreground, theme.secondary_hover);
    let (danger, danger_foreground) = (theme.danger, theme.danger_foreground);
    let button = move |id: &'static str, icon: IconName, is_close: bool| {
        div()
            .id(id)
            .flex_none()
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.))
            .cursor_pointer()
            .text_color(muted)
            .hover(move |s| if is_close { s.bg(danger).text_color(danger_foreground) } else { s.bg(hover).text_color(foreground) })
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(Icon::new(icon).size(px(14.)))
    };
    let supported = window.window_controls();
    let close = Rc::new(close);
    Some(
        div()
            .flex()
            .flex_row()
            .flex_none()
            .items_center()
            .gap(px(2.))
            .ml(px(6.))
            .when(supported.minimize, |d| {
                d.child(button("window-minimize", IconName::WindowMinimize, false).on_click(|_, window, cx| {
                    cx.stop_propagation();
                    window.minimize_window();
                }))
            })
            .when(supported.maximize, |d| {
                let icon = if window.is_maximized() { IconName::WindowRestore } else { IconName::WindowMaximize };
                d.child(button("window-maximize", icon, false).on_click(|_, window, cx| {
                    cx.stop_propagation();
                    window.zoom_window();
                }))
            })
            .child(button("window-close", IconName::WindowClose, true).on_click(move |_, window, cx| {
                cx.stop_propagation();
                close(window, cx);
            }))
            .into_any_element(),
    )
}

/// Invisible strips along the window's edges and corners that resize it;
/// put them last in a `relative` root. None when the window isn't ours to
/// frame, or is maximized.
pub fn resize_edges(window: &Window) -> Option<AnyElement> {
    let Decorations::Client { tiling } = window.window_decorations() else { return None };
    if !cfg!(target_os = "linux") || window.is_maximized() || window.is_fullscreen() {
        return None;
    }
    const EDGE: Pixels = px(5.);
    const CORNER: Pixels = px(10.);
    let strip = |id: &'static str, edge: ResizeEdge, cursor: CursorStyle| {
        div()
            .id(id)
            .absolute()
            .cursor(cursor)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                window.start_window_resize(edge);
            })
    };
    let (top, bottom, left, right) = (!tiling.top, !tiling.bottom, !tiling.left, !tiling.right);
    Some(
        div()
            .absolute()
            .inset_0()
            .when(top, |d| d.child(strip("resize-top", ResizeEdge::Top, CursorStyle::ResizeUpDown).top_0().left(CORNER).right(CORNER).h(EDGE)))
            .when(bottom, |d| {
                d.child(strip("resize-bottom", ResizeEdge::Bottom, CursorStyle::ResizeUpDown).bottom_0().left(CORNER).right(CORNER).h(EDGE))
            })
            .when(left, |d| {
                d.child(strip("resize-left", ResizeEdge::Left, CursorStyle::ResizeLeftRight).left_0().top(CORNER).bottom(CORNER).w(EDGE))
            })
            .when(right, |d| {
                d.child(strip("resize-right", ResizeEdge::Right, CursorStyle::ResizeLeftRight).right_0().top(CORNER).bottom(CORNER).w(EDGE))
            })
            .when(top && left, |d| {
                d.child(strip("resize-top-left", ResizeEdge::TopLeft, CursorStyle::ResizeUpLeftDownRight).top_0().left_0().size(CORNER))
            })
            .when(top && right, |d| {
                d.child(strip("resize-top-right", ResizeEdge::TopRight, CursorStyle::ResizeUpRightDownLeft).top_0().right_0().size(CORNER))
            })
            .when(bottom && left, |d| {
                d.child(strip("resize-bottom-left", ResizeEdge::BottomLeft, CursorStyle::ResizeUpRightDownLeft).bottom_0().left_0().size(CORNER))
            })
            .when(bottom && right, |d| {
                d.child(strip("resize-bottom-right", ResizeEdge::BottomRight, CursorStyle::ResizeUpLeftDownRight).bottom_0().right_0().size(CORNER))
            })
            .into_any_element(),
    )
}
