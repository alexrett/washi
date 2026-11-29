//! Pure parsers for each CLI's output: feed stdout, get answer text.

use serde_json::Value;

/// What a stream said once it ended.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Finish {
    /// Answer text not yet emitted through `line` (fallback / final message).
    pub text: Option<String>,
    /// An error the CLI reported in-band.
    pub error: Option<String>,
}

/// One JSONL-speaking CLI's parser.
pub(crate) enum LineParser {
    Claude(Claude),
    Codex(Codex),
    Gemini(Gemini),
}

impl LineParser {
    /// Parses one stdout line; returns new answer text to append, if any.
    pub fn line(&mut self, line: &str) -> Option<String> {
        let value: Value = serde_json::from_str(line.trim()).ok()?;
        match self {
            LineParser::Claude(p) => p.event(&value),
            LineParser::Codex(p) => p.event(&value),
            LineParser::Gemini(p) => p.event(&value),
        }
    }

    pub fn finish(&mut self) -> Finish {
        match self {
            LineParser::Claude(p) => p.finish(),
            LineParser::Codex(p) => p.finish(),
            LineParser::Gemini(p) => p.finish(),
        }
    }
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key)?.as_str()
}

/// Claude Code `--output-format stream-json --verbose --include-partial-messages`.
#[derive(Default)]
pub(crate) struct Claude {
    streamed: bool,
    assistant: String,
    result: Option<String>,
    error: Option<String>,
}

impl Claude {
    fn event(&mut self, v: &Value) -> Option<String> {
        match str_of(v, "type")? {
            "stream_event" => {
                let event = v.get("event")?;
                let delta = event.get("delta")?;
                if str_of(event, "type") == Some("content_block_delta")
                    && str_of(delta, "type") == Some("text_delta")
                {
                    let text = str_of(delta, "text")?;
                    if !text.is_empty() {
                        self.streamed = true;
                        return Some(text.to_string());
                    }
                }
                None
            }
            "assistant" => {
                let blocks = v.get("message")?.get("content")?.as_array()?;
                for block in blocks {
                    if str_of(block, "type") == Some("text") {
                        self.assistant.push_str(str_of(block, "text").unwrap_or_default());
                    }
                }
                None
            }
            "result" => {
                let subtype = str_of(v, "subtype").unwrap_or("success");
                let is_error = v.get("is_error").and_then(Value::as_bool).unwrap_or(false)
                    || subtype != "success";
                let text = str_of(v, "result").map(str::to_string);
                if is_error {
                    let errors = v
                        .get("errors")
                        .and_then(Value::as_array)
                        .map(|errors| {
                            let list: Vec<&str> = errors.iter().filter_map(Value::as_str).collect();
                            list.join("; ")
                        })
                        .filter(|s| !s.is_empty());
                    let message = text
                        .filter(|t| !t.trim().is_empty())
                        .or(errors)
                        .unwrap_or_else(|| format!("Claude stopped ({subtype})"));
                    self.error = Some(message);
                } else {
                    self.result = text;
                }
                None
            }
            _ => None,
        }
    }

    fn finish(&mut self) -> Finish {
        if let Some(error) = self.error.take() {
            return Finish {
                text: None,
                error: Some(error),
            };
        }
        if self.streamed {
            return Finish::default();
        }
        let assistant = std::mem::take(&mut self.assistant);
        let text = self
            .result
            .take()
            .filter(|t| !t.is_empty())
            .or(Some(assistant).filter(|t| !t.is_empty()));
        Finish { text, error: None }
    }
}

/// `codex exec --json`. Codex reports whole messages, not deltas; the answer
/// is the last agent message, emitted when the turn completes.
#[derive(Default)]
pub(crate) struct Codex {
    last: Option<String>,
    emitted: bool,
    error: Option<String>,
}

impl Codex {
    fn event(&mut self, v: &Value) -> Option<String> {
        match str_of(v, "type")? {
            "item.completed" => {
                let item = v.get("item")?;
                if str_of(item, "type") == Some("agent_message") {
                    self.last = str_of(item, "text").map(str::to_string);
                }
                None
            }
            "turn.completed" if !self.emitted => {
                self.emitted = true;
                self.last.clone().filter(|t| !t.is_empty())
            }
            "error" => {
                let message = unwrap_codex_message(str_of(v, "message")?);
                // Transient reconnect notices also arrive as "error"; keep the
                // last one, it's the most specific when the turn fails.
                self.error = Some(message);
                None
            }
            "turn.failed" => {
                let message = str_of(v.get("error")?, "message")?;
                self.error = Some(unwrap_codex_message(message));
                None
            }
            _ => None,
        }
    }

    fn finish(&mut self) -> Finish {
        if self.emitted {
            return Finish::default();
        }
        match self.last.take().filter(|t| !t.is_empty()) {
            Some(text) => Finish {
                text: Some(text),
                error: None,
            },
            None => Finish {
                text: None,
                error: self.error.take(),
            },
        }
    }
}

/// Codex error messages are often a JSON API error serialized into a string.
fn unwrap_codex_message(message: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(message) {
        let inner = v
            .get("error")
            .and_then(|e| str_of(e, "message"))
            .or_else(|| str_of(&v, "message"));
        if let Some(inner) = inner {
            return inner.to_string();
        }
    }
    message.to_string()
}

/// `gemini -o stream-json`: assistant `message` events with `delta: true`.
#[derive(Default)]
pub(crate) struct Gemini {
    error: Option<String>,
    streamed: bool,
    invalid: bool,
}

impl Gemini {
    fn event(&mut self, v: &Value) -> Option<String> {
        match str_of(v, "type")? {
            "message" if str_of(v, "role") == Some("assistant") => {
                let text = str_of(v, "content")?;
                if text.is_empty() {
                    return None;
                }
                self.streamed = true;
                Some(text.to_string())
            }
            "error" if str_of(v, "severity") != Some("warning") => {
                self.error = str_of(v, "message").map(str::to_string);
                None
            }
            "result" => {
                self.invalid = str_of(v, "status") == Some("error");
                None
            }
            _ => None,
        }
    }

    fn finish(&mut self) -> Finish {
        let error = self.error.take().or_else(|| {
            (self.invalid && !self.streamed).then(|| "Gemini returned an invalid response".to_string())
        });
        Finish { text: None, error }
    }
}

/// Removes terminal control sequences (CSI, OSC, two-byte escapes), carriage
/// returns, other C0 controls and braille spinner frames from a text stream
/// that arrives in arbitrary chunks (`ollama run`).
#[derive(Default)]
pub(crate) struct AnsiStripper {
    state: Ansi,
}

#[derive(Default, Clone, Copy)]
enum Ansi {
    #[default]
    Text,
    Escape,
    Intermediate,
    Csi,
    Osc,
    OscEscape,
}

impl AnsiStripper {
    pub fn push(&mut self, chunk: &str) -> String {
        let mut out = String::with_capacity(chunk.len());
        for c in chunk.chars() {
            self.state = match (self.state, c) {
                (Ansi::Text, '\x1b') => Ansi::Escape,
                (Ansi::Text, '\n' | '\t') => {
                    out.push(c);
                    Ansi::Text
                }
                (Ansi::Text, c) if c.is_control() || ('\u{2800}'..='\u{28ff}').contains(&c) => {
                    Ansi::Text
                }
                (Ansi::Text, c) => {
                    out.push(c);
                    Ansi::Text
                }
                (Ansi::Escape, '[') => Ansi::Csi,
                (Ansi::Escape, ']') => Ansi::Osc,
                // ESC ( B and friends: intermediate bytes, then a final byte.
                (Ansi::Escape | Ansi::Intermediate, '\x20'..='\x2f') => Ansi::Intermediate,
                (Ansi::Escape | Ansi::Intermediate, _) => Ansi::Text,
                (Ansi::Csi, c) if ('\x40'..='\x7e').contains(&c) => Ansi::Text,
                (Ansi::Csi, _) => Ansi::Csi,
                (Ansi::Osc, '\x07') => Ansi::Text,
                (Ansi::Osc, '\x1b') => Ansi::OscEscape,
                (Ansi::Osc, _) => Ansi::Osc,
                (Ansi::OscEscape, _) => Ansi::Text,
            };
        }
        out
    }
}

/// Decodes as much of `buf` as is complete UTF-8, leaving a split trailing
/// character for the next chunk; invalid bytes become U+FFFD.
pub(crate) fn take_utf8(buf: &mut Vec<u8>) -> String {
    let mut out = String::new();
    loop {
        match std::str::from_utf8(buf) {
            Ok(s) => {
                out.push_str(s);
                buf.clear();
                return out;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                out.push_str(std::str::from_utf8(&buf[..valid]).unwrap_or_default());
                match e.error_len() {
                    Some(bad) => {
                        out.push('\u{fffd}');
                        buf.drain(..valid + bad);
                    }
                    None => {
                        buf.drain(..valid);
                        return out;
                    }
                }
            }
        }
    }
}

/// Lowercased phrases that mean "sign in first".
const AUTH_PHRASES: &[&str] = &[
    "not logged in",
    "not signed in",
    "please log in",
    "please login",
    "please run /login",
    "run /login",
    "codex login",
    "invalid api key",
    "authentication_failed",
    "authentication failed",
    "error authenticating",
    "unauthorized",
    "login required",
    "oauth token has expired",
    "token expired",
];

pub(crate) fn is_auth_error(message: &str) -> bool {
    let lower = message.to_lowercase();
    AUTH_PHRASES.iter().any(|p| lower.contains(p))
}

/// A short human message from a CLI's stderr: the auth line if any, else the
/// first line that looks like an error (stack frames and timestamped logs
/// skipped), else the last non-empty line. At most ~300 chars.
pub(crate) fn stderr_summary(stderr: &str) -> Option<String> {
    let clean = AnsiStripper::default().push(stderr);
    let lines: Vec<&str> = clean
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("at ") && !is_only_punctuation(l))
        .collect();
    let is_log = |l: &&str| l.len() > 20 && l.as_bytes()[..4].iter().all(u8::is_ascii_digit) && l.as_bytes()[4] == b'-';
    let pick = lines
        .iter()
        .find(|l| is_auth_error(l) && !is_log(l))
        .or_else(|| {
            lines
                .iter()
                .find(|l| !is_log(l) && l.to_lowercase().contains("error"))
        })
        .or_else(|| lines.iter().rev().find(|l| !is_log(l)))
        .or_else(|| lines.last())?;
    Some(truncate(pick, 300))
}

fn is_only_punctuation(line: &str) -> bool {
    line.chars().all(|c| "{}[](),;".contains(c))
}

pub(crate) fn truncate(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(parser: &mut LineParser, lines: &[&str]) -> (String, Finish) {
        let mut text = String::new();
        for line in lines {
            if let Some(t) = parser.line(line) {
                text.push_str(&t);
            }
        }
        let finish = parser.finish();
        (text, finish)
    }

    // Shapes from Claude Code's documented stream-json output.
    const CLAUDE_OK: &[&str] = &[
        r#"{"type":"system","subtype":"init","cwd":"/tmp/x","session_id":"s","tools":[],"model":"claude-sonnet-4-5"}"#,
        r#"{"type":"stream_event","event":{"type":"message_start","message":{"id":"m","content":[]}},"session_id":"s"}"#,
        r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}},"session_id":"s"}"#,
        r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"po"}},"session_id":"s"}"#,
        r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"ng"}},"session_id":"s"}"#,
        r#"{"type":"assistant","message":{"id":"m","role":"assistant","content":[{"type":"text","text":"pong"}]},"session_id":"s"}"#,
        r#"{"type":"stream_event","event":{"type":"content_block_stop","index":0},"session_id":"s"}"#,
        r#"{"type":"stream_event","event":{"type":"message_stop"},"session_id":"s"}"#,
        r#"{"type":"result","subtype":"success","is_error":false,"duration_ms":1200,"num_turns":1,"result":"pong","session_id":"s","total_cost_usd":0.001}"#,
    ];

    #[test]
    fn claude_streams_deltas() {
        let mut p = LineParser::Claude(Claude::default());
        let (text, finish) = feed(&mut p, CLAUDE_OK);
        assert_eq!(text, "pong");
        assert_eq!(finish, Finish::default());
    }

    #[test]
    fn claude_falls_back_to_result() {
        let mut p = LineParser::Claude(Claude::default());
        let lines = [CLAUDE_OK[0], CLAUDE_OK[5], CLAUDE_OK[8]];
        let (text, finish) = feed(&mut p, &lines);
        assert_eq!(text, "");
        assert_eq!(finish.text.as_deref(), Some("pong"));
        let mut p = LineParser::Claude(Claude::default());
        let (_, finish) = feed(&mut p, &[CLAUDE_OK[5]]);
        assert_eq!(finish.text.as_deref(), Some("pong"));
    }

    #[test]
    fn claude_reports_errors() {
        let mut p = LineParser::Claude(Claude::default());
        let lines = [
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Invalid API key · Please run /login"}]},"error":"authentication_failed"}"#,
            r#"{"type":"result","subtype":"success","is_error":true,"result":"Invalid API key · Please run /login"}"#,
        ];
        let (_, finish) = feed(&mut p, &lines);
        let error = finish.error.unwrap();
        assert_eq!(error, "Invalid API key · Please run /login");
        assert!(is_auth_error(&error));

        let mut p = LineParser::Claude(Claude::default());
        let (_, finish) = feed(
            &mut p,
            &[r#"{"type":"result","subtype":"error_during_execution","is_error":true,"errors":["boom"]}"#],
        );
        assert_eq!(finish.error.as_deref(), Some("boom"));
    }

    // Recorded from codex-cli 0.162.1 (`codex exec --json`, "Say hi").
    const CODEX_OK: &[&str] = &[
        r#"{"type":"thread.started","thread_id":"01a2292b-4cdd-7c01-8482-81cc2bbf1e88"}"#,
        r#"{"type":"turn.started"}"#,
        r#"{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"Hi!"}}"#,
        r#"{"type":"turn.completed","usage":{"input_tokens":21421,"cached_input_tokens":8064,"cache_write_input_tokens":0,"output_tokens":6,"reasoning_output_tokens":0}}"#,
    ];

    // Recorded from codex-cli 0.162.1 with a model the account can't use.
    const CODEX_FAILED: &[&str] = &[
        r#"{"type":"thread.started","thread_id":"01a2292b-0a52-7232-90ff-c63888555ced"}"#,
        r#"{"type":"item.completed","item":{"id":"item_0","type":"error","message":"Model metadata for `gpt-6.2-sol` not found. Defaulting to fallback metadata; this can degrade performance and cause issues."}}"#,
        r#"{"type":"turn.started"}"#,
        r#"{"type":"error","message":"{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The 'gpt-6.2-sol' model is not supported when using Codex with a ChatGPT account.\",\"code\":\"model_not_found\",\"subreason\":\"model_not_in_accessible_catalog\"}}"}"#,
        r#"{"type":"turn.failed","error":{"message":"{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The 'gpt-6.2-sol' model is not supported when using Codex with a ChatGPT account.\",\"code\":\"model_not_found\",\"subreason\":\"model_not_in_accessible_catalog\"}}"}}"#,
    ];

    #[test]
    fn codex_emits_last_agent_message() {
        let mut p = LineParser::Codex(Codex::default());
        let (text, finish) = feed(&mut p, CODEX_OK);
        assert_eq!(text, "Hi!");
        assert_eq!(finish, Finish::default());

        let mut p = LineParser::Codex(Codex::default());
        let preamble = r#"{"type":"item.completed","item":{"id":"item_1","type":"agent_message","text":"Let me think."}}"#;
        let (text, _) = feed(&mut p, &[preamble, CODEX_OK[2], CODEX_OK[3]]);
        assert_eq!(text, "Hi!");
    }

    #[test]
    fn codex_without_turn_completed_uses_finish() {
        let mut p = LineParser::Codex(Codex::default());
        let (text, finish) = feed(&mut p, &CODEX_OK[..3]);
        assert_eq!(text, "");
        assert_eq!(finish.text.as_deref(), Some("Hi!"));
    }

    #[test]
    fn codex_unwraps_api_errors() {
        let mut p = LineParser::Codex(Codex::default());
        let (text, finish) = feed(&mut p, CODEX_FAILED);
        assert_eq!(text, "");
        assert_eq!(
            finish.error.as_deref(),
            Some("The 'gpt-6.2-sol' model is not supported when using Codex with a ChatGPT account.")
        );
    }

    // Shapes from gemini-cli 0.63.0's stream-json emitter (nonInteractiveCli).
    const GEMINI_OK: &[&str] = &[
        r#"{"type":"init","timestamp":"2026-11-29T21:20:00.000Z","session_id":"abc","model":"gemini-2.5-pro"}"#,
        r#"{"type":"message","timestamp":"2026-11-29T21:20:00.001Z","role":"user","content":"Reply with exactly: pong"}"#,
        r#"{"type":"message","timestamp":"2026-11-29T21:20:01.000Z","role":"assistant","content":"po","delta":true}"#,
        r#"{"type":"message","timestamp":"2026-11-29T21:20:01.100Z","role":"assistant","content":"ng","delta":true}"#,
        r#"{"type":"result","timestamp":"2026-11-29T21:20:01.200Z","status":"success","stats":{"total_tokens":10,"input_tokens":8,"output_tokens":2,"duration_ms":1200,"tool_calls":0}}"#,
    ];

    #[test]
    fn gemini_streams_assistant_deltas() {
        let mut p = LineParser::Gemini(Gemini::default());
        let (text, finish) = feed(&mut p, GEMINI_OK);
        assert_eq!(text, "pong");
        assert_eq!(finish, Finish::default());
    }

    #[test]
    fn gemini_errors() {
        let mut p = LineParser::Gemini(Gemini::default());
        let lines = [
            GEMINI_OK[0],
            r#"{"type":"error","timestamp":"t","severity":"warning","message":"Loop detected, stopping execution"}"#,
            r#"{"type":"error","timestamp":"t","severity":"error","message":"Maximum session turns exceeded"}"#,
        ];
        let (_, finish) = feed(&mut p, &lines);
        assert_eq!(finish.error.as_deref(), Some("Maximum session turns exceeded"));

        let mut p = LineParser::Gemini(Gemini::default());
        let (_, finish) = feed(&mut p, &[r#"{"type":"result","status":"error","stats":{}}"#]);
        assert!(finish.error.is_some());
    }

    #[test]
    fn non_json_lines_are_ignored() {
        let mut p = LineParser::Gemini(Gemini::default());
        assert_eq!(p.line("Loaded cached credentials."), None);
        assert_eq!(p.line(""), None);
    }

    #[test]
    fn strips_ansi_across_chunks() {
        let mut s = AnsiStripper::default();
        let mut out = String::new();
        for chunk in ["\x1b[?25l\u{280b}\x1b[?2", "5h\x1b[?25l\x1b[2K\x1b[1G\x1b[?25hHel", "lo\r\n**wor", "ld** \x1b]0;t\x07ok\x1b(B\n"] {
            out.push_str(&s.push(chunk));
        }
        assert_eq!(out, "Hello\n**world** ok\n");
        assert_eq!(AnsiStripper::default().push("Привет, мир\n"), "Привет, мир\n");
    }

    #[test]
    fn utf8_split_across_chunks() {
        let bytes = "Привет".as_bytes();
        let mut buf = bytes[..3].to_vec();
        assert_eq!(take_utf8(&mut buf), "П");
        buf.extend_from_slice(&bytes[3..]);
        assert_eq!(take_utf8(&mut buf), "ривет");
        assert!(buf.is_empty());
        let mut bad = vec![b'a', 0xff, b'b'];
        assert_eq!(take_utf8(&mut bad), "a\u{fffd}b");
    }

    // Recorded from gemini-cli 0.63.0 with an account Google no longer serves.
    const GEMINI_STDERR: &str = "Approval mode overridden to \"default\" because the current folder is not trusted.
Error authenticating: IneligibleTierError: This client is no longer supported for Gemini Code Assist for individuals. To continue using Gemini, please migrate to the Antigravity suite of products: https://antigravity.google
    at throwIneligibleOrProjectIdError (file:///opt/homebrew/lib/node_modules/@google/gemini-cli/bundle/chunk-RWBXO4OP.js:311295:11)
    at process.processTicksAndRejections (node:internal/process/task_queues:104:5) {
  ineligibleTiers: [
    {
      reasonCode: 'UNSUPPORTED_CLIENT',
      tierName: 'Gemini Code Assist for individuals'
    }
  ]
}
";

    #[test]
    fn summarizes_stderr() {
        let summary = stderr_summary(GEMINI_STDERR).unwrap();
        assert!(summary.starts_with("Error authenticating: IneligibleTierError"), "{summary}");
        assert!(is_auth_error(&summary));

        let codex = "2026-11-29T21:16:57.547106Z ERROR rmcp::transport::worker: worker quit with fatal: Transport channel closed\nError: stream disconnected before completion\n";
        assert_eq!(stderr_summary(codex).as_deref(), Some("Error: stream disconnected before completion"));
        assert_eq!(stderr_summary("\x1b[31mboom\x1b[0m\n").as_deref(), Some("boom"));
        assert_eq!(stderr_summary("\n \n"), None);
        assert!(!is_auth_error("Error: stream disconnected"));
    }

    #[test]
    fn truncates_by_chars() {
        assert_eq!(truncate("абвгд", 3), "абв…");
        assert_eq!(truncate("abc", 3), "abc");
    }
}
