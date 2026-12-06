//! Washi from the Microsoft Store runs from an MSIX package
//! (packaging/windows/msix). Windows then keeps the files the app creates
//! under AppData (settings, the session, files in %TEMP%) in a folder of the
//! package's own: Washi sees them at their usual paths, other programs
//! don't see them at all, and they go when the app is uninstalled. A file
//! handed to another program has to be somewhere that program can read.

use std::path::PathBuf;

/// The package family name (`AlexMalikov.WashiMarkdownNotes_q6tx44cxyzswt`)
/// when Washi runs from a package, `None` otherwise.
#[cfg(windows)]
pub fn family_name() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentPackageFamilyName(length: *mut u32, name: *mut u16) -> i32;
    }
    // A family name has at most 64 + 1 + 13 characters.
    let mut name = [0u16; 128];
    let mut length = name.len() as u32;
    // SAFETY: `length` holds the buffer's size in UTF-16 units, as the call
    // expects; it returns APPMODEL_ERROR_NO_PACKAGE outside a package.
    let status = unsafe { GetCurrentPackageFamilyName(&mut length, name.as_mut_ptr()) };
    // On success `length` counts the closing NUL.
    let length = (length as usize).min(name.len()).saturating_sub(1);
    (status == 0 && length > 0).then(|| String::from_utf16_lossy(&name[..length]))
}

#[cfg(not(windows))]
pub fn family_name() -> Option<String> {
    None
}

/// Where to put a file another program opens (the PDF that File → Print
/// hands to the system's viewer): the temp folder, or in a package its
/// TempState folder, which is a real folder every program can read.
pub fn shared_temp_dir() -> PathBuf {
    family_name()
        .zip(std::env::var_os("LOCALAPPDATA"))
        .map(|(family, local)| PathBuf::from(local).join("Packages").join(family).join("TempState"))
        .unwrap_or_else(std::env::temp_dir)
}
