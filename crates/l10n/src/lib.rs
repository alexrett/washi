//! UI strings in the languages macOS offers.
//!
//! Each language is a flat JSON file in `locales/` (key → text), embedded at
//! build time; `en.json` is the source and the fallback. Texts may hold
//! `{name}` placeholders, filled by [`tf`]. The language follows the user's
//! macOS language order (including a per-app choice in System Settings →
//! General → Language & Region) unless the settings pick one.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

include!(concat!(env!("OUT_DIR"), "/catalogs.rs"));

/// Languages with their own names, in the order the settings list them.
/// The codes are Apple's (`.lproj` names).
pub const LANGUAGES: &[(&str, &str)] = &[
    ("en", "English"),
    ("ar", "العربية"),
    ("ca", "Català"),
    ("cs", "Čeština"),
    ("da", "Dansk"),
    ("de", "Deutsch"),
    ("el", "Ελληνικά"),
    ("es", "Español"),
    ("fi", "Suomi"),
    ("fr", "Français"),
    ("he", "עברית"),
    ("hi", "हिन्दी"),
    ("hr", "Hrvatski"),
    ("hu", "Magyar"),
    ("id", "Bahasa Indonesia"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("ms", "Bahasa Melayu"),
    ("nb", "Norsk bokmål"),
    ("nl", "Nederlands"),
    ("pl", "Polski"),
    ("pt-BR", "Português (Brasil)"),
    ("pt-PT", "Português (Portugal)"),
    ("ro", "Română"),
    ("ru", "Русский"),
    ("sk", "Slovenčina"),
    ("sv", "Svenska"),
    ("th", "ไทย"),
    ("tr", "Türkçe"),
    ("uk", "Українська"),
    ("vi", "Tiếng Việt"),
    ("zh-Hans", "简体中文"),
    ("zh-Hant", "繁體中文"),
];

struct Catalog {
    code: &'static str,
    texts: HashMap<String, &'static str>,
}

static CATALOG_LIST: LazyLock<Vec<Catalog>> = LazyLock::new(|| {
    CATALOGS
        .iter()
        .map(|(code, json)| {
            let texts: HashMap<String, String> = serde_json::from_str(json)
                .unwrap_or_else(|e| panic!("locales/{code}.json: {e}"));
            Catalog {
                code,
                texts: texts
                    .into_iter()
                    .map(|(k, v)| (k, &*Box::leak(native_keys(v).into_boxed_str())))
                    .collect(),
            }
        })
        .collect()
});

/// Texts name shortcuts the Mac way (⌘⇧O); elsewhere they read
/// Ctrl+Shift+O.
fn native_keys(text: String) -> String {
    if cfg!(any(target_os = "macos", target_os = "ios")) || !text.contains(['⌘', '⌥', '⇧', '⌃']) {
        return text;
    }
    pc_keys(&text)
}

fn pc_keys(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !matches!(c, '⌘' | '⌥' | '⇧' | '⌃') {
            out.push(c);
            continue;
        }
        let (mut ctrl, mut alt, mut shift) = (false, false, false);
        let mut m = Some(c);
        while let Some(c) = m {
            match c {
                '⌘' | '⌃' => ctrl = true,
                '⌥' => alt = true,
                _ => shift = true,
            }
            m = chars.next_if(|c| matches!(c, '⌘' | '⌥' | '⇧' | '⌃'));
        }
        let mods: Vec<&str> =
            [(ctrl, "Ctrl"), (alt, "Alt"), (shift, "Shift")].into_iter().filter(|(on, _)| *on).map(|(_, n)| n).collect();
        out.push_str(&mods.join("+"));
        // "⌘-click": the modifier is the whole shortcut.
        let mut rest = chars.clone();
        if rest.next() == Some('-') && rest.next().is_some_and(char::is_alphabetic) {
            chars.next();
            out.push('+');
            continue;
        }
        match chars.peek() {
            Some('↩') => {
                chars.next();
                out.push_str("+Enter");
            }
            Some(c) if !c.is_whitespace() => out.push('+'),
            _ => {}
        }
    }
    out
}

const NONE: usize = usize::MAX;
static CURRENT: AtomicUsize = AtomicUsize::new(NONE);

fn index_of(code: &str) -> Option<usize> {
    CATALOG_LIST.iter().position(|c| c.code == code)
}

fn english() -> &'static Catalog {
    &CATALOG_LIST[index_of("en").expect("en.json")]
}

fn current_catalog() -> &'static Catalog {
    let mut ix = CURRENT.load(Ordering::Relaxed);
    if ix == NONE {
        set_language(None);
        ix = CURRENT.load(Ordering::Relaxed);
    }
    CATALOG_LIST.get(ix).unwrap_or_else(english)
}

/// The text for `key` in the current language (English if it lacks one).
pub fn t(key: &'static str) -> &'static str {
    let catalog = current_catalog();
    catalog
        .texts
        .get(key)
        .or_else(|| english().texts.get(key))
        .copied()
        .unwrap_or_else(|| {
            debug_assert!(false, "no text for {key}");
            key
        })
}

/// [`t`] with `{name}` placeholders filled in.
pub fn tf(key: &'static str, args: &[(&str, &dyn Display)]) -> String {
    let mut text = t(key).to_string();
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), &value.to_string());
    }
    text
}

/// Switch the language: a code from [`LANGUAGES`], or `None` to follow the
/// system. Unknown codes follow the system too.
pub fn set_language(choice: Option<&str>) {
    let code = choice
        .and_then(|c| index_of(c).map(|_| c))
        .unwrap_or_else(|| best_match(&system_languages()));
    let ix = index_of(code).or_else(|| index_of("en")).unwrap_or(0);
    CURRENT.store(ix, Ordering::Relaxed);
}

/// The current language's code.
pub fn language() -> &'static str {
    current_catalog().code
}

/// The user's preferred languages, most preferred first (BCP 47 tags such as
/// `ru-RU`, `zh-Hans-CN`).
pub fn system_languages() -> Vec<String> {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        use core_foundation::array::{CFArray, CFArrayRef};
        use core_foundation::base::TCFType;
        use core_foundation::string::CFString;
        unsafe extern "C" {
            fn CFLocaleCopyPreferredLanguages() -> CFArrayRef;
        }
        // SAFETY: a "Copy" function: we own the returned array of strings.
        let list = unsafe { CFLocaleCopyPreferredLanguages() };
        if list.is_null() {
            return Vec::new();
        }
        let list: CFArray<CFString> = unsafe { CFArray::wrap_under_create_rule(list) };
        list.iter().map(|s| s.to_string()).collect()
    }
    #[cfg(windows)]
    {
        windows_languages()
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", windows)))]
    {
        // `LANGUAGE` lists them in order (GNU gettext; Washi's Android
        // Activity sets it from the system's), `LANG` has one.
        let list = std::env::var("LANGUAGE").unwrap_or_default();
        let mut languages: Vec<String> =
            list.split(':').filter(|l| !l.is_empty()).map(|l| l.replace('_', "-")).collect();
        if languages.is_empty() {
            languages.extend(
                std::env::var("LANG").ok().map(|l| l.split('.').next().unwrap_or("").replace('_', "-")),
            );
        }
        languages
    }
}

/// Windows' display languages, most preferred first (`ru-RU`, …).
#[cfg(windows)]
fn windows_languages() -> Vec<String> {
    const MUI_LANGUAGE_NAME: u32 = 0x8;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserPreferredUILanguages(flags: u32, count: *mut u32, buffer: *mut u16, len: *mut u32) -> i32;
    }
    let (mut count, mut len) = (0u32, 0u32);
    // SAFETY: the first call only reports the buffer length; the second
    // fills a buffer of that length with NUL-separated names.
    unsafe {
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut len) == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u16; len as usize];
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buffer.as_mut_ptr(), &mut len) == 0 {
            return Vec::new();
        }
        buffer
            .split(|&u| u == 0)
            .filter(|name| !name.is_empty())
            .map(String::from_utf16_lossy)
            .collect()
    }
}

/// The first of `preferred` we have, by Apple's rules of thumb: script
/// subtags pick Chinese, a region picks Portuguese, otherwise the language
/// alone. English when nothing matches.
pub fn best_match(preferred: &[impl AsRef<str>]) -> &'static str {
    for tag in preferred {
        if let Some(code) = match_tag(tag.as_ref()) {
            return code;
        }
    }
    "en"
}

fn match_tag(tag: &str) -> Option<&'static str> {
    let tag = tag.replace('_', "-").to_lowercase();
    let parts: Vec<&str> = tag.split('-').collect();
    let lang = *parts.first()?;
    let has = |sub: &str| parts[1..].contains(&sub);
    let code = match lang {
        "zh" if has("hant") || has("tw") || has("hk") || has("mo") => "zh-Hant",
        "zh" => "zh-Hans",
        "pt" if has("br") || parts.len() == 1 => "pt-BR",
        "pt" => "pt-PT",
        "no" | "nn" => "nb",
        "iw" => "he",
        "in" => "id",
        _ => return LANGUAGES.iter().map(|(c, _)| *c).find(|c| *c == lang),
    };
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            let Some(len) = rest[start..].find('}') else { break };
            out.insert(rest[start..start + len + 1].to_string());
            rest = &rest[start + len + 1..];
        }
        out
    }

    #[test]
    fn every_language_has_every_text() {
        let en = english();
        let codes: BTreeSet<&str> = CATALOG_LIST.iter().map(|c| c.code).collect();
        let listed: BTreeSet<&str> = LANGUAGES.iter().map(|(c, _)| *c).collect();
        assert_eq!(codes, listed, "locales/*.json and LANGUAGES differ");
        for catalog in CATALOG_LIST.iter() {
            for (key, text) in &en.texts {
                let Some(theirs) = catalog.texts.get(key) else {
                    panic!("{}.json lacks {key}", catalog.code);
                };
                assert!(!theirs.trim().is_empty(), "{}.json: {key} is empty", catalog.code);
                assert_eq!(
                    placeholders(text),
                    placeholders(theirs),
                    "{}.json: {key} placeholders",
                    catalog.code
                );
            }
            for key in catalog.texts.keys() {
                assert!(en.texts.contains_key(key), "{}.json: unknown key {key}", catalog.code);
            }
        }
    }

    /// Every key the code asks for exists, and every key is used somewhere.
    #[test]
    fn keys_match_the_code() {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let prefixes = [
            "menu", "command", "settings", "keymap", "dialog", "status", "conflict", "sidebar",
            "document", "table", "preview", "image", "plist", "ai", "git", "stats", "default_app", "present", "inspector", "find", "search", "quick_open", "spell", "code", "mobile", "split",
        ];
        let mut used = BTreeSet::new();
        for krate in ["app", "editor", "mobile", "shared", "xtask"] {
            let mut stack = vec![crates.join(krate).join("src")];
            while let Some(dir) = stack.pop() {
                for entry in std::fs::read_dir(&dir).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        stack.push(path);
                        continue;
                    }
                    if path.extension().is_none_or(|e| e != "rs") {
                        continue;
                    }
                    let source = std::fs::read_to_string(&path).unwrap();
                    // `"menu.file"`-like literals; quotes elsewhere don't matter.
                    for (start, _) in source.match_indices('"') {
                        let rest = &source[start + 1..];
                        let Some(len) = rest.find('"') else { continue };
                        let literal = &rest[..len];
                        let is_key = literal.split_once('.').is_some_and(|(head, rest)| {
                            prefixes.contains(&head)
                                && !rest.is_empty()
                                && rest.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
                        });
                        if is_key && !literal.ends_with(".json") {
                            used.insert(literal.to_string());
                        }
                    }
                }
            }
        }
        let en: BTreeSet<String> = english().texts.keys().cloned().collect();
        let missing: Vec<_> = used.difference(&en).collect();
        let unused: Vec<_> = en.difference(&used).collect();
        assert!(missing.is_empty(), "not in en.json: {missing:?}");
        assert!(unused.is_empty(), "never used: {unused:?}");
    }

    #[test]
    fn system_tags_pick_our_languages() {
        assert_eq!(best_match(&["ru-RU", "en-US"]), "ru");
        assert_eq!(best_match(&["de-AT"]), "de");
        assert_eq!(best_match(&["zh-Hans-CN"]), "zh-Hans");
        assert_eq!(best_match(&["zh-HK"]), "zh-Hant");
        assert_eq!(best_match(&["pt-PT"]), "pt-PT");
        assert_eq!(best_match(&["pt"]), "pt-BR");
        assert_eq!(best_match(&["nb-NO"]), "nb");
        assert_eq!(best_match(&["kk-KZ", "es-419"]), "es");
        assert_eq!(best_match(&["xx"]), "en");
    }

    #[test]
    fn mac_shortcuts_read_as_pc_ones() {
        assert_eq!(pc_keys("Open Folder… (⌘⇧O)"), "Open Folder… (Ctrl+Shift+O)");
        assert_eq!(pc_keys("Zoom with ⌘+ / ⌘− / ⌘0."), "Zoom with Ctrl++ / Ctrl+− / Ctrl+0.");
        assert_eq!(pc_keys("⌘-click to open: {url}"), "Ctrl+click to open: {url}");
        assert_eq!(pc_keys("⌘↩ applies, Esc closes"), "Ctrl+Enter applies, Esc closes");
        assert_eq!(pc_keys("Done. ⌘Z undoes it."), "Done. Ctrl+Z undoes it.");
        assert_eq!(pc_keys("(⌘/ leaves the source)"), "(Ctrl+/ leaves the source)");
        assert_eq!(pc_keys("⌥⌘F"), "Ctrl+Alt+F");
    }

    #[test]
    fn placeholders_fill() {
        set_language(Some("en"));
        assert_eq!(tf("status.exported", &[("name", &"a.pdf")]), "Exported: a.pdf");
        set_language(Some("ru"));
        assert_eq!(language(), "ru");
        assert_eq!(t("dialog.cancel"), "Отмена");
    }
}
