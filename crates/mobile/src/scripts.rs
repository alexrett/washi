//! Splitting text by writing system, so each stretch is spell-checked with
//! its own dictionary and Russian and English can mix (iOS and Android).

use std::ops::Range;

/// UTF-16 offset `units` into `text` as a byte offset.
pub fn byte_offset(text: &str, units: usize) -> usize {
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
pub fn script(c: char) -> Option<&'static str> {
    if !c.is_alphabetic() {
        None
    } else if ('\u{0400}'..='\u{04FF}').contains(&c) {
        Some("cyrillic")
    } else if ('\u{0370}'..='\u{03FF}').contains(&c) {
        Some("greek")
    } else {
        Some("latin")
    }
}

/// Runs of `text` written in one script: (byte range, script).
pub fn runs(text: &str) -> Vec<(Range<usize>, &'static str)> {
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

/// Languages written in a script, most likely first.
pub fn languages(kind: &str) -> &'static [&'static str] {
    match kind {
        "cyrillic" => &["ru", "uk", "be", "bg", "sr", "kk"],
        "greek" => &["el"],
        _ => &["en", "de", "fr", "es", "it", "pt", "nl", "sv", "da", "nb", "fi", "pl", "cs", "tr"],
    }
}
