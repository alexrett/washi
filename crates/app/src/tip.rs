//! Hover tooltips for icon buttons: what the button does and, when it runs
//! an action, its current shortcut.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::*;

/// A tooltip builder for `.tooltip(…)`. The shortcut is looked up when the
/// tooltip opens, so a changed keymap shows at once.
pub fn tip(label: impl Into<SharedString>, action: Option<Box<dyn Action>>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label: SharedString = label.into();
    move |window, cx| {
        let mut tooltip = Tooltip::new(label.clone());
        if let Some(action) = &action {
            tooltip = tooltip.action(action.as_ref(), None);
        }
        tooltip.build(window, cx)
    }
}
