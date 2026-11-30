//! GitHub alerts: a blockquote opening with `[!NOTE]`, `[!TIP]`,
//! `[!IMPORTANT]`, `[!WARNING]` or `[!CAUTION]`.

/// The five kinds, lowercase.
pub const KINDS: [&str; 5] = ["note", "tip", "important", "warning", "caution"];

/// The alert marker at the start of `text`: its kind and length in bytes.
/// It must end the text or be followed by white space.
pub fn marker(text: &str) -> Option<(&'static str, usize)> {
    let rest = text.strip_prefix("[!")?;
    let end = rest.find(']')?;
    let name = &rest[..end];
    let kind = KINDS.iter().find(|k| k.eq_ignore_ascii_case(name))?;
    let len = end + 3;
    match text[len..].chars().next() {
        None => Some((kind, len)),
        Some(c) if c.is_whitespace() => Some((kind, len)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers() {
        assert_eq!(marker("[!NOTE]"), Some(("note", 7)));
        assert_eq!(marker("[!warning] Two lines"), Some(("warning", 10)));
        assert_eq!(marker("[!NOTE]\nnext"), Some(("note", 7)));
        assert_eq!(marker("[!NOTE]x"), None);
        assert_eq!(marker("[!OTHER] x"), None);
        assert_eq!(marker("[NOTE]"), None);
    }
}
