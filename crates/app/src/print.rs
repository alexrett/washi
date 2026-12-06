//! File → Print: the document laid out as for PDF export, handed to the
//! system print panel (a sheet on the window), so printers, page ranges,
//! "Save as PDF" and the preview are all macOS's own. Elsewhere the PDF
//! opens in the system's viewer, which prints it.

use gpui_kit::*;

/// Show the print panel for `pdf` (a whole PDF file) as a sheet on `window`.
#[cfg(target_os = "macos")]
pub fn print_pdf(pdf: &[u8], title: &str, window: &Window, _: &App) -> Result<(), String> {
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
pub fn print_pdf(pdf: &[u8], title: &str, _: &Window, cx: &App) -> Result<(), String> {
    // The viewer is another program: a Store copy's %TEMP% is out of its sight.
    let dir = crate::packaged::shared_temp_dir().join("washi-print");
    let name: String = title.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    let name = if name.trim().is_empty() { "Washi".to_string() } else { name };
    let file = dir.join(format!("{name}.pdf"));
    std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&file, pdf)).map_err(|e| e.to_string())?;
    cx.open_with_system(&file);
    Ok(())
}
