//! GitHub's emoji shortcodes (`:smile:`), for typing and completion.

/// The emoji for `:code:` (without colons).
pub fn by_shortcode(code: &str) -> Option<&'static str> {
    emojis::get_by_shortcode(code).map(|e| e.as_str())
}

/// Emoji whose shortcode starts with `query` (then those that contain it),
/// as (shortcode, emoji); at most `limit`. Skin-tone variants are left out.
pub fn search(query: &str, limit: usize) -> Vec<(&'static str, &'static str)> {
    let query = query.to_lowercase();
    let mut starts = Vec::new();
    let mut contains = Vec::new();
    for emoji in emojis::iter() {
        if emoji.skin_tone().is_some_and(|t| t != emojis::SkinTone::Default) {
            continue;
        }
        for code in emoji.shortcodes() {
            if code.starts_with(&query) {
                starts.push((code, emoji.as_str()));
            } else if code.contains(&query) {
                contains.push((code, emoji.as_str()));
            }
        }
    }
    starts.sort_by_key(|(code, _)| code.len());
    starts.extend(contains);
    starts.truncate(limit);
    starts
}

/// The shortcode being typed at the end of `prefix` (the text before the
/// caret): `:sm` → `sm`. Needs a space or line start before the colon, and
/// at least `min` letters.
pub fn typing(prefix: &str, min: usize) -> Option<&str> {
    let colon = prefix.rfind(':')?;
    let code = &prefix[colon + 1..];
    let before = prefix[..colon].chars().next_back();
    let ok = before.is_none_or(|c| c.is_whitespace() || "([{\"'«“".contains(c))
        && code.len() >= min
        && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '+' || c == '-');
    ok.then_some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcodes() {
        assert_eq!(by_shortcode("smile"), Some("😄"));
        assert_eq!(by_shortcode("+1"), Some("👍"));
        assert!(by_shortcode("no_such_thing").is_none());
        let found = search("smi", 5);
        assert!(found.iter().any(|(c, _)| *c == "smile"));
        assert!(found.len() <= 5);
        assert_eq!(typing("I am :smi", 2), Some("smi"));
        assert_eq!(typing("time 10:30", 2), None);
        assert_eq!(typing(":s", 2), None);
    }
}
