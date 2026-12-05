//! Washi as the default app for Markdown files: whether it is, and making
//! it so with one click (a banner in the window, a row in Settings).
//!
//! Only the release app (bundle id `dev.malikov.washi`) takes part: the dev
//! build declares no document types, and `cargo run` has no bundle. On
//! Linux it is `xdg-mime` with Washi's menu entry; Windows lets no app make
//! itself the default.

use gpui_kit::*;

/// Where things stand, kept as a global so the window and Settings agree.
#[derive(Default)]
pub struct DefaultApp {
    /// `None`: this build can't be the default app (dev build, other OS).
    pub is_default: Option<bool>,
    /// Why the last attempt failed.
    pub error: Option<String>,
    pub busy: bool,
}

impl Global for DefaultApp {}

pub fn init(cx: &mut App) {
    cx.set_global(DefaultApp {
        is_default: imp::available().then(imp::is_default),
        ..Default::default()
    });
}

/// Check again (the user may have changed it in Finder meanwhile).
pub fn refresh(cx: &mut App) {
    if !imp::available() || cx.global::<DefaultApp>().busy {
        return;
    }
    let now = Some(imp::is_default());
    if cx.global::<DefaultApp>().is_default != now {
        cx.global_mut::<DefaultApp>().is_default = now;
        cx.refresh_windows();
    }
}

pub fn get(cx: &App) -> &DefaultApp {
    cx.global::<DefaultApp>()
}

/// Ask the system to open Markdown files with this app.
pub fn make_default(cx: &mut App) {
    if !imp::available() || cx.global::<DefaultApp>().busy {
        return;
    }
    cx.global_mut::<DefaultApp>().busy = true;
    cx.refresh_windows();
    let (tx, rx) = futures::channel::oneshot::channel::<Result<(), String>>();
    imp::make_default(Box::new(move |result| {
        let _ = tx.send(result);
    }));
    cx.spawn(async move |cx| {
        let result = rx.await.unwrap_or_else(|_| Err("no answer from the system".into()));
        cx.update(|cx| {
            let state = cx.global_mut::<DefaultApp>();
            state.busy = false;
            match result {
                // Launch Services may still answer with the old app for a
                // moment; the call itself succeeded.
                Ok(()) => {
                    state.is_default = Some(true);
                    state.error = None;
                }
                Err(e) => state.error = Some(e),
            }
            cx.refresh_windows();
        });
    })
    .detach();
}

#[cfg(target_os = "macos")]
mod imp {
    use std::sync::Mutex;

    use block2::RcBlock;
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSBundle, NSError, NSString};
    use objc2_uniform_type_identifiers::UTType;

    const BUNDLE_ID: &str = "dev.malikov.washi";
    const MARKDOWN: &str = "net.daringfireball.markdown";

    fn bundle_id(bundle: &NSBundle) -> Option<String> {
        bundle.bundleIdentifier().map(|id| id.to_string())
    }

    pub fn available() -> bool {
        bundle_id(&NSBundle::mainBundle()).as_deref() == Some(BUNDLE_ID)
    }

    fn markdown() -> Option<objc2::rc::Retained<UTType>> {
        UTType::typeWithIdentifier(&NSString::from_str(MARKDOWN))
    }

    /// Any copy of Washi counts: they are one app to Launch Services.
    pub fn is_default() -> bool {
        let Some(markdown) = markdown() else { return false };
        NSWorkspace::sharedWorkspace()
            .URLForApplicationToOpenContentType(&markdown)
            .and_then(|url| NSBundle::bundleWithURL(&url))
            .and_then(|bundle| bundle_id(&bundle))
            .as_deref()
            == Some(BUNDLE_ID)
    }

    pub fn make_default(done: Box<dyn FnOnce(Result<(), String>) + Send>) {
        let Some(markdown) = markdown() else {
            return done(Err(format!("unknown type {MARKDOWN}")));
        };
        let app = NSBundle::mainBundle().bundleURL();
        // The handler runs once, on some queue; the block type wants `Fn`.
        let done = Mutex::new(Some(done));
        let handler = RcBlock::new(move |error: *mut NSError| {
            let result = match unsafe { error.as_ref() } {
                None => Ok(()),
                Some(error) => Err(error.localizedDescription().to_string()),
            };
            if let Some(done) = done.lock().ok().and_then(|mut d| d.take()) {
                done(result);
            }
        });
        NSWorkspace::sharedWorkspace().setDefaultApplicationAtURL_toOpenContentType_completionHandler(
            &app,
            &markdown,
            Some(&handler),
        );
    }
}

/// Linux: through `xdg-mime`, once Washi's menu entry is installed
/// (`install.sh` puts `dev.malikov.washi.desktop` in place).
#[cfg(target_os = "linux")]
mod imp {
    use std::path::PathBuf;
    use std::process::Command;

    const DESKTOP: &str = "dev.malikov.washi.desktop";
    const TYPES: [&str; 2] = ["text/markdown", "text/x-markdown"];

    fn application_dirs() -> Vec<PathBuf> {
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
        let data_dirs = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
        data_home
            .into_iter()
            .chain(data_dirs.split(':').filter(|d| !d.is_empty()).map(PathBuf::from))
            .map(|d| d.join("applications"))
            .collect()
    }

    pub fn available() -> bool {
        application_dirs().iter().any(|d| d.join(DESKTOP).is_file())
            && Command::new("xdg-mime").arg("--version").output().is_ok_and(|o| o.status.success())
    }

    pub fn is_default() -> bool {
        Command::new("xdg-mime")
            .args(["query", "default", TYPES[0]])
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == DESKTOP)
    }

    pub fn make_default(done: Box<dyn FnOnce(Result<(), String>) + Send>) {
        std::thread::spawn(move || {
            let result = Command::new("xdg-mime")
                .args(["default", DESKTOP])
                .args(TYPES)
                .output()
                .map_err(|e| e.to_string())
                .and_then(|o| {
                    if o.status.success() {
                        Ok(())
                    } else {
                        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
                    }
                });
            done(result);
        });
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
mod imp {
    pub fn available() -> bool {
        false
    }
    pub fn is_default() -> bool {
        false
    }
    pub fn make_default(done: Box<dyn FnOnce(Result<(), String>) + Send>) {
        done(Err("not supported".into()));
    }
}
