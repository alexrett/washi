//! What the iPhone gets from UIKit (`ios.rs`), on Android, through the
//! app's Java side (`crates/android`, `MainActivity`): the clipboard's HTML
//! and pictures, the share sheet and the system spell checker. Android has
//! no iCloud.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::PathBuf;

use anyhow::Result;
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject, JObjectArray, JString, JValue};

use crate::scripts::{byte_offset, runs, script};

/// Calls `method` on the Activity; a failure is logged and gives `None`.
fn call<T>(what: &str, f: impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> Result<T>) -> Option<T> {
    match gpui_android::with_activity(f) {
        Ok(value) => Some(value),
        Err(error) => {
            log::warn!("{what}: {error:#}");
            None
        }
    }
}

fn string(env: &mut JNIEnv<'_>, value: JObject<'_>) -> Result<Option<String>> {
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(env.get_string(&JString::from(value))?.into()))
}

fn strings(env: &mut JNIEnv<'_>, value: JObject<'_>) -> Result<Vec<String>> {
    if value.is_null() {
        return Ok(Vec::new());
    }
    let array = JObjectArray::from(value);
    let len = env.get_array_length(&array)?;
    let mut out = Vec::with_capacity(len as usize);
    for i in 0..len {
        let item = env.get_object_array_element(&array, i)?;
        out.extend(string(env, item)?);
    }
    Ok(out)
}

// ---- clipboard ------------------------------------------------------------------

/// The clipboard's HTML, when what was copied has formatting.
pub fn pasteboard_html() -> Option<String> {
    call("readClipboardHtml", |env, activity| {
        let html = env.call_method(activity, "readClipboardHtml", "()Ljava/lang/String;", &[])?.l()?;
        string(env, html)
    })
    .flatten()
    .filter(|html| !html.trim().is_empty())
}

/// The clipboard's picture: its bytes and file extension.
pub fn pasteboard_picture() -> Option<(Vec<u8>, &'static str)> {
    call("readClipboardImage", |env, activity| {
        let image = env
            .call_method(activity, "readClipboardImage", "()Ldev/malikov/washi/ClipboardImage;", &[])?
            .l()?;
        if image.is_null() {
            return Ok(None);
        }
        let mime = env.get_field(&image, "mimeType", "Ljava/lang/String;")?.l()?;
        let mime = string(env, mime)?.unwrap_or_default();
        let bytes = env.get_field(&image, "bytes", "[B")?.l()?;
        let bytes = env.convert_byte_array(jni::objects::JByteArray::from(bytes))?;
        let ext = match mime.as_str() {
            "image/jpeg" => "jpg",
            "image/gif" => "gif",
            "image/webp" => "webp",
            _ => "png",
        };
        Ok(Some((bytes, ext)))
    })
    .flatten()
}

/// The clipboard's text.
pub fn pasteboard_text() -> Option<String> {
    call("readClipboardText", |env, activity| {
        let text = env.call_method(activity, "readClipboardText", "()Ljava/lang/String;", &[])?.l()?;
        string(env, text)
    })
    .flatten()
}

/// Put `text` on the clipboard, with `html` for apps that take formatting.
pub fn set_pasteboard(text: &str, html: Option<&str>) {
    call("writeClipboard", |env, activity| {
        let text = env.new_string(text)?;
        let html = match html {
            Some(html) => JObject::from(env.new_string(html)?),
            None => JObject::null(),
        };
        env.call_method(
            activity,
            "writeClipboard",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            &[JValue::Object(&text), JValue::Object(&html)],
        )?;
        Ok(())
    });
}

// ---- share ------------------------------------------------------------------------

/// The share sheet for `paths` (files in the app's folders).
pub fn share_files(paths: &[PathBuf]) {
    call("shareFiles", |env, activity| {
        let class = env.find_class("java/lang/String")?;
        let array = env.new_object_array(paths.len() as i32, class, JObject::null())?;
        for (i, path) in paths.iter().enumerate() {
            let path = env.new_string(path.to_string_lossy())?;
            env.set_object_array_element(&array, i as i32, path)?;
        }
        env.call_method(activity, "shareFiles", "([Ljava/lang/String;)V", &[JValue::Object(&array)])?;
        Ok(())
    });
}

// ---- spelling ---------------------------------------------------------------------

/// Answers kept per text: the spell checker is another app (Gboard), asked
/// over IPC, and the editor asks again for every paragraph it lays out.
const CACHE_LIMIT: usize = 512;

#[derive(Default)]
struct Spelling {
    misspelled: HashMap<String, Vec<Range<usize>>>,
    /// Words added from the spelling chips, kept in a file.
    learned: Option<HashSet<String>>,
    /// Words to skip until the app quits.
    ignored: HashSet<String>,
}

thread_local! {
    static SPELLING: RefCell<Spelling> = RefCell::default();
}

fn learned_file() -> PathBuf {
    crate::settings::support_dir().join("learned-words.txt")
}

impl Spelling {
    fn learned(&mut self) -> &mut HashSet<String> {
        self.learned.get_or_insert_with(|| {
            std::fs::read_to_string(learned_file())
                .map(|text| text.lines().map(str::to_string).filter(|w| !w.is_empty()).collect())
                .unwrap_or_default()
        })
    }

    fn skipped(&mut self, word: &str) -> bool {
        self.ignored.contains(word) || self.learned().contains(word)
    }
}

/// The spell checker's language for a script: the user's own language in
/// it (`ru-RU`, `en-GB`…), else the script's most common one.
fn language_for(kind: &str) -> String {
    let wanted = crate::scripts::languages(kind);
    l10n::system_languages()
        .into_iter()
        .find(|tag| tag.split(['-', '_']).next().is_some_and(|code| wanted.contains(&code)))
        .unwrap_or_else(|| wanted[0].to_string())
}

/// Misspelled words of one stretch of text, in UTF-16 units relative to it;
/// `None` when the spell checker didn't answer.
fn check(piece: &str, language: &str) -> Option<Vec<(usize, usize)>> {
    call("misspelledWords", |env, activity| {
        let text = env.new_string(piece)?;
        let language = env.new_string(language)?;
        let found = env
            .call_method(
                activity,
                "misspelledWords",
                "(Ljava/lang/String;Ljava/lang/String;)[I",
                &[JValue::Object(&text), JValue::Object(&language)],
            )?
            .l()?;
        if found.is_null() {
            return Ok(None);
        }
        let array = JIntArray::from(found);
        let len = env.get_array_length(&array)? as usize;
        let mut values = vec![0i32; len];
        env.get_int_array_region(&array, 0, &mut values)?;
        Ok(Some(values.chunks_exact(2).map(|pair| (pair[0].max(0) as usize, pair[1].max(0) as usize)).collect()))
    })
    .flatten()
}

/// The misspelled words of `text`, as byte ranges. Each stretch of one
/// script is checked with its own dictionary, so Russian and English mix.
pub fn misspelled(text: &str) -> Vec<Range<usize>> {
    if let Some(found) = SPELLING.with_borrow(|s| s.misspelled.get(text).cloned()) {
        return found;
    }
    // Atoms (pictures, inline HTML) are U+FFFC: a space for the checker.
    let clean: String = text.chars().map(|c| if c == '\u{FFFC}' { ' ' } else { c }).collect();
    let mut out = Vec::new();
    let mut answered = true;
    for (run, kind) in runs(&clean) {
        let piece = &clean[run.clone()];
        let Some(found) = check(piece, &language_for(kind)) else {
            answered = false;
            continue;
        };
        for (start, len) in found {
            let start_byte = byte_offset(piece, start);
            let end_byte = byte_offset(piece, start + len);
            if end_byte > start_byte {
                out.push(run.start + start_byte..run.start + end_byte);
            }
        }
    }
    SPELLING.with_borrow_mut(|s| {
        out.retain(|range| !s.skipped(&text[range.clone()]));
        // Without an answer, ask again next time.
        if !answered {
            return;
        }
        if s.misspelled.len() >= CACHE_LIMIT {
            s.misspelled.clear();
        }
        s.misspelled.insert(text.to_string(), out.clone());
    });
    out
}

/// What the spell checker suggests for `word`.
pub fn guesses(word: &str) -> Vec<String> {
    let kind = word.chars().find_map(script).unwrap_or("latin");
    let language = language_for(kind);
    call("spellingGuesses", |env, activity| {
        let word = env.new_string(word)?;
        let language = env.new_string(&language)?;
        let found = env
            .call_method(
                activity,
                "spellingGuesses",
                "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;",
                &[JValue::Object(&word), JValue::Object(&language)],
            )?
            .l()?;
        strings(env, found)
    })
    .unwrap_or_default()
    .into_iter()
    .take(5)
    .collect()
}

/// Add `word` to the user's dictionary (Washi's own: apps can't write
/// Android's).
pub fn learn(word: &str) {
    SPELLING.with_borrow_mut(|s| {
        s.learned().insert(word.to_string());
        let mut words: Vec<&String> = s.learned().iter().collect();
        words.sort();
        let text: String = words.iter().map(|w| format!("{w}\n")).collect();
        let file = learned_file();
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(error) = std::fs::write(&file, text) {
            log::warn!("spelling: keeping learned words: {error}");
        }
        s.misspelled.clear();
    });
}

/// Stop flagging `word` while the app runs.
pub fn ignore(word: &str) {
    SPELLING.with_borrow_mut(|s| {
        s.ignored.insert(word.to_string());
        s.misspelled.clear();
    });
}

// ---- iCloud -------------------------------------------------------------------------

/// Nothing to download: Android has no iCloud.
pub fn start_downloading(_path: &std::path::Path) {}

/// Android has no iCloud Drive.
pub fn icloud_documents() -> Option<PathBuf> {
    None
}
