//! The computer's own git and SSH setup, for the desktop app: credentials
//! that git's credential helpers keep (`git credential fill`, when git is
//! installed), the SSH agent, `~/.ssh/config` and `~/.ssh/known_hosts`.
//!
//! Phones have none of this; there [`available`] is `false` and nothing here
//! is consulted.

use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// Whether this build looks at the computer's git and SSH setup.
pub(crate) const fn available() -> bool {
    cfg!(not(any(target_os = "ios", target_os = "android")))
}

/// The home folder.
pub(crate) fn home() -> Option<PathBuf> {
    #[cfg(windows)]
    let var = std::env::var_os("USERPROFILE");
    #[cfg(not(windows))]
    let var = std::env::var_os("HOME");
    var.map(PathBuf::from).filter(|p| p.is_dir())
}

// --- git's credential helpers ----------------------------------------------

#[cfg(not(any(target_os = "ios", target_os = "android")))]
mod binary {
    use std::env;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::Mutex;

    static GIT: Mutex<Option<PathBuf>> = Mutex::new(None);

    /// The git binary, found once and cached (only a success is cached, so
    /// installing git while the app runs is picked up later).
    pub(crate) fn git_binary() -> Option<PathBuf> {
        let mut cached = GIT.lock().unwrap_or_else(|e| e.into_inner());
        if cached.is_none() {
            *cached = find_git();
        }
        cached.clone()
    }

    fn find_git() -> Option<PathBuf> {
        let system = Path::new("/usr/bin/git");
        let mut candidates = vec![PathBuf::from("/opt/homebrew/bin/git"), PathBuf::from("/usr/local/bin/git")];
        if let Some(path) = env::var_os("PATH") {
            let name = if cfg!(windows) { "git.exe" } else { "git" };
            candidates.extend(env::split_paths(&path).map(|dir| dir.join(name)));
        }
        // Git for Windows, when its installer didn't put it on PATH.
        #[cfg(windows)]
        for var in ["ProgramFiles", "LOCALAPPDATA"] {
            if let Some(root) = env::var_os(var) {
                let programs =
                    if var == "LOCALAPPDATA" { PathBuf::from(root).join("Programs") } else { PathBuf::from(root) };
                candidates.push(programs.join("Git").join("cmd").join("git.exe"));
            }
        }
        for candidate in candidates {
            if candidate != system && is_executable(&candidate) && works(&candidate) {
                return Some(candidate);
            }
        }
        // On macOS /usr/bin/git is a shim that only works (and otherwise pops
        // up an installer) when the Command Line Tools or Xcode are installed.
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
        let mut cmd = Command::new(git);
        cmd.arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        no_window(&mut cmd);
        cmd.status().is_ok_and(|s| s.success())
    }

    /// No console window flashing up on Windows.
    pub(crate) fn no_window(cmd: &mut Command) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        #[cfg(not(windows))]
        let _ = cmd;
    }

    /// `PATH` for git and the helper it starts: the inherited one first, then
    /// git's own folder and the usual prefixes (an app started from Finder
    /// has a minimal `PATH`).
    pub(crate) fn child_path(git: &Path) -> std::ffi::OsString {
        let mut dirs: Vec<PathBuf> = env::var_os("PATH").map(|p| env::split_paths(&p).collect()).unwrap_or_default();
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
        env::join_paths(dirs).unwrap_or_default()
    }
}

/// How long a credential helper may take (it may unlock a keyring).
#[cfg(not(any(target_os = "ios", target_os = "android")))]
const HELPER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

/// The user name and password git's credential helpers have for `url`
/// (`git credential fill`), without ever asking the user. `None` without
/// git, without a helper, or when the helper has nothing.
pub(crate) fn credential_fill(url: &str) -> Option<(String, String)> {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let git = binary::git_binary()?;
        credential_fill_with(&git, url, &[])
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let _ = url;
        None
    }
}

/// [`credential_fill`] with `git`, plus `envs` (for tests).
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) fn credential_fill_with(git: &Path, url: &str, envs: &[(&str, &str)]) -> Option<(String, String)> {
    use std::io::{Read as _, Write as _};
    use std::process::{Command, Stdio};
    use std::time::Instant;

    // `url=` is how git itself hands a URL to `credential fill`; strip any
    // user info so the helper looks the host up.
    let clean = strip_userinfo(url);
    let mut cmd = Command::new(git);
    cmd.args(["credential", "fill"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env("PATH", binary::child_path(git))
        .env("GIT_TERMINAL_PROMPT", "0")
        // Git Credential Manager: never open a window or a browser.
        .env("GCM_INTERACTIVE", "never")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .env("LC_ALL", "C");
    for (key, value) in envs {
        cmd.env(key, value);
    }
    binary::no_window(&mut cmd);
    let mut child = cmd.spawn().ok()?;
    {
        let mut stdin = child.stdin.take()?;
        let _ = write!(stdin, "url={clean}\n\n");
    }
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        let _ = stdout.read_to_string(&mut out);
        out
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if start.elapsed() > HELPER_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(20)),
            Err(_) => break None,
        }
    };
    if !status.is_some_and(|s| s.success()) {
        return None;
    }
    let out = reader.join().ok()?;
    let mut username = None;
    let mut password = None;
    for line in out.lines() {
        if let Some(v) = line.strip_prefix("username=") {
            username = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("password=") {
            password = Some(v.to_string());
        }
    }
    let password = password.filter(|p| !p.is_empty())?;
    Some((username.unwrap_or_default(), password))
}

/// `https://user:pass@host/path` → `https://host/path`.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn strip_userinfo(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else { return url.to_string() };
    let (authority, path) = match rest.find('/') {
        Some(i) => rest.split_at(i),
        None => (rest, ""),
    };
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    format!("{scheme}://{host}{path}")
}

// --- SSH ---------------------------------------------------------------------

/// Whether an SSH agent is there to ask for keys.
pub(crate) fn agent_available() -> bool {
    if !available() {
        return false;
    }
    #[cfg(windows)]
    {
        // Windows' OpenSSH agent, or PuTTY's Pageant.
        Path::new(r"\\.\pipe\openssh-ssh-agent").exists() || std::env::var_os("SSH_AUTH_SOCK").is_some()
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("SSH_AUTH_SOCK").is_some_and(|sock| Path::new(&sock).exists())
    }
}

/// What `~/.ssh/config` says about a host.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SshHost {
    /// The name to connect to (`HostName`), when it differs.
    pub hostname: Option<String>,
    pub user: Option<String>,
    pub port: Option<u16>,
    /// `IdentityFile`s, in order.
    pub identity_files: Vec<PathBuf>,
}

/// `~/.ssh/config`'s settings for `host`.
pub(crate) fn ssh_config(host: &str) -> SshHost {
    let Some(home) = home().filter(|_| available()) else { return SshHost::default() };
    let path = home.join(".ssh").join("config");
    let Ok(text) = std::fs::read_to_string(&path) else { return SshHost::default() };
    let mut out = SshHost::default();
    parse_ssh_config(&text, host, &home, &mut out, 0);
    out
}

/// Applies the lines of an ssh config file to `out`, first value winning
/// (as ssh does), `IdentityFile`s adding up. `Match` blocks are skipped.
pub(crate) fn parse_ssh_config(text: &str, host: &str, home: &Path, out: &mut SshHost, depth: usize) {
    let host = host.to_lowercase();
    // Lines before the first Host apply to every host.
    let mut active = true;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = match line.split_once(|c: char| c.is_whitespace() || c == '=') {
            Some((k, v)) => (k.trim().to_lowercase(), v.trim().trim_start_matches('=').trim()),
            None => continue,
        };
        let value = value.trim_matches('"');
        match key.as_str() {
            "host" => active = host_matches(&host, value),
            "match" => active = false,
            "include" if active && depth < 4 => {
                for word in value.split_whitespace() {
                    // Globs aren't followed.
                    if word.contains(['*', '?', '[']) {
                        continue;
                    }
                    let path = expand(word, home, &host);
                    let path = if path.is_absolute() { path } else { home.join(".ssh").join(path) };
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        parse_ssh_config(&text, &host, home, out, depth + 1);
                    }
                }
            }
            "hostname" if active && out.hostname.is_none() => {
                out.hostname = Some(value.replace("%h", &host));
            }
            "user" if active && out.user.is_none() => out.user = Some(value.to_string()),
            "port" if active && out.port.is_none() => out.port = value.parse().ok(),
            "identityfile" if active => {
                if !value.eq_ignore_ascii_case("none") {
                    let path = expand(value, home, &host);
                    let path = if path.is_absolute() { path } else { home.join(path) };
                    if !out.identity_files.contains(&path) {
                        out.identity_files.push(path);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Whether `host` matches a `Host` line's patterns (`*`, `?`, `!negated`).
fn host_matches(host: &str, patterns: &str) -> bool {
    let mut matched = false;
    for pattern in patterns.split_whitespace() {
        let pattern = pattern.to_lowercase();
        if let Some(negated) = pattern.strip_prefix('!') {
            if glob(negated.as_bytes(), host.as_bytes()) {
                return false;
            }
        } else if glob(pattern.as_bytes(), host.as_bytes()) {
            matched = true;
        }
    }
    matched
}

fn glob(pattern: &[u8], text: &[u8]) -> bool {
    match (pattern.first(), text.first()) {
        (None, None) => true,
        (Some(b'*'), _) => glob(&pattern[1..], text) || (!text.is_empty() && glob(pattern, &text[1..])),
        (Some(b'?'), Some(_)) => glob(&pattern[1..], &text[1..]),
        (Some(p), Some(t)) if p == t => glob(&pattern[1..], &text[1..]),
        _ => false,
    }
}

/// `~` and the `%d` (home) and `%h` (host) tokens of ssh config paths.
fn expand(value: &str, home: &Path, host: &str) -> PathBuf {
    let home_str = home.to_string_lossy();
    let value = value.replace("%d", &home_str).replace("%h", host).replace("%%", "%");
    if let Some(rest) = value.strip_prefix("~/").or_else(|| value.strip_prefix("~\\")) {
        home.join(rest)
    } else if value == "~" {
        home.to_path_buf()
    } else {
        PathBuf::from(value)
    }
}

/// ssh's default key files, in the order it tries them (`ssh -G`; the `_sk`
/// ones need a hardware key, which libssh2 can't use). The order matters:
/// with keys of two GitHub accounts, the first that logs in is the account
/// the repository is looked up for.
pub(crate) fn default_identities() -> Vec<PathBuf> {
    let Some(home) = home().filter(|_| available()) else { return Vec::new() };
    ["id_rsa", "id_ecdsa", "id_ed25519"].iter().map(|name| home.join(".ssh").join(name)).collect()
}

/// What `~/.ssh/known_hosts` says about a server's key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Known {
    /// The key is listed for the host.
    Match,
    /// The host is listed with other keys of this type, or the key is revoked.
    Mismatch,
    /// The host (with this key type) isn't listed.
    Unknown,
}

/// Looks `key` (the server's raw public key blob) of `host` up in
/// `~/.ssh/known_hosts`.
pub(crate) fn known_host(host: &str, port: u16, key: &[u8]) -> Known {
    let Some(home) = home().filter(|_| available()) else { return Known::Unknown };
    let mut result = Known::Unknown;
    for name in ["known_hosts", "known_hosts2"] {
        let Ok(text) = std::fs::read_to_string(home.join(".ssh").join(name)) else { continue };
        match check_known_hosts(&text, host, port, key) {
            Known::Match => return Known::Match,
            Known::Mismatch => result = Known::Mismatch,
            Known::Unknown => {}
        }
    }
    result
}

/// [`known_host`] for the text of a known_hosts file.
pub(crate) fn check_known_hosts(text: &str, host: &str, port: u16, key: &[u8]) -> Known {
    let name = if port == 22 { host.to_lowercase() } else { format!("[{}]:{port}", host.to_lowercase()) };
    let key_type = key_type(key);
    let mut result = Known::Unknown;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let mut first = fields.next().unwrap_or_default();
        let marker = first.strip_prefix('@');
        if marker.is_some() {
            first = fields.next().unwrap_or_default();
        }
        let (Some(kind), Some(blob)) = (fields.next(), fields.next()) else { continue };
        if !hosts_field_matches(first, &name) {
            continue;
        }
        let Ok(blob) = STANDARD.decode(blob) else { continue };
        match marker {
            Some("revoked") if blob == key => return Known::Mismatch,
            Some(_) => continue,
            None => {}
        }
        if blob == key {
            return Known::Match;
        }
        if Some(kind) == key_type.as_deref() {
            result = Known::Mismatch;
        }
    }
    result
}

/// The key type named at the start of a public key blob (`ssh-ed25519`…).
fn key_type(key: &[u8]) -> Option<String> {
    let (len, rest) = key.split_first_chunk::<4>()?;
    let len = u32::from_be_bytes(*len) as usize;
    rest.get(..len).and_then(|s| std::str::from_utf8(s).ok()).map(String::from)
}

/// Whether a known_hosts host field (`a,b,[c]:2222`, patterns, or a hashed
/// `|1|salt|hash`) names `name`.
fn hosts_field_matches(field: &str, name: &str) -> bool {
    if let Some(hashed) = field.strip_prefix("|1|") {
        let Some((salt, hash)) = hashed.split_once('|') else { return false };
        let (Ok(salt), Ok(hash)) = (STANDARD.decode(salt), STANDARD.decode(hash)) else { return false };
        let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, &salt);
        return ring::hmac::verify(&key, name.as_bytes(), &hash).is_ok();
    }
    let mut matched = false;
    for pattern in field.split(',') {
        let pattern = pattern.to_lowercase();
        if let Some(negated) = pattern.strip_prefix('!') {
            if glob(negated.as_bytes(), name.as_bytes()) {
                return false;
            }
        } else if glob(pattern.as_bytes(), name.as_bytes()) {
            matched = true;
        }
    }
    matched
}

/// Where an SSH URL connects, after `~/.ssh/config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SshTarget {
    /// The URL to connect with (the original when nothing changed).
    pub url: String,
    pub host: String,
    pub port: u16,
    /// Key files `~/.ssh/config` names for the host.
    pub identity_files: Vec<PathBuf>,
}

/// Applies `~/.ssh/config` (HostName, User, Port, IdentityFile) to an SSH
/// URL. `config` gives the settings for a host name.
pub(crate) fn resolve_ssh_url(url: &str, config: impl Fn(&str) -> SshHost) -> Option<SshTarget> {
    let parts = parse_ssh_url(url)?;
    let cfg = config(&parts.host);
    let host = cfg.hostname.clone().unwrap_or_else(|| parts.host.clone());
    let user = parts.user.clone().or(cfg.user.clone());
    let port = parts.port.or(cfg.port);
    let changed = host != parts.host || user != parts.user || port != parts.port;
    let url = if !changed {
        url.to_string()
    } else {
        let user = user.as_deref().map(|u| format!("{u}@")).unwrap_or_default();
        match port {
            // The short form can't say the port.
            None => format!("{user}{host}:{}", parts.path),
            Some(port) => {
                let path = if parts.path.starts_with('/') {
                    parts.path.clone()
                } else if is_hosting_site(&host) {
                    format!("/{}", parts.path)
                } else {
                    // `host:path` is relative to the home folder on the server.
                    format!("/~/{}", parts.path)
                };
                format!("ssh://{user}{host}:{port}{path}")
            }
        }
    };
    Some(SshTarget { url, host, port: port.unwrap_or(22), identity_files: cfg.identity_files })
}

/// Hosts whose repository paths start at the root (`owner/name.git`).
fn is_hosting_site(host: &str) -> bool {
    let host = host.to_lowercase();
    ["github.com", "gitlab.com", "bitbucket.org"].iter().any(|site| host == *site || host.ends_with(&format!(".{site}")))
}

struct SshUrl {
    user: Option<String>,
    host: String,
    port: Option<u16>,
    path: String,
}

fn parse_ssh_url(url: &str) -> Option<SshUrl> {
    let url = url.trim();
    for scheme in ["ssh://", "git+ssh://", "ssh+git://"] {
        if let Some(rest) = url.strip_prefix(scheme) {
            let (authority, path) = match rest.find('/') {
                Some(i) => rest.split_at(i),
                None => (rest, ""),
            };
            let (user, hostport) = match authority.rsplit_once('@') {
                Some((u, h)) => (Some(u.to_string()), h),
                None => (None, authority),
            };
            let (host, port) = split_port(hostport);
            return Some(SshUrl { user, host, port, path: path.to_string() });
        }
    }
    if !crate::is_ssh_url(url) {
        return None;
    }
    let (authority, path) = url.split_once(':')?;
    let (user, host) = match authority.rsplit_once('@') {
        Some((u, h)) => (Some(u.to_string()), h.to_string()),
        None => (None, authority.to_string()),
    };
    Some(SshUrl { user, host, port: None, path: path.to_string() })
}

fn split_port(hostport: &str) -> (String, Option<u16>) {
    if let Some(rest) = hostport.strip_prefix('[') {
        // [ipv6]:port
        if let Some((host, tail)) = rest.split_once(']') {
            return (host.to_string(), tail.strip_prefix(':').and_then(|p| p.parse().ok()));
        }
    }
    match hostport.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => (host.to_string(), port.parse().ok()),
        _ => (hostport.to_string(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(text: &'static str) -> impl Fn(&str) -> SshHost {
        move |host| {
            let mut out = SshHost::default();
            parse_ssh_config(text, host, Path::new("/home/me"), &mut out, 0);
            out
        }
    }

    #[test]
    fn ssh_config_first_value_wins_and_keys_add_up() {
        let text = "\
# comment
IdentityFile ~/.ssh/global
Host work-github
  HostName github.com
  User git
  IdentityFile ~/.ssh/work
Host *.example.com !secret.example.com
  Port 2222
  User alice
Host *
  User bob
  IdentityFile %d/.ssh/fallback
";
        let get = cfg(text);
        let work = get("work-github");
        assert_eq!(work.hostname.as_deref(), Some("github.com"));
        assert_eq!(work.user.as_deref(), Some("git"));
        assert_eq!(
            work.identity_files,
            vec![
                PathBuf::from("/home/me/.ssh/global"),
                PathBuf::from("/home/me/.ssh/work"),
                PathBuf::from("/home/me/.ssh/fallback")
            ]
        );
        let ex = get("git.example.com");
        assert_eq!((ex.port, ex.user.as_deref()), (Some(2222), Some("alice")));
        let secret = get("secret.example.com");
        assert_eq!((secret.port, secret.user.as_deref()), (None, Some("bob")));
    }

    #[test]
    fn ssh_urls_follow_the_config() {
        let get = cfg("Host work\n HostName github.com\n IdentityFile ~/.ssh/work\nHost box\n HostName 10.0.0.5\n Port 2200\n User me\n");
        let t = resolve_ssh_url("git@work:me/notes.git", &get).unwrap();
        assert_eq!(t.url, "git@github.com:me/notes.git");
        assert_eq!((t.host.as_str(), t.port), ("github.com", 22));
        assert_eq!(t.identity_files, vec![PathBuf::from("/home/me/.ssh/work")]);

        let t = resolve_ssh_url("box:notes.git", &get).unwrap();
        assert_eq!(t.url, "ssh://me@10.0.0.5:2200/~/notes.git");
        let t = resolve_ssh_url("ssh://box/srv/notes.git", &get).unwrap();
        assert_eq!(t.url, "ssh://me@10.0.0.5:2200/srv/notes.git");

        // Nothing configured: the URL stays as it was.
        let t = resolve_ssh_url("git@github.com:me/notes.git", &get).unwrap();
        assert_eq!(t.url, "git@github.com:me/notes.git");
        let t = resolve_ssh_url("ssh://git@gitlab.com:2222/me/n.git", &get).unwrap();
        assert_eq!((t.url.as_str(), t.port), ("ssh://git@gitlab.com:2222/me/n.git", 2222));
        assert!(resolve_ssh_url("https://github.com/me/n.git", &get).is_none());
    }

    fn blob(kind: &str, body: &[u8]) -> Vec<u8> {
        let mut out = (kind.len() as u32).to_be_bytes().to_vec();
        out.extend_from_slice(kind.as_bytes());
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        out.extend_from_slice(body);
        out
    }

    #[test]
    fn known_hosts_plain_hashed_and_ports() {
        let ours = blob("ssh-ed25519", &[1; 32]);
        let theirs = blob("ssh-ed25519", &[2; 32]);
        let rsa = blob("ssh-rsa", &[3; 64]);
        let b64 = |b: &[u8]| STANDARD.encode(b);
        // A hashed entry for git.example.com, as `ssh-keygen -H` writes it.
        let salt = [9u8; 20];
        let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, &salt);
        let hash = ring::hmac::sign(&key, b"git.example.com");
        let text = format!(
            "plain.example.com,other ssh-ed25519 {}\n|1|{}|{} ssh-ed25519 {}\n[port.example.com]:2222 ssh-ed25519 {}\nrsa.example.com ssh-rsa {}\n@revoked bad.example.com ssh-ed25519 {}\n",
            b64(&ours),
            b64(&salt),
            b64(hash.as_ref()),
            b64(&ours),
            b64(&ours),
            b64(&rsa),
            b64(&ours),
        );
        assert_eq!(check_known_hosts(&text, "plain.example.com", 22, &ours), Known::Match);
        assert_eq!(check_known_hosts(&text, "PLAIN.example.com", 22, &theirs), Known::Mismatch);
        assert_eq!(check_known_hosts(&text, "git.example.com", 22, &ours), Known::Match);
        assert_eq!(check_known_hosts(&text, "git.example.com", 22, &theirs), Known::Mismatch);
        assert_eq!(check_known_hosts(&text, "port.example.com", 2222, &ours), Known::Match);
        assert_eq!(check_known_hosts(&text, "port.example.com", 22, &ours), Known::Unknown);
        // Only an RSA key is known: an Ed25519 one is news, not a mismatch.
        assert_eq!(check_known_hosts(&text, "rsa.example.com", 22, &ours), Known::Unknown);
        assert_eq!(check_known_hosts(&text, "bad.example.com", 22, &ours), Known::Mismatch);
        assert_eq!(check_known_hosts(&text, "new.example.com", 22, &ours), Known::Unknown);
    }

    #[test]
    fn userinfo_is_stripped() {
        assert_eq!(strip_userinfo("https://me:tok@github.com/a/b.git"), "https://github.com/a/b.git");
        assert_eq!(strip_userinfo("https://github.com/a/b.git"), "https://github.com/a/b.git");
    }

    /// A credential helper answers through `git credential fill`.
    #[test]
    fn credential_helper_is_asked() {
        let Some(git) = binary::git_binary() else { return };
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("gitconfig");
        let helper = "!f() { test \"$1\" = get && echo username=helper-user && echo password=helper-pass; }; f";
        std::fs::write(&config, format!("[credential]\n\thelper = \"{helper}\"\n")).unwrap();
        let envs = [("GIT_CONFIG_GLOBAL", config.to_str().unwrap()), ("GIT_CONFIG_NOSYSTEM", "1")];
        if cfg!(windows) {
            return; // the helper above is a shell function
        }
        let got = credential_fill_with(&git, "https://example.com/me/notes.git", &envs);
        assert_eq!(got, Some(("helper-user".into(), "helper-pass".into())));

        // No helper: nothing, and no prompt.
        std::fs::write(&config, "").unwrap();
        assert_eq!(credential_fill_with(&git, "https://example.com/me/notes.git", &envs), None);
    }
}
