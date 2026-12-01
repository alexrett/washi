//! Spelling through the system's dictionaries (NSSpellChecker): the words
//! it doesn't know, guesses for one, and learning one. Languages are told
//! apart automatically, so Russian and English in one note both work.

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

#[cfg(not(target_os = "macos"))]
pub fn ignore(_: &str) {}

#[cfg(not(target_os = "macos"))]
pub fn misspelled(_: &str) -> Vec<Range<usize>> {
    Vec::new()
}

#[cfg(not(target_os = "macos"))]
pub fn guesses(_: &str, _: Range<usize>) -> Vec<String> {
    Vec::new()
}

#[cfg(not(target_os = "macos"))]
pub fn learn(_: &str) {}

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
