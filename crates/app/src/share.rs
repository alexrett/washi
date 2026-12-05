//! The system Share menu (AirDrop, Messages, Mail, Notes…) for a file,
//! shown under a point of the window.

use std::path::Path;

use gpui_kit::*;

/// Only macOS has a share menu for us to show; elsewhere Share is hidden.
pub const AVAILABLE: bool = cfg!(target_os = "macos");

/// Show the macOS share picker for `path`, pointing at `anchor` (window
/// coordinates, origin top left).
#[cfg(target_os = "macos")]
pub fn share_file(path: &Path, anchor: Bounds<Pixels>, window: &Window) {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{NSSharingServicePicker, NSView};
    use objc2_foundation::{NSArray, NSPoint, NSRect, NSRectEdge, NSSize, NSString, NSURL};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Some(_mtm) = MainThreadMarker::new() else { return };
    let Ok(handle) = HasWindowHandle::window_handle(window) else { return };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else { return };
    // SAFETY: the window's content view, alive while the window is.
    let view: &NSView = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let items: Retained<NSArray<AnyObject>> = NSArray::from_retained_slice(&[Retained::into_super(Retained::into_super(url))]);
    let flipped = view.isFlipped();
    let height = view.frame().size.height;
    let (x, w, h) = (f64::from(anchor.origin.x), f64::from(anchor.size.width), f64::from(anchor.size.height));
    let top = f64::from(anchor.origin.y);
    let y = if flipped { top } else { height - top - h };
    let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    // Below the anchor: the bottom edge, whichever way the view's y runs.
    let edge = if flipped { NSRectEdge::MaxY } else { NSRectEdge::MinY };
    // SAFETY: an array of NSURLs, as the picker expects.
    let picker = unsafe { NSSharingServicePicker::initWithItems(NSSharingServicePicker::alloc(), &items) };
    picker.showRelativeToRect_ofView_preferredEdge(rect, view, edge);
}

#[cfg(not(target_os = "macos"))]
pub fn share_file(_: &Path, _: Bounds<Pixels>, _: &Window) {}
