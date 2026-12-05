//! The system Back gesture and button. `MainActivity` hands Back to Rust
//! while the app says it has somewhere to go back to ([`set_back_enabled`]);
//! otherwise Android closes the app as usual.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use futures::channel::mpsc;
use jni::JNIEnv;
use jni::objects::JClass;

static PRESSES: Mutex<Option<mpsc::UnboundedSender<()>>> = Mutex::new(None);

/// 0 unknown, 1 off, 2 on: what `MainActivity` was last told.
static ENABLED: AtomicU8 = AtomicU8::new(0);

/// Back presses, from now on (a new call replaces the old receiver).
pub fn back_presses() -> mpsc::UnboundedReceiver<()> {
    let (tx, rx) = mpsc::unbounded();
    *PRESSES.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
    rx
}

/// Whether Back is the app's (`true`) or Android's. Cheap to call every
/// frame: the Activity hears only of changes.
pub fn set_back_enabled(enabled: bool) {
    let value = if enabled { 2 } else { 1 };
    if ENABLED.swap(value, Ordering::AcqRel) == value {
        return;
    }
    let result = crate::android_app().and_then(|app| {
        crate::jni_env::call_window_method(app, None, "setBackEnabled", "(Z)V", &[enabled.into()])
    });
    if let Err(error) = result {
        ENABLED.store(0, Ordering::Release);
        log::warn!("setBackEnabled: {error:#}");
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_malikov_washi_NativeBridge_nativeOnBack(_env: JNIEnv<'_>, _class: JClass<'_>) {
    if let Some(tx) = PRESSES.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = tx.unbounded_send(());
    }
    crate::platform::wake_run_loop();
}
