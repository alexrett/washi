//! AI assistants for Washi, through the CLIs the user already has installed
//! (Claude Code, OpenAI Codex, Gemini CLI, Ollama) — no API keys of our own.
//!
//! Typical use, all off the UI thread:
//!
//! ```no_run
//! use std::sync::atomic::AtomicBool;
//! let providers = ai::detect(); // slow: once, at startup or on first use
//! let request = ai::prompts::transform(&ai::prompts::Action::FixGrammar, "Teh text", "Teh text");
//! let cancel = AtomicBool::new(false);
//! let answer = ai::run(&providers[0], &request, &cancel, |delta| print!("{delta}"))?;
//! let replacement = ai::prompts::clean_answer(&answer);
//! # Ok::<(), ai::Error>(())
//! ```
//!
//! Every CLI is asked to answer with text only: tools are disabled or
//! sandboxed read-only, the child runs in a fresh empty temporary directory,
//! and its stdin is closed after the prompt so it can never wait for input.

mod detect;
mod parse;
mod process;
pub mod prompts;

use std::fmt;
use std::path::PathBuf;

pub use detect::{detect, search_path};
pub use process::run;

/// Which assistant CLI a [`Provider`] drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Claude,
    Codex,
    Gemini,
    Ollama,
}

impl Kind {
    /// Human name: "Claude", "Codex", "Gemini", "Ollama".
    pub fn name(self) -> &'static str {
        match self {
            Kind::Claude => "Claude",
            Kind::Codex => "Codex",
            Kind::Gemini => "Gemini",
            Kind::Ollama => "Ollama",
        }
    }

    /// Stable lowercase id, also the executable's name.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Claude => "claude",
            Kind::Codex => "codex",
            Kind::Gemini => "gemini",
            Kind::Ollama => "ollama",
        }
    }
}

/// One usable assistant: a CLI plus, optionally, a model.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Provider {
    pub kind: Kind,
    /// Absolute path to the executable.
    pub program: PathBuf,
    /// Ollama: the model name (required). Others: `None` uses the CLI's
    /// configured default; `Some` is passed as `--model`.
    pub model: Option<String>,
}

impl Provider {
    /// Menu label: "Claude", "Codex", "Gemini", "Ollama · llama3.2".
    pub fn label(&self) -> String {
        match &self.model {
            Some(model) => format!("{} · {model}", self.kind.name()),
            None => self.kind.name().to_string(),
        }
    }

    /// Stable id for settings: "claude", "codex", "gemini", "ollama:llama3.2"
    /// (any kind with a model gets the ":model" suffix).
    pub fn id(&self) -> String {
        match &self.model {
            Some(model) => format!("{}:{model}", self.kind.id()),
            None => self.kind.id().to_string(),
        }
    }
}

/// What to ask. Build one with [`prompts`], or by hand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    /// Instructions: how to behave and what to answer with.
    pub system: String,
    /// The user turn: document, selection, question.
    pub prompt: String,
}

/// Why [`run`] produced no answer. `Display` gives a short message for the UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The cancel flag was set; the child was killed.
    Cancelled,
    /// The CLI says it isn't signed in / authorized. The message is the CLI's own.
    NotSignedIn(String),
    /// Anything else: couldn't start, nonzero exit, error from the service.
    Failed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Cancelled => f.write_str("Cancelled"),
            Error::NotSignedIn(message) | Error::Failed(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(kind: Kind, model: Option<&str>) -> Provider {
        Provider {
            kind,
            program: PathBuf::from("/bin/x"),
            model: model.map(str::to_string),
        }
    }

    #[test]
    fn labels_and_ids() {
        assert_eq!(provider(Kind::Claude, None).label(), "Claude");
        assert_eq!(provider(Kind::Claude, None).id(), "claude");
        assert_eq!(provider(Kind::Codex, None).id(), "codex");
        assert_eq!(provider(Kind::Gemini, None).label(), "Gemini");
        let ollama = provider(Kind::Ollama, Some("llama3.2"));
        assert_eq!(ollama.label(), "Ollama · llama3.2");
        assert_eq!(ollama.id(), "ollama:llama3.2");
    }
}
