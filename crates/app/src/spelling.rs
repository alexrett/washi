//! Spelling through the system's dictionaries (NSSpellChecker): the words
//! it doesn't know, guesses for one, and learning one. Languages are told
//! apart automatically, so Russian and English in one note both work.

#[cfg(target_os = "macos")]
use std::ops::Range;

/// UTF-16 offset `units` into `text` as a byte offset.
#[cfg(target_os = "macos")]
fn byte_offset(text: &str, units: usize) -> usize {
    let mut seen = 0;
    for (at, ch) in text.char_indices() {
        if seen >= units {
            return at;
        }
        seen += ch.len_utf16();
    }
    text.len()
}

/// The writing system of a letter, for picking the dictionary.
#[cfg(target_os = "macos")]
fn script(c: char) -> Option<&'static str> {
    if !c.is_alphabetic() {
        None
    } else if ('\u{0400}'..='\u{04FF}').contains(&c) {
        Some("cyrillic")
    } else if ('\u{0370}'..='\u{03FF}').contains(&c) {
        Some("greek")
    } else {
        Some("other")
    }
}

/// Runs of `text` written in one script: (byte range, script).
#[cfg(target_os = "macos")]
fn runs(text: &str) -> Vec<(Range<usize>, &'static str)> {
    let mut out: Vec<(Range<usize>, &'static str)> = Vec::new();
    for (at, c) in text.char_indices() {
        let Some(kind) = script(c) else { continue };
        match out.last_mut() {
            Some((range, last)) if *last == kind => range.end = at + c.len_utf8(),
            _ => out.push((at..at + c.len_utf8(), kind)),
        }
    }
    out
}

/// The dictionary for Cyrillic text: the first Cyrillic language the user
/// has (Russian, Ukrainian…), if any.
#[cfg(target_os = "macos")]
fn cyrillic_language() -> Option<String> {
    use objc2_app_kit::NSSpellChecker;
    let available: Vec<String> = NSSpellChecker::sharedSpellChecker()
        .availableLanguages()
        .iter()
        .map(|l| l.to_string())
        .collect();
    let preferred = ["ru", "uk", "be", "bg", "sr", "kk"];
    let system: Vec<String> = l10n::system_languages();
    system
        .iter()
        .filter_map(|l| l.split(['-', '_']).next().map(str::to_string))
        .chain(preferred.iter().map(|s| s.to_string()))
        .filter(|l| preferred.contains(&l.as_str()))
        .find(|l| available.iter().any(|a| a == l || a.starts_with(&format!("{l}_"))))
}

/// The misspelled words of `text`, as byte ranges. Each stretch of one
/// script is checked with its own dictionary, so Russian and English mix.
#[cfg(target_os = "macos")]
pub fn misspelled(text: &str) -> Vec<Range<usize>> {
    use objc2_app_kit::NSSpellChecker;
    use objc2_foundation::NSString;
    thread_local! {
        static CYRILLIC: Option<String> = cyrillic_language();
    }
    let checker = NSSpellChecker::sharedSpellChecker();
    checker.setAutomaticallyIdentifiesLanguages(true);
    // Atoms (pictures, inline HTML) are U+FFFC: a space for the checker.
    let clean: String = text.chars().map(|c| if c == '\u{FFFC}' { ' ' } else { c }).collect();
    let mut out = Vec::new();
    for (run, kind) in runs(&clean) {
        let piece = &clean[run.clone()];
        let language = match kind {
            "cyrillic" => CYRILLIC.with(|l| l.clone()).map(|l| NSString::from_str(&l)),
            _ => None,
        };
        let string = NSString::from_str(piece);
        let total = piece.encode_utf16().count();
        let mut from = 0usize;
        while from < total {
            // SAFETY: a null word count is allowed.
            let found = unsafe {
                checker.checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount(
                    &string,
                    from as isize,
                    language.as_deref(),
                    false,
                    0,
                    std::ptr::null_mut(),
                )
            };
            if found.length == 0 || found.location == usize::MAX || found.location < from {
                break;
            }
            let start = byte_offset(piece, found.location);
            let end = byte_offset(piece, found.location + found.length);
            out.push(run.start + start..run.start + end);
            from = found.location + found.length;
        }
    }
    out
}

/// What the dictionary suggests for `text[range]` (in its script's language).
#[cfg(target_os = "macos")]
pub fn guesses(text: &str, range: Range<usize>) -> Vec<String> {
    use objc2_app_kit::NSSpellChecker;
    use objc2_foundation::{NSRange, NSString};
    let Some(word) = text.get(range) else { return Vec::new() };
    let checker = NSSpellChecker::sharedSpellChecker();
    let cyrillic = word.chars().any(|c| script(c) == Some("cyrillic"));
    let language = if cyrillic { cyrillic_language() } else { Some("en".to_string()) };
    let language = language.map(|l| NSString::from_str(&l));
    let string = NSString::from_str(word);
    let len = word.encode_utf16().count();
    let found = checker
        .guessesForWordRange_inString_language_inSpellDocumentWithTag(NSRange::new(0, len), &string, language.as_deref(), 0)
        .map(|list| list.iter().map(|s| s.to_string()).take(6).collect::<Vec<_>>())
        .unwrap_or_default();
    if !found.is_empty() || cyrillic {
        return found;
    }
    // Another Latin-script language: let the checker pick.
    checker
        .guessesForWordRange_inString_language_inSpellDocumentWithTag(NSRange::new(0, len), &string, None, 0)
        .map(|list| list.iter().map(|s| s.to_string()).take(6).collect())
        .unwrap_or_default()
}

/// Add `word` to the user's dictionary (shared with other Mac apps).
#[cfg(target_os = "macos")]
pub fn learn(word: &str) {
    objc2_app_kit::NSSpellChecker::sharedSpellChecker().learnWord(&objc2_foundation::NSString::from_str(word));
}

/// Stop flagging `word` in this session (tag 0, the one checks use).
#[cfg(target_os = "macos")]
pub fn ignore(word: &str) {
    objc2_app_kit::NSSpellChecker::sharedSpellChecker().ignoreWord_inSpellDocumentWithTag(&objc2_foundation::NSString::from_str(word), 0);
}

// Elsewhere the text is split into words here, and each word is looked up
// in the dictionaries of the user's languages written in its script:
// Windows' own spell checkers, or the Hunspell dictionaries Linux
// distributions install. A script with no dictionary is left alone.

#[cfg(not(target_os = "macos"))]
pub use other::{guesses, ignore, learn, misspelled};

#[cfg(not(target_os = "macos"))]
mod other {
    use std::collections::HashSet;
    use std::ops::Range;
    use std::sync::{LazyLock, Mutex};

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(super) enum Script {
        Latin,
        Cyrillic,
        Greek,
        Hebrew,
        Arabic,
    }

    pub(super) fn script_of(c: char) -> Option<Script> {
        let script = match c as u32 {
            0x0400..=0x052F => Script::Cyrillic,
            0x0370..=0x03FF | 0x1F00..=0x1FFF => Script::Greek,
            0x05D0..=0x05EA => Script::Hebrew,
            0x0620..=0x064A | 0x066E..=0x06D3 => Script::Arabic,
            0x41..=0x5A | 0x61..=0x7A | 0xC0..=0x24F | 0x1E00..=0x1EFF if c.is_alphabetic() => Script::Latin,
            _ => return None,
        };
        Some(script)
    }

    /// Combining marks (accents, niqqud, harakat) belong to their letter.
    fn is_mark(c: char) -> bool {
        matches!(c as u32, 0x0300..=0x036F | 0x0591..=0x05C7 | 0x064B..=0x065F | 0x0670)
    }

    /// The script a language is written in.
    pub(super) fn language_script(code: &str) -> Script {
        match code.split(['-', '_']).next().unwrap_or("") {
            "ru" | "uk" | "be" | "bg" | "sr" | "mk" | "kk" => Script::Cyrillic,
            "el" => Script::Greek,
            "he" | "yi" => Script::Hebrew,
            "ar" | "fa" | "ur" => Script::Arabic,
            _ => Script::Latin,
        }
    }

    /// The words of `text` worth checking, as byte ranges with their script:
    /// letters of one script, an apostrophe or hyphen between two of them
    /// included. Words in tokens that look like code, links or addresses,
    /// acronyms and single letters are skipped.
    pub(super) fn words(text: &str) -> Vec<(Range<usize>, Script)> {
        let mut out = Vec::new();
        let mut token_start = 0;
        for token in text.split_inclusive(char::is_whitespace) {
            let start = token_start;
            token_start += token.len();
            if token.chars().any(|c| c.is_ascii_digit() || "@/\\_:<>{}=#".contains(c)) {
                continue;
            }
            let chars: Vec<(usize, char)> = token.char_indices().collect();
            let mut i = 0;
            while i < chars.len() {
                let Some(script) = script_of(chars[i].1) else {
                    i += 1;
                    continue;
                };
                let from = chars[i].0;
                let mut j = i + 1;
                loop {
                    match chars.get(j) {
                        Some(&(_, c)) if script_of(c) == Some(script) || is_mark(c) => j += 1,
                        Some(&(_, '\'' | '’' | '-')) if chars.get(j + 1).is_some_and(|&(_, c)| script_of(c) == Some(script)) => j += 2,
                        _ => break,
                    }
                }
                let to = chars.get(j).map_or(token.len(), |&(at, _)| at);
                let word = &token[from..to];
                // "e.g", "example.com": a dot inside isn't prose.
                let dotted = chars.get(j).is_some_and(|&(_, c)| c == '.') && chars.get(j + 1).is_some_and(|&(_, c)| c.is_alphabetic());
                let letters = word.chars().filter(|c| c.is_alphabetic()).count();
                let acronym = letters > 1 && word.chars().filter(|c| c.is_alphabetic()).all(char::is_uppercase);
                if letters > 1 && !acronym && !dotted {
                    out.push((start + from..start + to, script));
                }
                i = j;
            }
        }
        out
    }

    /// Words "Ignore"d in this session.
    static IGNORED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

    /// The languages to load dictionaries for, most preferred first, one per
    /// language: the system's, the interface's, then English.
    pub(super) fn wanted_languages() -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let tags = l10n::system_languages().into_iter().chain([l10n::language().to_string(), "en-US".to_string()]);
        for tag in tags {
            let base = tag.split(['-', '_']).next().unwrap_or("").to_lowercase();
            if !base.is_empty() && !out.iter().any(|t| t.split(['-', '_']).next() == Some(base.as_str())) {
                out.push(tag);
            }
        }
        out.truncate(5);
        out
    }

    pub fn misspelled(text: &str) -> Vec<Range<usize>> {
        let ignored = IGNORED.lock().map(|i| i.clone()).unwrap_or_default();
        words(text)
            .into_iter()
            .filter(|(range, script)| {
                let word = &text[range.clone()];
                !ignored.contains(word) && imp::accepts(word, *script) == Some(false)
            })
            .map(|(range, _)| range)
            .collect()
    }

    pub fn guesses(text: &str, range: Range<usize>) -> Vec<String> {
        let Some(word) = text.get(range) else { return Vec::new() };
        let Some(script) = word.chars().find_map(script_of) else { return Vec::new() };
        let mut found = imp::suggest(word, script);
        found.truncate(6);
        found
    }

    pub fn learn(word: &str) {
        if let Some(script) = word.chars().find_map(script_of) {
            imp::learn(word, script);
        }
    }

    pub fn ignore(word: &str) {
        if let Ok(mut ignored) = IGNORED.lock() {
            ignored.insert(word.to_string());
        }
    }

    #[cfg(windows)]
    mod imp {
        use super::{Script, language_script, wanted_languages};
        use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
        use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
        use windows::core::{HSTRING, PWSTR};

        thread_local! {
            /// Windows' spell checkers for the user's languages (COM objects
            /// stay on the thread that made them: the UI thread).
            static CHECKERS: Vec<(Script, ISpellChecker)> = load();
        }

        fn load() -> Vec<(Script, ISpellChecker)> {
            // SAFETY: plain COM calls; GPUI has initialized COM on this thread.
            unsafe {
                let factory: ISpellCheckerFactory = match CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER) {
                    Ok(factory) => factory,
                    Err(_) => return Vec::new(),
                };
                wanted_languages()
                    .into_iter()
                    .filter_map(|tag| {
                        let tag = HSTRING::from(tag);
                        if !factory.IsSupported(&tag).ok()?.as_bool() {
                            return None;
                        }
                        let checker = factory.CreateSpellChecker(&tag).ok()?;
                        Some((language_script(&tag.to_string()), checker))
                    })
                    .collect()
            }
        }

        /// Whether a dictionary for `script` knows `word`; None without one.
        pub(super) fn accepts(word: &str, script: Script) -> Option<bool> {
            CHECKERS.with(|checkers| {
                let mut any = false;
                for (_, checker) in checkers.iter().filter(|(s, _)| *s == script) {
                    any = true;
                    // SAFETY: COM calls on the checker's own thread.
                    let clean = unsafe {
                        checker.Check(&HSTRING::from(word)).is_ok_and(|errors| {
                            let mut error = None;
                            errors.Next(&mut error).is_err() || error.is_none()
                        })
                    };
                    if clean {
                        return Some(true);
                    }
                }
                any.then_some(false)
            })
        }

        pub(super) fn suggest(word: &str, script: Script) -> Vec<String> {
            CHECKERS.with(|checkers| {
                let mut out: Vec<String> = Vec::new();
                for (_, checker) in checkers.iter().filter(|(s, _)| *s == script) {
                    // SAFETY: COM calls; each string the enumerator hands out
                    // is ours to free.
                    unsafe {
                        let Ok(list) = checker.Suggest(&HSTRING::from(word)) else { continue };
                        loop {
                            let mut item = [PWSTR::null()];
                            if list.Next(&mut item, None).0 != 0 || item[0].is_null() {
                                break;
                            }
                            if let Ok(text) = item[0].to_string() && !out.contains(&text) {
                                out.push(text);
                            }
                            CoTaskMemFree(Some(item[0].0 as _));
                        }
                    }
                }
                out
            })
        }

        /// Into Windows' user dictionary, which every app's checker shares.
        pub(super) fn learn(word: &str, script: Script) {
            CHECKERS.with(|checkers| {
                if let Some((_, checker)) = checkers.iter().find(|(s, _)| *s == script) {
                    // SAFETY: a COM call on the checker's own thread.
                    let _ = unsafe { checker.Add(&HSTRING::from(word)) };
                }
            });
        }
    }

    #[cfg(target_os = "linux")]
    mod imp {
        use super::{Script, language_script, wanted_languages};
        use std::collections::HashSet;
        use std::path::{Path, PathBuf};
        use std::sync::{LazyLock, Mutex};

        struct Dictionary {
            script: Script,
            words: spellbook::Dictionary,
        }

        static DICTIONARIES: LazyLock<Vec<Dictionary>> = LazyLock::new(|| {
            let dirs = dictionary_dirs();
            wanted_languages()
                .iter()
                .filter_map(|tag| {
                    let (aff, dic) = find(&dirs, tag)?;
                    let words = spellbook::Dictionary::new(&std::fs::read_to_string(aff).ok()?, &std::fs::read_to_string(dic).ok()?).ok()?;
                    Some(Dictionary { script: language_script(tag), words })
                })
                .collect()
        });

        /// Words added with "Learn", kept beside the settings.
        static LEARNED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| {
            let words = std::fs::read_to_string(learned_path()).unwrap_or_default();
            Mutex::new(words.lines().map(str::to_string).filter(|w| !w.is_empty()).collect())
        });

        fn learned_path() -> PathBuf {
            note_core::settings::Settings::default_path(crate::APP_ID).with_file_name("words.txt")
        }

        fn dictionary_dirs() -> Vec<PathBuf> {
            let mut dirs: Vec<PathBuf> = dirs::data_dir().map(|d| d.join("hunspell")).into_iter().collect();
            dirs.extend(
                ["/usr/share/hunspell", "/usr/share/myspell/dicts", "/usr/share/myspell", "/usr/local/share/hunspell"]
                    .into_iter()
                    .map(PathBuf::from),
            );
            dirs.into_iter().filter(|d| d.is_dir()).collect()
        }

        /// `ru-RU` → ru_RU.aff/.dic, else any ru_*, else ru.
        fn find(dirs: &[PathBuf], tag: &str) -> Option<(PathBuf, PathBuf)> {
            let mut parts = tag.split(['-', '_']);
            let lang = parts.next()?.to_lowercase();
            let region = parts.find(|p| p.len() == 2).map(str::to_uppercase);
            let pair = |dir: &Path, stem: &str| {
                let (aff, dic) = (dir.join(format!("{stem}.aff")), dir.join(format!("{stem}.dic")));
                (aff.is_file() && dic.is_file()).then_some((aff, dic))
            };
            let exact = region.map(|r| format!("{lang}_{r}")).or_else(|| (lang == "en").then(|| "en_US".to_string()));
            for dir in dirs {
                if let Some(found) = exact.as_deref().and_then(|stem| pair(dir, stem)) {
                    return Some(found);
                }
            }
            for dir in dirs {
                let mut stems: Vec<String> = std::fs::read_dir(dir)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter_map(|e| e.file_name().to_str()?.strip_suffix(".dic").map(str::to_string))
                    .filter(|stem| stem == &lang || stem.starts_with(&format!("{lang}_")))
                    .collect();
                stems.sort();
                if let Some(found) = stems.iter().find_map(|stem| pair(dir, stem)) {
                    return Some(found);
                }
            }
            None
        }

        pub(super) fn accepts(word: &str, script: Script) -> Option<bool> {
            if LEARNED.lock().is_ok_and(|l| l.contains(word)) {
                return Some(true);
            }
            let mut any = false;
            for dictionary in DICTIONARIES.iter().filter(|d| d.script == script) {
                any = true;
                if dictionary.words.check(word) {
                    return Some(true);
                }
            }
            any.then_some(false)
        }

        pub(super) fn suggest(word: &str, script: Script) -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            for dictionary in DICTIONARIES.iter().filter(|d| d.script == script) {
                let mut found = Vec::new();
                dictionary.words.suggest(word, &mut found);
                for guess in found {
                    if !out.contains(&guess) {
                        out.push(guess);
                    }
                }
            }
            out
        }

        pub(super) fn learn(word: &str, _: Script) {
            let Ok(mut learned) = LEARNED.lock() else { return };
            if learned.insert(word.to_string()) {
                let mut list: Vec<&String> = learned.iter().collect();
                list.sort();
                let text: String = list.iter().map(|w| format!("{w}\n")).collect();
                let path = learned_path();
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let _ = note_core::fsio::write_atomic(&path, text.as_bytes());
            }
        }
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    mod imp {
        use super::Script;
        pub(super) fn accepts(_: &str, _: Script) -> Option<bool> {
            None
        }
        pub(super) fn suggest(_: &str, _: Script) -> Vec<String> {
            Vec::new()
        }
        pub(super) fn learn(_: &str, _: Script) {}
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn texts(text: &str) -> Vec<&str> {
            words(text).into_iter().map(|(r, _)| &text[r]).collect()
        }

        #[test]
        fn words_are_split_by_script() {
            assert_eq!(texts("Это пример, and an English don't-stop."), ["Это", "пример", "and", "an", "English", "don't-stop"]);
            assert_eq!(words("мир peace")[0].1, Script::Cyrillic);
            assert_eq!(words("мир peace")[1].1, Script::Latin);
        }

        #[test]
        fn code_links_and_acronyms_are_skipped() {
            assert_eq!(texts("see https://example.com or me@mail.ru, NASA and x2 foo_bar e.g. ok"), ["see", "or", "and", "ok"]);
        }

        #[test]
        fn marks_stay_in_their_word() {
            assert_eq!(texts("בְּרֵאשִׁית בָּרָא"), ["בְּרֵאשִׁית", "בָּרָא"]);
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn finds_misspellings_in_two_languages() {
        let text = "Это пример текста с ошибкой: превет. And an englsh mistake.";
        let found: Vec<&str> = misspelled(text).into_iter().map(|r| &text[r]).collect();
        assert!(found.contains(&"englsh"), "{found:?}");
        assert!(found.contains(&"превет"), "{found:?}");
        assert!(!found.contains(&"пример"), "{found:?}");
        let at = text.find("englsh").unwrap();
        let g = guesses(text, at..at + 6);
        assert!(!g.is_empty());
        let at = text.find("превет").unwrap();
        let g = guesses(text, at..at + "превет".len());
        assert!(!g.is_empty());
    }

    #[test]
    #[ignore]
    fn speed() {
        let text = "Абзац номер 12: кот сидит на окне, жирный текст и код, and some English words too.";
        let t = std::time::Instant::now();
        for i in 0..200 {
            let _ = misspelled(&format!("{text} {i}"));
        }
        eprintln!("200 paragraphs: {:?}", t.elapsed());
    }
}
