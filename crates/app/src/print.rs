//! File → Print: the document laid out as for PDF export, handed to the
//! system print panel (a sheet on the window), so printers, page ranges,
//! "Save as PDF" and the preview are all macOS's own.

use gpui_kit::*;

/// Show the print panel for `pdf` (a whole PDF file) as a sheet on `window`.
#[cfg(target_os = "macos")]
pub fn print_pdf(pdf: &[u8], title: &str, window: &Window) -> Result<(), String> {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSPrintInfo, NSView};
    use objc2_foundation::{NSData, NSString};
    use objc2_pdf_kit::{PDFDocument, PDFPrintScalingMode};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    let handle = HasWindowHandle::window_handle(window).map_err(|e| e.to_string())?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return Err("no window".into());
    };
    // SAFETY: the window's content view, alive while the window is.
    let view: &NSView = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
    let ns_window = view.window().ok_or("no window")?;
    let data = NSData::with_bytes(pdf);
    // SAFETY: plain PDFKit calls on the main thread with valid objects.
    unsafe {
        let document = PDFDocument::initWithData(PDFDocument::alloc(), &data).ok_or("the PDF could not be read")?;
        let info = NSPrintInfo::sharedPrintInfo();
        let operation = document
            .printOperationForPrintInfo_scalingMode_autoRotate(Some(&info), PDFPrintScalingMode::PageScaleDownToFit, true, mtm)
            .ok_or("printing is not available")?;
        operation.setJobTitle(Some(&NSString::from_str(title)));
        operation.setShowsPrintPanel(true);
        operation.setShowsProgressPanel(true);
        operation.runOperationModalForWindow_delegate_didRunSelector_contextInfo(&ns_window, None, None, std::ptr::null_mut());
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn print_pdf(_: &[u8], _: &str, _: &Window) -> Result<(), String> {
    Err("printing needs macOS".into())
}
