//! The macOS pasteboard's rich flavors, which GPUI's clipboard (plain text,
//! images, file paths) does not expose: read HTML (or RTF, converted to
//! HTML by AppKit) for rich paste, and add HTML to our own copies.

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

#[cfg(not(target_os = "macos"))]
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
