//! Finding the `git` binary and running it without ever waiting for input.
//!
//! The app is started from Finder, so `PATH` is minimal and there is no
//! terminal: every call gets a null stdin, `GIT_TERMINAL_PROMPT=0`, editors
//! that exit at once, and a deadline after which the whole process group is
//! killed.

use std::env;
use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::Error;

/// How long a network operation may go without printing anything (git
/// prints progress while it transfers) before it is killed.
pub const NETWORK_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// Hard cap for a network operation, even one that keeps printing.
pub const NETWORK_TOTAL_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// Cap for local operations (they may run hooks).
pub const LOCAL_TIMEOUT: Duration = Duration::from_secs(120);

/// What kind of git call this is; decides timeouts and environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Read-only (status, log, rev-parse): `GIT_OPTIONAL_LOCKS=0`.
    Read,
    /// Writes the repository but stays local (add, commit, rebase).
    Local,
    /// Talks to a remote (fetch, pull, push).
    Network,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    pub total: Duration,
    pub idle: Option<Duration>,
}

impl Kind {
    fn limits(self) -> Limits {
        match self {
            Kind::Read | Kind::Local => Limits {
                total: LOCAL_TIMEOUT,
                idle: None,
            },
            Kind::Network => Limits {
                total: NETWORK_TOTAL_TIMEOUT,
                idle: Some(NETWORK_IDLE_TIMEOUT),
            },
        }
    }
}

/// The result of one git invocation.
#[derive(Debug, Clone)]
pub(crate) struct Output {
    pub kind: Kind,
    pub success: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
    pub timed_out: bool,
}

impl Output {
    pub fn stdout_str(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }

    /// stdout and stderr together, with progress meters collapsed to their
    /// final state: what the app shows as "details".
    pub fn text(&self) -> String {
        let mut all = clean(&self.stdout_str());
        let err = clean(&self.stderr);
        if !all.is_empty() && !err.is_empty() {
            all.push('\n');
        }
        all.push_str(&err);
        all
    }
}

/// Keeps only the last `\r`-separated state of each line and drops blank lines.
pub(crate) fn clean(s: &str) -> String {
    s.lines()
        .map(|line| line.rsplit('\r').find(|seg| !seg.trim().is_empty()).unwrap_or(""))
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

static GIT: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The git binary to use, found once and cached (only a success is cached,
/// so installing git while the app runs is picked up on the next call).
pub(crate) fn git_binary() -> Option<PathBuf> {
    let mut cached = GIT.lock().unwrap_or_else(|e| e.into_inner());
    if cached.is_none() {
        *cached = find_git();
    }
    cached.clone()
}

fn find_git() -> Option<PathBuf> {
    let system = Path::new("/usr/bin/git");
    let mut candidates = vec![
        PathBuf::from("/opt/homebrew/bin/git"),
        PathBuf::from("/usr/local/bin/git"),
    ];
    if let Some(path) = env::var_os("PATH") {
        let name = if cfg!(windows) { "git.exe" } else { "git" };
        candidates.extend(env::split_paths(&path).map(|dir| dir.join(name)));
    }
    // Git for Windows, when its installer didn't put it on PATH.
    #[cfg(windows)]
    for var in ["ProgramFiles", "LOCALAPPDATA"] {
        if let Some(root) = env::var_os(var) {
            let programs = if var == "LOCALAPPDATA" { PathBuf::from(root).join("Programs") } else { PathBuf::from(root) };
            candidates.push(programs.join("Git").join("cmd").join("git.exe"));
        }
    }
    for candidate in candidates {
        if candidate != system && is_executable(&candidate) && works(&candidate) {
            return Some(candidate);
        }
    }
    // On macOS /usr/bin/git is a shim that only works (and otherwise pops up
    // an installer) when the Command Line Tools or Xcode are installed.
    if is_executable(system) && developer_tools_installed() && works(system) {
        return Some(system.to_path_buf());
    }
    None
}

#[cfg(target_os = "macos")]
fn developer_tools_installed() -> bool {
    if Path::new("/Library/Developer/CommandLineTools/usr/bin/git").exists() {
        return true;
    }
    Command::new("/usr/bin/xcode-select")
        .arg("-p")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| {
            let dir = String::from_utf8_lossy(&out.stdout).trim().to_string();
            Path::new(&dir).join("usr/bin/git").exists()
        })
        .unwrap_or(false)
}

#[cfg(not(target_os = "macos"))]
fn developer_tools_installed() -> bool {
    true
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

fn works(git: &Path) -> bool {
    Command::new(git)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// `PATH` for git and the helpers it starts (ssh, credential helpers,
/// git-lfs): the inherited one first, so the system ssh that knows the macOS
/// keychain wins, then git's own directory and the Homebrew prefixes.
fn child_path(git: &Path) -> OsString {
    let mut dirs: Vec<PathBuf> = env::var_os("PATH")
        .map(|p| env::split_paths(&p).collect())
        .unwrap_or_default();
    let extra = [
        git.parent().map(Path::to_path_buf),
        Some(PathBuf::from("/usr/bin")),
        Some(PathBuf::from("/bin")),
        Some(PathBuf::from("/opt/homebrew/bin")),
        Some(PathBuf::from("/usr/local/bin")),
    ];
    for dir in extra.into_iter().flatten() {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    env::join_paths(dirs).unwrap_or_else(|_| OsString::from("/usr/bin:/bin"))
}

/// Runs `git -C dir <args>` with the given kind's timeouts.
pub(crate) fn run<I, S>(dir: &Path, args: I, kind: Kind, envs: &[(&str, &str)]) -> Result<Output, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_with_limits(dir, args, kind, envs, kind.limits())
}

pub(crate) fn run_with_limits<I, S>(
    dir: &Path,
    args: I,
    kind: Kind,
    envs: &[(&str, &str)],
    limits: Limits,
) -> Result<Output, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let git = git_binary().ok_or(Error::NotFound)?;
    let mut cmd = Command::new(&git);
    cmd.arg("-C")
        .arg(dir)
        .args(["-c", "core.quotepath=off", "-c", "color.ui=false"])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("PATH", child_path(&git))
        .env("LC_ALL", "C")
        .env_remove("LANGUAGE")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_EDITOR", "true")
        .env("GIT_SEQUENCE_EDITOR", "true")
        .env("GIT_MERGE_AUTOEDIT", "no")
        .env("GIT_PAGER", "cat");
    if kind == Kind::Read {
        cmd.env("GIT_OPTIONAL_LOCKS", "0");
    }
    for (key, value) in envs {
        cmd.env(key, value);
    }
    #[cfg(test)]
    for (key, value) in crate::tests::HERMETIC_ENV {
        cmd.env(key, value);
    }
    #[cfg(unix)]
    {
        // Own process group, so a timeout also kills ssh and hook children.
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        // No console window flashing up for each git call.
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let mut child = cmd.spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::NotFound,
        _ => Error::Failed(format!("Couldn't start git: {e}")),
    })?;

    let start = Instant::now();
    let activity = Arc::new(AtomicU64::new(0));
    let (out_thread, out_buf) = reader(child.stdout.take(), start, activity.clone());
    let (err_thread, err_buf) = reader(child.stderr.take(), start, activity.clone());

    let mut nap = Duration::from_millis(1);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {}
            Err(e) => {
                kill_tree(&mut child);
                return Err(Error::Failed(format!("Lost track of git: {e}")));
            }
        }
        let elapsed = start.elapsed();
        let idle = elapsed.saturating_sub(Duration::from_millis(activity.load(Ordering::Relaxed)));
        if elapsed > limits.total || limits.idle.is_some_and(|limit| idle > limit) {
            kill_tree(&mut child);
            timed_out = true;
            break None;
        }
        thread::sleep(nap);
        nap = (nap * 2).min(Duration::from_millis(25));
    };

    // A grandchild that outlived git may still hold the pipes open; don't
    // wait for it forever.
    let deadline = Instant::now() + Duration::from_secs(2);
    while !(out_thread.is_finished() && err_thread.is_finished()) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    for handle in [out_thread, err_thread] {
        if handle.is_finished() {
            let _ = handle.join();
        }
    }
    let stdout = std::mem::take(&mut *out_buf.lock().unwrap_or_else(|e| e.into_inner()));
    let stderr = std::mem::take(&mut *err_buf.lock().unwrap_or_else(|e| e.into_inner()));
    Ok(Output {
        kind,
        success: !timed_out && status.is_some_and(|s| s.success()),
        stdout,
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
        timed_out,
    })
}

type Buffer = Arc<Mutex<Vec<u8>>>;

fn reader<R: Read + Send + 'static>(
    pipe: Option<R>,
    start: Instant,
    activity: Arc<AtomicU64>,
) -> (JoinHandle<()>, Buffer) {
    let buf: Buffer = Arc::default();
    let sink = buf.clone();
    let handle = thread::spawn(move || {
        let Some(mut pipe) = pipe else { return };
        let mut chunk = [0u8; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    sink.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&chunk[..n]);
                    activity.store(start.elapsed().as_millis() as u64, Ordering::Relaxed);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    });
    (handle, buf)
}

fn kill_tree(child: &mut Child) {
    #[cfg(unix)]
    {
        // The child leads its own process group (pgid == pid).
        let _ = Command::new("/bin/kill")
            .args(["-KILL", "--", &format!("-{}", child.id())])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}
