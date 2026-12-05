//! Running a CLI: arguments per provider, streaming, cancellation, errors.

use std::cell::Cell;
use std::ffi::OsString;
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::detect::child_path;
use crate::parse::{self, AnsiStripper, LineParser, take_utf8};
use crate::{Error, Kind, Provider, Request};

const POLL: Duration = Duration::from_millis(30);
/// How long to wait for stdout to close after the child exited (a leftover
/// grandchild may hold it open) before killing the group.
const LINGER: Duration = Duration::from_secs(1);
const STDERR_KEEP: usize = 64 * 1024;

/// Claude Code's built-in tools, denied in the conservative fallback.
const CLAUDE_TOOLS: &str = "Bash,BashOutput,KillShell,Edit,MultiEdit,Write,NotebookEdit,Read,Glob,Grep,LS,\
                            WebFetch,WebSearch,Task,TodoWrite,SlashCommand,Skill";

#[cfg(unix)]
unsafe extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}
#[cfg(unix)]
const SIGKILL: i32 = 9;

/// Its own process group on Unix, so [`kill_tree`] reaches grandchildren; no
/// console window flashing up on Windows.
fn detach(command: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
}

/// Asks `provider` and blocks until it answers.
///
/// Text is streamed through `on_text` as it arrives (each call is new text to
/// append; Codex delivers its whole answer at once). Returns the full answer,
/// unmodified — see [`prompts::clean_answer`](crate::prompts::clean_answer).
/// When `cancel` becomes true the child (and its process group) is killed and
/// `Err(Error::Cancelled)` is returned.
///
/// The child runs in a fresh empty temporary directory with
/// [`search_path`](crate::search_path) as PATH, tools disabled or sandboxed
/// read-only, the prompt on stdin, and stdin closed afterwards.
pub fn run(
    provider: &Provider,
    request: &Request,
    cancel: &AtomicBool,
    mut on_text: impl FnMut(&str),
) -> Result<String, Error> {
    let streamed = Cell::new(false);
    let mut emit = |text: &str| {
        streamed.set(true);
        on_text(text);
    };
    let first = attempt(provider, request, true, cancel, &mut emit);
    match first {
        // An older Claude Code that lacks one of our flags: retry with the
        // long-standing ones only.
        Err(Error::Failed(ref message))
            if provider.kind == Kind::Claude
                && !streamed.get()
                && message.to_lowercase().contains("unknown option") =>
        {
            attempt(provider, request, false, cancel, &mut emit)
        }
        other => other,
    }
}

struct Plan {
    args: Vec<OsString>,
    env: Vec<(&'static str, OsString)>,
    stdin: String,
    parser: Option<LineParser>,
}

fn plan(provider: &Provider, request: &Request, full: bool, dir: &TempDir) -> Result<Plan, Error> {
    let os = |s: &str| OsString::from(s);
    let model = provider.model.as_deref();
    let plan = match provider.kind {
        Kind::Claude => {
            let mut args: Vec<OsString> = [
                "-p",
                "--output-format",
                "stream-json",
                "--verbose",
                "--include-partial-messages",
            ]
            .map(os)
            .into();
            if full {
                if !request.system.is_empty() {
                    args.extend([os("--system-prompt"), os(&request.system)]);
                }
                args.extend(
                    ["--tools", "", "--strict-mcp-config", "--no-session-persistence"].map(os),
                );
            } else {
                if !request.system.is_empty() {
                    args.extend([os("--append-system-prompt"), os(&request.system)]);
                }
                args.extend([os("--disallowedTools"), os(CLAUDE_TOOLS)]);
            }
            if let Some(model) = model {
                args.extend([os("--model"), os(model)]);
            }
            Plan {
                args,
                env: Vec::new(),
                stdin: request.prompt.clone(),
                parser: Some(LineParser::Claude(Default::default())),
            }
        }
        Kind::Codex => {
            let mut args: Vec<OsString> = [
                "exec",
                "--json",
                "--skip-git-repo-check",
                "--sandbox",
                "read-only",
                "--ephemeral",
                "--color",
                "never",
            ]
            .map(os)
            .into();
            if let Some(model) = model {
                args.extend([os("-m"), os(model)]);
            }
            args.push(os("-"));
            Plan {
                args,
                env: Vec::new(),
                stdin: combined(request),
                parser: Some(LineParser::Codex(Default::default())),
            }
        }
        Kind::Gemini => {
            // Headless with the default approval mode: anything that would
            // need approval (edits, shell) is denied. Plan mode would make
            // Gemini write implementation plans instead of answering.
            let mut args: Vec<OsString> =
                ["-p", "", "-o", "stream-json", "--approval-mode", "default"].map(os).into();
            if let Some(model) = model {
                args.extend([os("-m"), os(model)]);
            }
            let mut env = vec![("GEMINI_CLI_TRUST_WORKSPACE", os("true"))];
            let mut stdin = combined(request);
            if !request.system.is_empty() {
                // Replaces Gemini's coding-agent system prompt with ours.
                let path = dir.root.join("system.md");
                if std::fs::write(&path, &request.system).is_ok() {
                    env.push(("GEMINI_SYSTEM_MD", path.into_os_string()));
                    stdin = request.prompt.clone();
                }
            }
            Plan {
                args,
                env,
                stdin,
                parser: Some(LineParser::Gemini(Default::default())),
            }
        }
        Kind::Ollama => {
            let Some(model) = model else {
                return Err(Error::Failed("No Ollama model selected".into()));
            };
            Plan {
                args: ["run", model, "--hidethinking", "--nowordwrap"].map(os).into(),
                env: Vec::new(),
                stdin: combined(request),
                parser: None,
            }
        }
    };
    Ok(plan)
}

/// System and prompt in one text, for CLIs without a system-prompt option.
fn combined(request: &Request) -> String {
    if request.system.is_empty() {
        request.prompt.clone()
    } else {
        format!("{}\n\n{}", request.system, request.prompt)
    }
}

fn attempt(
    provider: &Provider,
    request: &Request,
    full: bool,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(&str),
) -> Result<String, Error> {
    let name = provider.kind.name();
    let dir = TempDir::new()
        .map_err(|e| Error::Failed(format!("Couldn't create a temporary folder: {e}")))?;
    let Plan {
        args,
        env,
        stdin,
        mut parser,
    } = plan(provider, request, full, &dir)?;

    let mut command = Command::new(&provider.program);
    command
        .args(&args)
        .current_dir(&dir.work)
        .env("PATH", child_path(&provider.program))
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    detach(&mut command);
    for (key, value) in env {
        command.env(key, value);
    }
    let mut child = command
        .spawn()
        .map_err(|e| Error::Failed(format!("Couldn't start {name}: {e}")))?;

    let mut stdin_pipe = child.stdin.take();
    thread::spawn(move || {
        if let Some(pipe) = stdin_pipe.as_mut() {
            let _ = pipe.write_all(stdin.as_bytes());
        }
        // Dropping the pipe closes stdin: no interactive prompts.
    });

    let (out_tx, out_rx) = mpsc::channel::<Vec<u8>>();
    if let Some(mut stdout) = child.stdout.take() {
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match stdout.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if out_tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(_) => break,
                }
            }
        });
    }
    let (err_tx, err_rx) = mpsc::channel::<Vec<u8>>();
    if let Some(stderr) = child.stderr.take() {
        thread::spawn(move || {
            let _ = err_tx.send(read_tail(stderr, STDERR_KEEP));
        });
    }

    let mut answer = String::new();
    let mut push = |text: &str, answer: &mut String| {
        if !text.is_empty() {
            answer.push_str(text);
            emit(text);
        }
    };
    let mut lines: Vec<u8> = Vec::new();
    let mut raw: Vec<u8> = Vec::new();
    let mut stripper = AnsiStripper::default();
    let mut status: Option<ExitStatus> = None;
    let mut exited_at: Option<Instant> = None;
    loop {
        if cancel.load(Ordering::Relaxed) {
            kill_tree(&mut child);
            let _ = child.wait();
            return Err(Error::Cancelled);
        }
        match out_rx.recv_timeout(POLL) {
            Ok(chunk) => match parser.as_mut() {
                Some(parser) => {
                    lines.extend_from_slice(&chunk);
                    while let Some(end) = lines.iter().position(|&b| b == b'\n') {
                        let line: Vec<u8> = lines.drain(..=end).collect();
                        if let Some(text) = parser.line(&String::from_utf8_lossy(&line)) {
                            push(&text, &mut answer);
                        }
                    }
                }
                None => {
                    raw.extend_from_slice(&chunk);
                    let text = stripper.push(&take_utf8(&mut raw));
                    push(&text, &mut answer);
                }
            },
            Err(RecvTimeoutError::Timeout) => {
                if status.is_none()
                    && let Ok(Some(exit)) = child.try_wait()
                {
                    status = Some(exit);
                    exited_at = Some(Instant::now());
                }
                if exited_at.is_some_and(|t| t.elapsed() > LINGER) {
                    kill_tree(&mut child);
                    break;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    if let Some(parser) = parser.as_mut()
        && !lines.is_empty()
        && let Some(text) = parser.line(&String::from_utf8_lossy(&lines))
    {
        push(&text, &mut answer);
    }

    let status = match status {
        Some(status) => status,
        None => loop {
            if cancel.load(Ordering::Relaxed) {
                kill_tree(&mut child);
                let _ = child.wait();
                return Err(Error::Cancelled);
            }
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => thread::sleep(POLL),
                Err(e) => return Err(Error::Failed(format!("{name} failed: {e}"))),
            }
        },
    };
    let stderr = err_rx.recv_timeout(LINGER).unwrap_or_default();
    let stderr = parse::stderr_summary(&String::from_utf8_lossy(&stderr));

    let finish = parser.as_mut().map(LineParser::finish).unwrap_or_default();
    if let Some(error) = finish.error {
        return Err(classify(error));
    }
    if let Some(text) = finish.text {
        push(&text, &mut answer);
    }
    if !status.success() {
        let code = match status.code() {
            Some(code) => format!("exit code {code}"),
            None => "killed by a signal".to_string(),
        };
        return Err(classify(match stderr {
            Some(message) => format!("{message} ({code})"),
            None => format!("{name} failed ({code})"),
        }));
    }
    if answer.trim().is_empty() {
        return Err(classify(match stderr {
            Some(message) => format!("{name} returned no answer: {message}"),
            None => format!("{name} returned no answer"),
        }));
    }
    Ok(answer)
}

fn classify(message: String) -> Error {
    if parse::is_auth_error(&message) {
        Error::NotSignedIn(message)
    } else {
        Error::Failed(message)
    }
}

/// Reads to EOF, keeping only the last `keep` bytes (never blocks the writer).
fn read_tail(mut reader: impl Read, keep: usize) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                kept.extend_from_slice(&buf[..n]);
                if kept.len() > 2 * keep {
                    kept.drain(..kept.len() - keep);
                }
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    if kept.len() > keep {
        kept.drain(..kept.len() - keep);
    }
    kept
}

/// Kills the child's whole process group (it was spawned as group leader).
pub(crate) fn kill_tree(child: &mut Child) {
    #[cfg(unix)]
    if let Ok(pid) = i32::try_from(child.id())
        && pid > 0
    {
        // SAFETY: plain syscall; a negative pid addresses the process group.
        unsafe {
            kill(-pid, SIGKILL);
        }
    }
    #[cfg(windows)]
    {
        // npm's `.cmd` shims run node under cmd.exe: end the whole tree.
        let mut taskkill = Command::new("taskkill");
        taskkill.args(["/T", "/F", "/PID", &child.id().to_string()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        detach(&mut taskkill);
        let _ = taskkill.status();
    }
    let _ = child.kill();
}

/// Runs `command` (stdin closed, stderr dropped unless set) and returns its
/// exit status and stdout, or `None` if it can't start or exceeds `timeout`.
pub(crate) fn output_with_timeout(
    mut command: Command,
    timeout: Duration,
) -> Option<(ExitStatus, String)> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    detach(&mut command);
    let mut child = command.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut out = Vec::new();
        let _ = stdout.read_to_end(&mut out);
        let _ = tx.send(out);
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            _ => {
                kill_tree(&mut child);
                let _ = child.wait();
                return None;
            }
        }
    };
    kill_tree(&mut child); // stragglers holding stdout
    let out = rx.recv_timeout(LINGER).ok()?;
    Some((status, String::from_utf8_lossy(&out).into_owned()))
}

/// `$TMPDIR/washi-ai-…/` with an empty `work/` subfolder (the child's cwd);
/// removed on drop.
struct TempDir {
    root: PathBuf,
    work: PathBuf,
}

impl TempDir {
    fn new() -> std::io::Result<TempDir> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("washi-ai-{}-{nanos}-{n}", std::process::id()));
        let work = root.join("work");
        std::fs::create_dir_all(&work)?;
        Ok(TempDir { root, work })
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

// The fake CLIs are shell scripts.
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::sync::Arc;

    /// A fake "ollama" (raw stdout) that echoes stdin back with ANSI noise.
    fn fake(script: &str) -> (TempDir, Provider) {
        let dir = TempDir::new().unwrap();
        let program = dir.root.join("ollama");
        std::fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let provider = Provider {
            kind: Kind::Ollama,
            program,
            model: Some("fake".into()),
        };
        (dir, provider)
    }

    fn request(prompt: &str) -> Request {
        Request {
            system: "SYS".into(),
            prompt: prompt.into(),
        }
    }

    #[test]
    fn streams_raw_output_and_strips_ansi() {
        let (_dir, provider) =
            fake(r#"printf '\033[?25l\033[2K'; cat; printf ' [%s %s]' "$1" "$(pwd | grep -c washi-ai)""#);
        let cancel = AtomicBool::new(false);
        let mut seen = String::new();
        let answer = run(&provider, &request("hello"), &cancel, |t| seen.push_str(t)).unwrap();
        assert_eq!(answer, "SYS\n\nhello [run 1]");
        assert_eq!(seen, answer);
    }

    #[test]
    fn nonzero_exit_reports_stderr_and_code() {
        let (_dir, provider) = fake("echo 'Error: could not connect to ollama server' >&2; exit 3");
        let cancel = AtomicBool::new(false);
        let err = run(&provider, &request("x"), &cancel, |_| {}).unwrap_err();
        assert_eq!(
            err,
            Error::Failed("Error: could not connect to ollama server (exit code 3)".into())
        );
        let (_dir, provider) = fake("echo 'Error: not logged in' >&2; exit 1");
        let err = run(&provider, &request("x"), &cancel, |_| {}).unwrap_err();
        assert!(matches!(err, Error::NotSignedIn(_)), "{err:?}");
    }

    #[test]
    fn empty_answer_is_an_error() {
        let (_dir, provider) = fake("cat > /dev/null");
        let cancel = AtomicBool::new(false);
        let err = run(&provider, &request("x"), &cancel, |_| {}).unwrap_err();
        assert_eq!(err, Error::Failed("Ollama returned no answer".into()));
    }

    #[test]
    fn cancel_kills_the_child() {
        let (_dir, provider) = fake("printf 'partial'; sleep 30; echo never");
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let start = Instant::now();
        let result = run(&provider, &request("x"), &cancel, move |t| {
            assert_eq!(t, "partial");
            flag.store(true, Ordering::Relaxed);
        });
        assert_eq!(result, Err(Error::Cancelled));
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn missing_program_fails_cleanly() {
        let provider = Provider {
            kind: Kind::Codex,
            program: PathBuf::from("/nonexistent/codex"),
            model: None,
        };
        let cancel = AtomicBool::new(false);
        let err = run(&provider, &request("x"), &cancel, |_| {}).unwrap_err();
        assert!(err.to_string().starts_with("Couldn't start Codex"), "{err}");
    }

    #[test]
    fn output_with_timeout_works_and_times_out() {
        let mut ok = Command::new("/bin/sh");
        ok.args(["-c", "printf hi"]);
        let (status, out) = output_with_timeout(ok, Duration::from_secs(3)).unwrap();
        assert!(status.success());
        assert_eq!(out, "hi");
        let mut slow = Command::new("/bin/sh");
        slow.args(["-c", "sleep 10"]);
        let start = Instant::now();
        assert!(output_with_timeout(slow, Duration::from_millis(200)).is_none());
        assert!(start.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn claude_flags() {
        let dir = TempDir::new().unwrap();
        let provider = Provider {
            kind: Kind::Claude,
            program: PathBuf::from("/x/claude"),
            model: None,
        };
        let full = plan(&provider, &request("p"), true, &dir).unwrap();
        let args: Vec<_> = full.args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(args.windows(2).any(|w| w == ["--system-prompt", "SYS"]));
        assert!(args.windows(2).any(|w| w == ["--tools", ""]));
        assert_eq!(full.stdin, "p");
        let safe = plan(&provider, &request("p"), false, &dir).unwrap();
        let args: Vec<_> = safe.args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(args.windows(2).any(|w| w == ["--append-system-prompt", "SYS"]));
        assert!(args.contains(&"--disallowedTools".to_string()));
    }

    #[test]
    fn gemini_system_prompt_goes_to_a_file() {
        let dir = TempDir::new().unwrap();
        let provider = Provider {
            kind: Kind::Gemini,
            program: PathBuf::from("/x/gemini"),
            model: None,
        };
        let p = plan(&provider, &request("p"), true, &dir).unwrap();
        let (_, path) = p.env.iter().find(|(k, _)| *k == "GEMINI_SYSTEM_MD").unwrap();
        assert_eq!(std::fs::read_to_string(Path::new(path)).unwrap(), "SYS");
        assert_eq!(p.stdin, "p");
    }
}
