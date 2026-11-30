//! Fork: GitHub alerts, a blockquote opening with `[!NOTE]`, `[!TIP]`,
//! `[!IMPORTANT]`, `[!WARNING]` or `[!CAUTION]`.
//!
//! The editor keeps them as ordinary blockquotes (the marker is text you can
//! edit); they are drawn in their colors (`direct.rs`, `preview.rs`) and
//! written back with the marker alone on the first line, unescaped, as
//! GitHub wants it.

pub use note_core::alert::{KINDS, marker};

/// Name of the render-only surface for `kind`. Never written in documents,
/// so the parser never makes one.
pub(crate) fn surface_name(kind: &str) -> String {
    format!("washi-alert-{kind}")
}

/// A blockquote's Markdown body (before the `> ` prefixes) whose first
/// paragraph starts with `marker_text`: the marker on a line of its own,
/// without the escapes the inline serializer adds to `[` and `]`.
pub(crate) fn unescape_marker(body: &str, marker_text: &str) -> Option<String> {
    let name = marker_text.strip_prefix("[!")?.strip_suffix(']')?;
    let escaped = format!("\\[!{name}\\]");
    let rest = body.strip_prefix(&escaped).or_else(|| body.strip_prefix(marker_text))?;
    let rest = rest.trim_start_matches([' ', '\t']);
    Some(if rest.is_empty() { marker_text.to_string() } else { format!("{marker_text}\n{rest}") })
}

#[cfg(test)]
mod tests {
    use crate::BlockEditorModel;

    fn canonical(source: &str) -> String {
        BlockEditorModel::from_markdown(source, crate::extensions()).unwrap().source()
    }

    #[test]
    fn alerts_keep_their_marker_line() {
        for source in [
            "> [!NOTE]\n> Useful information.",
            "> [!WARNING]\n> Two lines\n> here.",
            "> [!TIP]\n>\n> - a list\n> - inside",
            "> [!caution]",
        ] {
            let out = canonical(source);
            let first = out.lines().next().unwrap();
            assert!(first == "> [!NOTE]" || first == "> [!WARNING]" || first == "> [!TIP]" || first == "> [!caution]", "{out}");
            assert_eq!(canonical(&out), out, "stable: {out}");
        }
        assert_eq!(canonical("> [!NOTE]\n> Useful information."), "> [!NOTE]\n> Useful information.");
        // An ordinary quote that starts with a bracket stays escaped.
        assert!(canonical("> [!nonsense] text").starts_with("> \\[!nonsense\\]"));
    }
}

#[cfg(test)]
mod replace_tests {
    use crate::BlockEditorModel;

    #[test]
    fn a_block_atom_is_replaced_by_its_new_source() {
        let mut model = BlockEditorModel::from_markdown("<div>old</div>\n\ntext", crate::extensions()).unwrap();
        let before = model.source();
        let first = model.doc.children(model.doc.root)[0];
        assert!(model.replace_block_markdown(first, "<p align=\"center\">new</p>").unwrap());
        assert_eq!(model.source(), before.replace("<div>old</div>", "<p align=\"center\">new</p>"));
        // Markdown in its place is fine too.
        let first = model.doc.children(model.doc.root)[0];
        assert!(model.replace_block_markdown(first, "## Heading\n\nmore").unwrap());
        assert_eq!(model.source(), before.replace("<div>old</div>", "## Heading\n\nmore"));
    }
}
