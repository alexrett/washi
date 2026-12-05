//! The clipboard's rich flavors, which GPUI's clipboard (plain text,
//! images, file paths) does not expose: read HTML (or, on macOS, RTF
//! converted to HTML by AppKit) for rich paste, and add HTML to our own
//! copies.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::AnyThread as _;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{
        NSAttributedStringAppKitDocumentFormats as _, NSAttributedStringDocumentFormats as _,
        NSDocumentTypeDocumentAttribute, NSHTMLTextDocumentType, NSPasteboard, NSPasteboardTypeHTML,
        NSPasteboardTypeRTF,
    };
    use objc2_foundation::{NSArray, NSAttributedString, NSDictionary, NSRange, NSString};

    pub fn read_html() -> Option<String> {
        let pasteboard = NSPasteboard::generalPasteboard();
        let html = pasteboard.stringForType(unsafe { NSPasteboardTypeHTML })?;
        Some(html.to_string())
    }

    /// RTF on the pasteboard (TextEdit, Pages, Notes), as HTML.
    pub fn read_rtf_as_html() -> Option<String> {
        let pasteboard = NSPasteboard::generalPasteboard();
        let data = pasteboard.dataForType(unsafe { NSPasteboardTypeRTF })?;
        let text = unsafe {
            NSAttributedString::initWithRTF_documentAttributes(NSAttributedString::alloc(), &data, None)
        }?;
        let key = unsafe { NSDocumentTypeDocumentAttribute };
        let value: &AnyObject = unsafe { NSHTMLTextDocumentType }.as_ref();
        let attributes = NSDictionary::from_slices(&[key], &[value]);
        let range = NSRange::new(0, text.length());
        let html = unsafe { text.dataFromRange_documentAttributes_error(range, &attributes) }.ok()?;
        String::from_utf8(html.to_vec()).ok()
    }

    /// Add HTML to what is on the pasteboard (keeping the plain text and the
    /// editor's own markers already written).
    pub fn add_html(html: &str) {
        let pasteboard = NSPasteboard::generalPasteboard();
        let kind = unsafe { NSPasteboardTypeHTML };
        let types = NSArray::from_slice(&[kind]);
        unsafe { pasteboard.addTypes_owner(&types, None) };
        pasteboard.setString_forType(&NSString::from_str(html), kind);
    }
}

/// Windows' clipboard has HTML as "HTML Format" (CF_HTML: the markup
/// behind a header of byte offsets).
#[cfg(windows)]
mod imp {
    pub fn read_html() -> Option<String> {
        let _open = clipboard_win::Clipboard::new_attempts(10).ok()?;
        let format = clipboard_win::register_format("HTML Format")?;
        let mut out = Vec::new();
        clipboard_win::raw::get_html(format.get(), &mut out).ok()?;
        String::from_utf8(out).ok().filter(|html| !html.trim().is_empty())
    }

    pub fn read_rtf_as_html() -> Option<String> {
        None
    }

    /// Add HTML beside the plain text (and the editor's own markers) that
    /// GPUI has just put on the clipboard, without clearing them.
    pub fn add_html(html: &str) {
        let Ok(_open) = clipboard_win::Clipboard::new_attempts(10) else { return };
        if let Some(format) = clipboard_win::register_format("HTML Format") {
            let _ = clipboard_win::raw::set_without_clear(format.get(), cf_html(html).as_bytes());
        }
    }

    /// `fragment` wrapped as CF_HTML; the offsets count bytes of the whole.
    pub(super) fn cf_html(fragment: &str) -> String {
        const HEADER: &str =
            "Version:0.9\r\nStartHTML:0000000000\r\nEndHTML:0000000000\r\nStartFragment:0000000000\r\nEndFragment:0000000000\r\n";
        const BEFORE: &str = "<html><body>\r\n<!--StartFragment-->";
        const AFTER: &str = "<!--EndFragment-->\r\n</body></html>";
        let start_html = HEADER.len();
        let start_fragment = start_html + BEFORE.len();
        let end_fragment = start_fragment + fragment.len();
        let end_html = end_fragment + AFTER.len();
        format!(
            "Version:0.9\r\nStartHTML:{start_html:010}\r\nEndHTML:{end_html:010}\r\nStartFragment:{start_fragment:010}\r\nEndFragment:{end_fragment:010}\r\n{BEFORE}{fragment}{AFTER}"
        )
    }
}

/// On Linux the HTML of a copy in another app is read through arboard
/// (X11, or Wayland where the compositor offers data control). Our own
/// copies stay plain Markdown: the clipboard is GPUI's selection, and
/// taking it over for HTML would drop the text it holds.
#[cfg(target_os = "linux")]
mod imp {
    pub fn read_html() -> Option<String> {
        arboard::Clipboard::new().ok()?.get().html().ok().filter(|html| !html.trim().is_empty())
    }

    pub fn read_rtf_as_html() -> Option<String> {
        None
    }

    pub fn add_html(_html: &str) {}
}

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
mod imp {
    pub fn read_html() -> Option<String> {
        None
    }
    pub fn read_rtf_as_html() -> Option<String> {
        None
    }
    pub fn add_html(_html: &str) {}
}

pub use imp::{add_html, read_html, read_rtf_as_html};

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn cf_html_offsets_point_at_the_fragment() {
        let wrapped = super::imp::cf_html("<b>жирный</b>");
        let offset = |name: &str| -> usize {
            let at = wrapped.find(name).unwrap() + name.len();
            wrapped[at..at + 10].parse().unwrap()
        };
        assert_eq!(&wrapped[offset("StartFragment:")..offset("EndFragment:")], "<b>жирный</b>");
        assert!(wrapped[offset("StartHTML:")..].starts_with("<html>"));
        assert_eq!(offset("EndHTML:"), wrapped.len());
    }
}
