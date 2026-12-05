//! Finding the CLIs. A GUI app started from Finder gets a minimal PATH, so we
//! ask the user's login shell for theirs and add the usual install locations.

use std::ffi::OsString;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

use crate::process::output_with_timeout;
use crate::{Kind, Provider};

/// Install locations to search besides the login shell's PATH (`~` = home).
const WELL_KNOWN: &[&str] = &[
    "~/.local/bin",
    "~/.claude/local",
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "~/.npm-global/bin",
    "~/.bun/bin",
    "~/.volta/bin",
    "~/.cargo/bin",
];

const SYSTEM: &[&str] = &["/usr/bin", "/bin", "/usr/sbin", "/sbin"];

#[cfg(not(windows))]
const SHELL_TIMEOUT: Duration = Duration::from_secs(3);
const OLLAMA_LIST_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(not(windows))]
const MARKER: &str = "__WASHI_PATH__";

/// Finds the installed assistants: Claude, Codex, Gemini (each with the CLI's
/// default model) and one Ollama provider per installed model (none when the
/// Ollama server isn't running or has no models).
///
/// Slow (spawns a login shell and `ollama list`): call off the UI thread, once.
pub fn detect() -> Vec<Provider> {
    let mut providers = Vec::new();
    for kind in [Kind::Claude, Kind::Codex, Kind::Gemini] {
        if let Some(program) = find(kind.id()) {
            providers.push(Provider {
                kind,
                program,
                model: None,
            });
        }
    }
    if let Some(program) = find(Kind::Ollama.id()) {
        for model in ollama_models(&program) {
            providers.push(Provider {
                kind: Kind::Ollama,
                program: program.clone(),
                model: Some(model),
            });
        }
    }
    providers
}

/// The PATH to give child processes: the login shell's PATH, the well-known
/// install directories (including nvm's node versions), this process's PATH
/// and the system directories, deduplicated. CLIs that are node scripts need
/// it to find `node`. [`run`](crate::run) already sets it; this is for
/// spawning other commands the same way.
///
/// Computed once and cached; the first call may take up to ~3 s.
pub fn search_path() -> OsString {
    std::env::join_paths(search_dirs()).unwrap_or_default()
}

/// PATH for running `program`: its own directory first, then [`search_path`].
pub(crate) fn child_path(program: &Path) -> OsString {
    let mut dirs: Vec<&Path> = Vec::new();
    if let Some(parent) = program.parent() {
        dirs.push(parent);
    }
    dirs.extend(search_dirs().iter().map(PathBuf::as_path));
    std::env::join_paths(dirs).unwrap_or_else(|_| search_path())
}

fn search_dirs() -> &'static [PathBuf] {
    static DIRS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    DIRS.get_or_init(compute_search_dirs)
}

fn compute_search_dirs() -> Vec<PathBuf> {
    // Windows has no `HOME`; its home folder is `USERPROFILE`.
    let home = std::env::var_os("HOME")
        .or_else(|| if cfg!(windows) { std::env::var_os("USERPROFILE") } else { None })
        .map(PathBuf::from);
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(path) = login_shell_path() {
        candidates.extend(std::env::split_paths(&path));
    }
    for dir in WELL_KNOWN {
        match (dir.strip_prefix("~/"), &home) {
            (Some(rest), Some(home)) => candidates.push(home.join(rest)),
            (Some(_), None) => {}
            (None, _) => candidates.push(PathBuf::from(dir)),
        }
    }
    if let Some(home) = &home {
        candidates.extend(nvm_bins(&home.join(".nvm/versions/node")));
    }
    if let Some(path) = std::env::var_os("PATH") {
        candidates.extend(std::env::split_paths(&path));
    }
    candidates.extend(SYSTEM.iter().map(PathBuf::from));
    #[cfg(windows)]
    candidates.extend(windows_dirs());

    let mut dirs: Vec<PathBuf> = Vec::new();
    for dir in candidates {
        // A ':' would split a Unix PATH; on Windows every absolute path has one.
        let usable = dir.is_absolute() && (cfg!(windows) || !dir.to_string_lossy().contains(':')) && dir.is_dir();
        if usable && !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

/// `$SHELL -l -c 'printf …"$PATH"…'`, or `None` on any failure or timeout.
#[cfg(windows)]
fn login_shell_path() -> Option<String> {
    // No login shell: a GUI app gets the user's full PATH from Windows.
    None
}

/// Where Windows installers put the CLIs: npm's global `.cmd` shims and
/// Ollama's per-user install.
#[cfg(windows)]
fn windows_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(roaming) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(roaming).join("npm"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(&local).join("Programs").join("Ollama"));
    }
    dirs
}

#[cfg(not(windows))]
fn login_shell_path() -> Option<String> {
    let fallback = if cfg!(target_os = "macos") { "/bin/zsh" } else { "/bin/sh" };
    let shell = std::env::var_os("SHELL")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback.into());
    let mut command = Command::new(shell);
    command
        .arg("-l")
        .arg("-c")
        .arg(format!("printf '{MARKER}%s{MARKER}' \"$PATH\""));
    let (status, stdout) = output_with_timeout(command, SHELL_TIMEOUT)?;
    if !status.success() {
        return None;
    }
    extract_marked(&stdout).map(str::to_string)
}

/// The text between the two markers (profile scripts may print around it).
#[cfg(not(windows))]
fn extract_marked(stdout: &str) -> Option<&str> {
    let start = stdout.find(MARKER)? + MARKER.len();
    let len = stdout[start..].find(MARKER)?;
    Some(&stdout[start..start + len]).filter(|s| !s.is_empty())
}

/// `~/.nvm/versions/node/*/bin`, newest version first.
fn nvm_bins(versions: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(versions) else {
        return Vec::new();
    };
    let mut dirs: Vec<(Vec<u64>, PathBuf)> = entries
        .flatten()
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let version = name
                .trim_start_matches('v')
                .split('.')
                .map(|part| part.parse().unwrap_or(0))
                .collect();
            (version, entry.path().join("bin"))
        })
        .collect();
    dirs.sort_by(|a, b| b.0.cmp(&a.0));
    dirs.into_iter().map(|(_, dir)| dir).collect()
}

fn find(name: &str) -> Option<PathBuf> {
    search_dirs().iter().find_map(|dir| {
        if cfg!(windows) {
            // `claude.exe`, or npm's `claude.cmd` shim.
            ["exe", "cmd", "bat"].iter().map(|ext| dir.join(name).with_extension(ext)).find(|path| is_executable(path))
        } else {
            Some(dir.join(name)).filter(|path| is_executable(path))
        }
    })
}

/// A regular file (after following symlinks, so dangling links fail) with an
/// executable bit.
#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// Windows has no executable bit: [`find`] only asks for `.exe`/`.cmd`/`.bat`.
#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.is_file())
}

fn ollama_models(program: &Path) -> Vec<String> {
    let mut command = Command::new(program);
    command
        .arg("list")
        .env("PATH", child_path(program))
        .env("NO_COLOR", "1")
        .stderr(Stdio::null());
    match output_with_timeout(command, OLLAMA_LIST_TIMEOUT) {
        Some((status, stdout)) if status.success() => parse_ollama_list(&stdout),
        _ => Vec::new(),
    }
}

/// Model names from `ollama list` output, `:latest` dropped, embedding-only
/// models skipped (they can't chat).
pub(crate) fn parse_ollama_list(stdout: &str) -> Vec<String> {
    let mut models: Vec<String> = Vec::new();
    for line in stdout.lines() {
        let Some(name) = line.split_whitespace().next() else {
            continue;
        };
        if name == "NAME" || name.to_lowercase().contains("embed") {
            continue;
        }
        let name = name.strip_suffix(":latest").unwrap_or(name).to_string();
        if !models.contains(&name) {
            models.push(name);
        }
    }
    models
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ollama_list() {
        let out = "NAME                       ID              SIZE      MODIFIED\n\
                   llama3.2:latest            a80c4f17acd5    2.0 GB    2 weeks ago\n\
                   qwen3.5:9b                 1b2c3d4e5f60    6.1 GB    3 days ago\n\
                   nomic-embed-text:latest    0a109f422b47    274 MB    5 months ago\n\
                   \n";
        assert_eq!(parse_ollama_list(out), ["llama3.2", "qwen3.5:9b"]);
        assert!(parse_ollama_list("NAME    ID    SIZE    MODIFIED\n").is_empty());
        assert!(parse_ollama_list("").is_empty());
    }

    #[test]
    #[cfg(not(windows))]
    fn extracts_path_between_markers() {
        let out = format!("Welcome!\n{MARKER}/a/bin:/b/bin{MARKER}\n");
        assert_eq!(extract_marked(&out), Some("/a/bin:/b/bin"));
        assert_eq!(extract_marked("no markers"), None);
        assert_eq!(extract_marked(&format!("{MARKER}{MARKER}")), None);
    }

    #[test]
    #[cfg(unix)]
    fn dangling_symlink_is_not_executable() {
        let dir = std::env::temp_dir().join(format!("washi-ai-detect-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("dangling");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(dir.join("missing"), &link).unwrap();
        assert!(!is_executable(&link));
        assert!(is_executable(Path::new("/bin/sh")));
        assert!(!is_executable(Path::new("/bin")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nvm_versions_sort_newest_first() {
        let dir = std::env::temp_dir().join(format!("washi-ai-nvm-{}", std::process::id()));
        for v in ["v18.20.1", "v22.3.0", "v20.11.0"] {
            std::fs::create_dir_all(dir.join(v).join("bin")).unwrap();
        }
        let bins = nvm_bins(&dir);
        let names: Vec<_> = bins
            .iter()
            .map(|p| p.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["v22.3.0", "v20.11.0", "v18.20.1"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
