//! The prompts Washi sends, and cleanup of what comes back.

use crate::Request;

/// Documents longer than this many characters are cut to an excerpt (with a
/// note saying so) when sent as context.
pub const DOCUMENT_CAP: usize = 100_000;
/// Chat history beyond this many characters drops its oldest messages.
const HISTORY_CAP: usize = 20_000;

/// A one-shot transformation of the selection (or of the whole document).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Improve,
    FixGrammar,
    Simplify,
    Shorter,
    Longer,
    Formal,
    Friendly,
    /// Clean up into well-structured Markdown.
    Reformat,
    Summarize,
    /// Write what comes next. The answer is new text to insert *after* the
    /// selection, not a replacement (see [`Action::appends`]).
    Continue,
    /// Target language name in English, e.g. "German".
    Translate(String),
    /// Turn the text into a slide deck (Marp's Markdown, as Washi plays it).
    Slides,
    /// The user's own instruction.
    Custom(String),
}

impl Action {
    /// True when the answer goes after the selection instead of replacing it.
    pub fn appends(&self) -> bool {
        matches!(self, Action::Continue)
    }

    fn instruction(&self) -> String {
        match self {
            Action::Improve => "Improve the writing: make it clearer, more fluent and more precise. \
                Keep the meaning, the author's voice and roughly the same length."
                .into(),
            Action::FixGrammar => "Fix spelling, grammar and punctuation mistakes. Change nothing \
                else: keep the wording, style and formatting as they are. If there are no mistakes, \
                return the text unchanged."
                .into(),
            Action::Simplify => "Simplify the text: use plain words and short sentences so it is \
                easy to read. Keep all the important information."
                .into(),
            Action::Shorter => "Make the text shorter and more concise, about half as long, \
                keeping the key points."
                .into(),
            Action::Longer => "Make the text longer: expand it with relevant detail, explanation \
                or examples in the same style. Don't invent specific facts, numbers, names or quotes."
                .into(),
            Action::Formal => "Rewrite the text in a formal, professional tone.".into(),
            Action::Friendly => "Rewrite the text in a warm, friendly, conversational tone.".into(),
            Action::Reformat => "Clean up the text into well-structured Markdown: paragraphs, \
                headings, lists, tables, emphasis and code blocks where they help, and fix broken \
                or inconsistent formatting. Keep the wording and content as they are."
                .into(),
            Action::Summarize => "Summarize the text concisely, keeping the key points. Use a short \
                paragraph or a bullet list, whichever fits better."
                .into(),
            Action::Continue => "Continue writing from where the text ends, in the same style, \
                voice and format: one to three paragraphs that follow naturally. Don't repeat the \
                existing text."
                .into(),
            Action::Translate(language) => format!(
                "Translate the text into {language}. Translate naturally, as a native speaker \
                 would write it, keeping the meaning and tone."
            ),
            Action::Custom(instruction) => instruction.trim().to_string(),
            Action::Slides => SLIDES.into(),
        }
    }

    fn language_rule(&self) -> &'static str {
        match self {
            Action::Translate(_) => {
                "Write in the target language. Don't translate code, URLs, link targets or math."
            }
            Action::Custom(_) => {
                "Write in the same language as the original text unless the task says otherwise."
            }
            _ => "Write in the same language as the original text; never translate it.",
        }
    }
}

/// How to write a deck Washi can play: Marp's syntax, the subset Washi
/// supports, and what makes slides good.
const SLIDES: &str = "Turn the text into a slide deck for a talk, written in Marp's Markdown \
(the format Washi shows as slides).

Format:
- Start with this front matter and nothing else in it:
  ---
  marp: true
  ---
  Don't set a theme, colors, header or footer: they come from the user's settings.
- Separate slides with a line containing only `---`, with an empty line before and after it.
- Directives are HTML comments on their own line at the top of a slide:
  `<!-- _class: lead -->` centers a slide (title, section break, closing slide);
  `<!-- _class: lead invert -->` makes a centered slide dark (section breaks);
  `<!-- _class: columns -->` puts the content after the slide title side by side, one column \
per `###` subheading (use it for comparisons: before/after, pros/cons, options).
- Any other HTML comment is a speaker note: what the speaker says, not shown on the slide.
- A picture beside the text: `![bg right:40%](url)` (or `left`); a full-slide picture: `![bg](url)`. \
Only use images that are in the text; never invent URLs.
- Tables, code blocks, math ($…$, $$…$$) and ```mermaid diagrams work; keep them small.
- No other HTML, no <style>, no CSS.

Content:
- First slide: `<!-- _class: lead -->`, the title as `#` and a one-line subtitle.
- Then one idea per slide: a short `##` title (a few words) and 3–5 short bullets, at most about 40 \
words on a slide. Split anything longer over several slides; prefer bullets and tables to prose.
- Put the detail that doesn't fit on the slides into speaker notes, so nothing important is lost.
- Section break slides (`lead invert`, a `##` title) only for a long deck, more than about ten \
slides, between its main parts; a short deck has none.
- Two short related lists (problems and plans, before and after) share one `columns` slide.
- End with a closing slide: the key takeaways or a short summary.
- Keep the facts, numbers, names, links and quotes of the text; don't invent new ones.";

/// Who said a chat message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    User,
    Assistant,
}

/// A request to transform `selection`, a part of `document` (or all of it:
/// an empty selection, or one equal to the document, means the whole
/// document). The answer is only the replacement Markdown — or, for
/// [`Action::Continue`], the text to insert after the selection.
///
/// The document context is capped at [`DOCUMENT_CAP`] characters around the
/// selection; the selection itself is always sent whole.
pub fn transform(action: &Action, selection: &str, document: &str) -> Request {
    let whole = selection.trim().is_empty() || selection.trim() == document.trim();
    let system = format!(
        "You are a writing assistant built into Washi, a Markdown editor. You transform text \
         as the task says.\n\
         \n\
         Rules:\n\
         - Reply with ONLY the resulting Markdown. It is inserted into the document exactly as \
         you write it.\n\
         - No preamble, explanation, notes or quotes, and don't wrap the answer in a code block.\n\
         - {language}\n\
         - Preserve Markdown syntax, links and URLs, images, inline code, code blocks, math \
         ($…$, $$…$$), HTML, footnotes and front matter. Never change code, URLs or math.\n\
         - Don't use tools, files or commands, and don't ask questions: just answer.",
        language = action.language_rule(),
    );
    let task = action.instruction();
    let prompt = if whole {
        let text = if selection.trim().is_empty() { document } else { selection };
        let reply = if action.appends() {
            "Reply with only the new text that continues the document."
        } else {
            "Reply with only the result for the whole document."
        };
        format!("<document>\n{text}\n</document>\n\nTask: {task}\n\n{reply}")
    } else {
        let focus = document.find(selection).unwrap_or(0);
        let context = capped(document, focus);
        let reply = if action.appends() {
            "Reply with only the new text that comes right after the selected text."
        } else {
            "Reply with only the replacement for the selected text. It must fit where the \
             selection is: if the selection starts or ends mid-sentence or mid-list, so must the \
             replacement. Don't include the rest of the document."
        };
        format!(
            "The document, for context:\n<document>\n{context}\n</document>\n\n\
             The selected text:\n<selection>\n{selection}\n</selection>\n\n\
             Task, applied to the selected text only: {task}\n\n{reply}"
        )
    };
    Request { system, prompt }
}

/// A chat turn about `document`: `history` is the conversation so far (oldest
/// first), `question` the user's new message. The answer is Markdown in the
/// language of the question.
pub fn chat(document: &str, history: &[(Role, String)], question: &str) -> Request {
    let system = "You are an assistant built into Washi, a Markdown editor. The user is working \
        on the document below and talks with you about it.\n\
        \n\
        - Answer in Markdown, in the language of the user's latest message.\n\
        - Be concise and specific. Quote the document when it helps.\n\
        - You can't change the document. When asked to write or rewrite something, give the \
        text so the user can paste it.\n\
        - Don't use tools, files or commands: answer from the document and your own knowledge."
        .to_string();

    let mut prompt = format!("<document>\n{}\n</document>\n\n", capped(document, 0));
    let mut kept: Vec<&(Role, String)> = Vec::new();
    let mut size = 0;
    for turn in history.iter().rev() {
        size += turn.1.chars().count();
        if size > HISTORY_CAP && !kept.is_empty() {
            break;
        }
        kept.push(turn);
    }
    if !kept.is_empty() {
        prompt.push_str("The conversation so far:\n");
        if kept.len() < history.len() {
            prompt.push_str("(earlier messages omitted)\n");
        }
        for (role, text) in kept.into_iter().rev() {
            let tag = match role {
                Role::User => "user",
                Role::Assistant => "assistant",
            };
            prompt.push_str(&format!("<{tag}>\n{}\n</{tag}>\n", text.trim()));
        }
        prompt.push('\n');
    }
    prompt.push_str(&format!("The user's new message:\n{}", question.trim()));
    Request { system, prompt }
}

/// `document` cut to [`DOCUMENT_CAP`] characters around byte offset `focus`,
/// with a note when cut.
fn capped(document: &str, focus: usize) -> String {
    let total = document.chars().count();
    if total <= DOCUMENT_CAP {
        return document.to_string();
    }
    let focus_char = document
        .get(..focus)
        .map(|s| s.chars().count())
        .unwrap_or(0);
    let start = focus_char.saturating_sub(DOCUMENT_CAP / 2).min(total - DOCUMENT_CAP);
    let end = start + DOCUMENT_CAP;
    let byte = |n: usize| document.char_indices().nth(n).map_or(document.len(), |(i, _)| i);
    let excerpt = &document[byte(start)..byte(end)];
    let note = if start == 0 {
        format!(
            "[Note: the document is too long to include in full; this is its first \
             {DOCUMENT_CAP} of {total} characters.]"
        )
    } else {
        format!(
            "[Note: the document is too long to include in full; this is an excerpt, \
             characters {start}–{end} of {total}.]"
        )
    };
    format!("{note}\n{excerpt}")
}

/// Strips what models add despite instructions: a leading "Here is…:" line
/// and a single code fence (```` ``` ````, ```` ```markdown ````, `md`, `text`)
/// wrapping the whole answer. Also trims surrounding blank lines. Conservative:
/// anything ambiguous is left as is.
///
/// For transforms prefer [`clean_answer_for`], which won't strip a fence or
/// line the original text itself had.
pub fn clean_answer(text: &str) -> String {
    let mut s = trim_blank_lines(text);
    if let Some((first, rest)) = s.split_once('\n') {
        let rest = rest.trim_start_matches([' ', '\t', '\r']);
        let followed_by_break = rest.starts_with('\n') || rest.starts_with("```");
        if is_preamble(first) && followed_by_break {
            s = trim_blank_lines(rest);
        }
    }
    if let Some(inner) = unwrap_fence(s) {
        s = trim_blank_lines(inner);
    }
    s.to_string()
}

/// [`clean_answer`] for the answer to a transform of `original`: leaves a
/// wrapping fence alone when the original was itself a fenced block, and a
/// first line the original also starts with.
pub fn clean_answer_for(text: &str, original: &str) -> String {
    let original = trim_blank_lines(original);
    let text_trimmed = trim_blank_lines(text);
    let original_first = original.lines().next().unwrap_or("").trim();
    let text_first = text_trimmed.lines().next().unwrap_or("").trim();
    let original_fenced = original.starts_with("```") || original.starts_with("~~~");
    if original_fenced || (!original_first.is_empty() && original_first == text_first) {
        return text_trimmed.to_string();
    }
    clean_answer(text)
}

fn trim_blank_lines(text: &str) -> &str {
    let mut s = text.trim_end();
    while let Some((first, rest)) = s.split_once('\n') {
        if first.trim().is_empty() {
            s = rest;
        } else {
            break;
        }
    }
    if s.trim().is_empty() { "" } else { s }
}

const PREAMBLE_OPENERS: &[&str] = &[
    "here is", "here's", "here are", "sure", "certainly", "of course", "okay", "ok,", "вот",
    "конечно", "hier ist", "hier sind", "voici", "aquí está", "aquí tienes", "ecco",
];

fn is_preamble(line: &str) -> bool {
    let line = line.trim();
    let lower = line.to_lowercase();
    line.chars().count() <= 160
        && line.ends_with(':')
        && !line.starts_with('#')
        && PREAMBLE_OPENERS.iter().any(|p| lower.starts_with(p))
}

fn unwrap_fence(s: &str) -> Option<&str> {
    let (first, rest) = s.split_once('\n')?;
    let first = first.trim();
    let marker_char = first.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let marker_len = first.chars().take_while(|c| *c == marker_char).count();
    if marker_len < 3 {
        return None;
    }
    let marker = &first[..marker_len];
    let info = first[marker_len..].trim().to_lowercase();
    if !matches!(info.as_str(), "" | "markdown" | "md" | "text" | "txt") {
        return None;
    }
    let body = rest.trim_end();
    let (inner, last) = body.rsplit_once('\n').unwrap_or(("", body));
    if last.trim() != marker {
        return None;
    }
    // Another fence of the same kind inside means the outer one may not wrap
    // everything; leave it.
    if inner.lines().any(|l| l.trim_start().starts_with(marker)) {
        return None;
    }
    Some(inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_selection_includes_context_and_task() {
        let doc = "# Title\n\nFirst paragraph.\n\nSecond paragraf with erors.\n";
        let r = transform(&Action::FixGrammar, "Second paragraf with erors.", doc);
        assert!(r.system.contains("same language"));
        assert!(r.system.contains("code block"));
        assert!(r.prompt.contains("<document>\n# Title"));
        assert!(r.prompt.contains("<selection>\nSecond paragraf with erors.\n</selection>"));
        assert!(r.prompt.contains("Fix spelling"));
        assert!(r.prompt.contains("replacement for the selected text"));
    }

    #[test]
    fn transform_whole_document_sends_it_once() {
        let doc = "Some text.";
        for selection in ["", "Some text.", "  Some text.\n"] {
            let r = transform(&Action::Simplify, selection, doc);
            assert_eq!(r.prompt.matches("Some text.").count(), 1, "{selection:?}");
            assert!(!r.prompt.contains("<selection>"));
            assert!(r.prompt.contains("whole document"));
        }
    }

    #[test]
    fn translate_and_continue() {
        let r = transform(&Action::Translate("German".into()), "Hallo", "Hallo Welt");
        assert!(r.prompt.contains("into German"));
        assert!(r.system.contains("target language"));
        assert!(!r.system.contains("never translate"));
        let r = transform(&Action::Continue, "", "Once upon a time");
        assert!(r.prompt.contains("continues the document"));
        assert!(Action::Continue.appends());
        assert!(!Action::Improve.appends());
        let r = transform(&Action::Custom("  Make it rhyme ".into()), "a", "a b");
        assert!(r.prompt.contains("Task, applied to the selected text only: Make it rhyme\n"));
    }

    #[test]
    fn slides_prompt_describes_the_syntax() {
        let r = transform(&Action::Slides, "", "# Report\n\nText.");
        assert!(r.prompt.contains("marp: true"));
        assert!(r.prompt.contains("_class: columns"));
        assert!(r.prompt.contains("speaker note"));
        assert!(r.system.contains("same language"));
        assert!(!Action::Slides.appends());
    }

    #[test]
    fn long_documents_are_capped_around_the_selection() {
        let filler = "ж".repeat(DOCUMENT_CAP);
        let doc = format!("{filler}MARK{filler}");
        let r = transform(&Action::Improve, "MARK", &doc);
        assert!(r.prompt.contains("[Note: the document is too long"));
        let context = r.prompt.split("<document>\n").nth(1).unwrap().split("\n</document>").next().unwrap();
        assert!(context.contains("MARK"));
        assert!(context.chars().count() < DOCUMENT_CAP + 200);

        let r = chat(&doc, &[], "What?");
        assert!(r.prompt.contains("first 100000 of 200004 characters"));
    }

    #[test]
    fn chat_includes_history_and_question() {
        let history = vec![
            (Role::User, "What is this about?".to_string()),
            (Role::Assistant, "It's about cats.".to_string()),
        ];
        let r = chat("Cats are great.", &history, "  Почему?  ");
        assert!(r.system.contains("language of the user's latest message"));
        assert!(r.prompt.contains("<user>\nWhat is this about?\n</user>\n<assistant>\nIt's about cats.\n</assistant>"));
        assert!(r.prompt.ends_with("The user's new message:\nПочему?"));
        assert!(!chat("d", &[], "q").prompt.contains("conversation so far"));
    }

    #[test]
    fn chat_history_drops_oldest_when_long() {
        let long = "x".repeat(HISTORY_CAP);
        let history = vec![
            (Role::User, "OLDEST".to_string()),
            (Role::Assistant, long),
            (Role::User, "RECENT".to_string()),
        ];
        let r = chat("d", &history, "q");
        assert!(!r.prompt.contains("OLDEST"));
        assert!(r.prompt.contains("RECENT"));
        assert!(r.prompt.contains("(earlier messages omitted)"));
    }

    #[test]
    fn cleans_fences_and_preambles() {
        assert_eq!(clean_answer("```markdown\n# Hi\n\nText\n```"), "# Hi\n\nText");
        assert_eq!(clean_answer("\n\n```\nplain\n```\n"), "plain");
        assert_eq!(clean_answer("Here is the improved text:\n\nBetter text."), "Better text.");
        assert_eq!(clean_answer("Sure! Here's the rewrite:\n```md\nA\n```"), "A");
        assert_eq!(clean_answer("Вот исправленный текст:\n\nПривет."), "Привет.");
        assert_eq!(clean_answer("  indented first line\nsecond\n\n"), "  indented first line\nsecond");
    }

    #[test]
    fn cleaning_is_conservative() {
        // A real code block answer stays.
        let code = "```rust\nfn main() {}\n```";
        assert_eq!(clean_answer(code), code);
        // Two separate blocks: not a single wrapper.
        let two = "```\na\n```\n\ntext\n\n```\nb\n```";
        assert_eq!(clean_answer(two), two);
        // A list introduction that is part of the text.
        let list = "Here are the steps:\n1. One\n2. Two";
        assert_eq!(clean_answer(list), list);
        // Not ending with a colon.
        let line = "Here is my point.\n\nMore.";
        assert_eq!(clean_answer(line), line);
        // Nested fence inside a longer wrapper is fine to unwrap.
        assert_eq!(clean_answer("````markdown\nText\n```js\nx\n```\n````"), "Text\n```js\nx\n```");
        assert_eq!(clean_answer(""), "");
    }

    #[test]
    fn clean_for_respects_the_original() {
        let original = "```\nconsole.log(1)\n```";
        let answer = "```\nconsole.log(2)\n```";
        assert_eq!(clean_answer_for(answer, original), answer);
        let original = "Here are the steps:\n\n1. a";
        let answer = "Here are the steps:\n\n1. A";
        assert_eq!(clean_answer_for(answer, original), answer);
        assert_eq!(clean_answer_for("```md\nNew\n```", "Old"), "New");
    }
}
