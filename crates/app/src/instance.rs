//! One running app per data folder. Files opened from Finder or dropped on
//! the Dock icon arrive through `application:openURLs:` (macOS already
//! routes them to the running app). A second launch from a terminal or a
//! script would fight the first over the session, so it hands its paths to
//! the running app and exits: over a Unix socket, or on Windows (where the
//! Explorer starts a new process for every file opened) over a loopback TCP
//! port whose number and secret sit in a file only this user can read.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

use futures::channel::mpsc::UnboundedSender;

#[cfg(unix)]
use std::os::unix::net::{UnixListener as Listener, UnixStream as Stream};
#[cfg(not(unix))]
use std::net::{TcpListener as Listener, TcpStream as Stream};

/// Files (or folders) to open; an empty batch just brings the app forward.
pub type Batch = Vec<PathBuf>;

/// The socket (Unix) or port file (Windows) of the app that owns
/// `data_dir`. Kept in the temp folder: socket paths are limited to ~100
/// bytes.
fn socket_path(data_dir: &Path) -> PathBuf {
    // FNV-1a: stable across builds, unlike std's hasher.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in data_dir.as_os_str().as_encoded_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    let ext = if cfg!(unix) { "sock" } else { "port" };
    std::env::temp_dir().join(format!("{}-{hash:016x}.{ext}", crate::APP_ID))
}

/// The running app: its listener, and on Windows the secret a later launch
/// must send first.
pub struct Server {
    listener: Listener,
    secret: String,
}

pub enum Claim {
    /// This is the running app; the listener (if it could be made) takes
    /// later launches.
    Primary(Option<Server>),
    /// The paths went to the app already running; exit.
    HandedOver,
}

#[cfg(unix)]
fn connect(socket: &Path) -> Option<(Stream, String)> {
    Some((Stream::connect(socket).ok()?, String::new()))
}

#[cfg(unix)]
fn bind(socket: &Path) -> std::io::Result<Server> {
    // Nobody answers: a socket left behind by a crash.
    let _ = std::fs::remove_file(socket);
    Ok(Server { listener: Listener::bind(socket)?, secret: String::new() })
}

/// `<port> <secret>` from the port file.
#[cfg(not(unix))]
fn connect(file: &Path) -> Option<(Stream, String)> {
    let text = std::fs::read_to_string(file).ok()?;
    let (port, secret) = text.trim().split_once(' ')?;
    let port: u16 = port.parse().ok()?;
    let stream = Stream::connect_timeout(&([127, 0, 0, 1], port).into(), std::time::Duration::from_millis(500)).ok()?;
    Some((stream, secret.to_string()))
}

#[cfg(not(unix))]
fn bind(file: &Path) -> std::io::Result<Server> {
    use std::hash::{BuildHasher as _, Hasher as _};
    let listener = Listener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    // Two random 64-bit values from std's per-process random hash keys.
    let random = || {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
        hasher.finish()
    };
    let secret = format!("{:016x}{:016x}", random(), random());
    note_core::fsio::write_atomic(file, format!("{port} {secret}").as_bytes())?;
    Ok(Server { listener, secret })
}

/// Become the running app, or hand `paths` to the one already running.
pub fn claim(data_dir: &Path, paths: &[PathBuf]) -> Claim {
    let socket = socket_path(data_dir);
    if let Some((mut stream, secret)) = connect(&socket) {
        let mut message: Vec<String> = Vec::new();
        if !secret.is_empty() {
            message.push(secret);
        }
        message.extend(paths.iter().map(|p| p.to_string_lossy().into_owned()));
        if stream.write_all(message.join("\n").as_bytes()).is_ok() {
            return Claim::HandedOver;
        }
    }
    match bind(&socket) {
        Ok(server) => Claim::Primary(Some(server)),
        Err(e) => {
            // Still run; only the hand-over is lost.
            eprintln!("washi: cannot listen on {}: {e}", socket.display());
            Claim::Primary(None)
        }
    }
}

/// Serve later launches: each connection is one batch.
pub fn listen(server: Server, tx: UnboundedSender<Batch>) {
    std::thread::Builder::new()
        .name("instance".into())
        .spawn(move || {
            for stream in server.listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut message = String::new();
                if stream.read_to_string(&mut message).is_err() {
                    continue;
                }
                let mut lines = message.lines();
                // A connection without the secret isn't a Washi launch.
                if !server.secret.is_empty() && lines.next() != Some(server.secret.as_str()) {
                    continue;
                }
                let batch = lines.filter(|l| !l.is_empty()).map(PathBuf::from).collect();
                if tx.unbounded_send(batch).is_err() {
                    break;
                }
            }
        })
        .expect("instance thread");
}

/// Paths from `file://` URLs (Finder, the Dock).
pub fn paths_from_urls(urls: &[String]) -> Batch {
    urls.iter()
        .filter_map(|url| {
            let rest = url.strip_prefix("file://")?;
            let rest = rest.strip_prefix("localhost").unwrap_or(rest);
            Some(PathBuf::from(note_core::paths::percent_decode(rest)))
        })
        .collect()
}

/// Command-line arguments as absolute paths (the running app has its own
/// working folder). Skips the `-psn_…` argument old macOS versions add.
pub fn paths_from_args() -> Batch {
    paths_in(std::env::args_os().skip(1).map(PathBuf::from))
}

/// Paths among launch arguments. macOS options come as `-Key value`
/// (`open --args -AppleLanguages '(de)'`) and `-psn_…`: skipped with
/// their values. `--` ends options.
fn paths_in(args: impl IntoIterator<Item = PathBuf>) -> Batch {
    let mut out = Vec::new();
    let mut args = args.into_iter();
    let mut options = true;
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy();
        if options && text == "--" {
            options = false;
        } else if options && text.starts_with("-psn_") {
        } else if options && text.starts_with('-') && text.len() > 1 {
            // `-Key value`: a defaults key starts with a capital letter.
            if text[1..].starts_with(|c: char| c.is_ascii_uppercase()) {
                args.next();
            }
        } else {
            out.push(std::path::absolute(&arg).unwrap_or(arg));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{paths_from_urls, paths_in};
    use std::path::PathBuf;

    #[test]
    fn options_are_not_paths() {
        let args = ["-AppleLanguages", "(de)", "-psn_0_123", "/a.md", "--", "-odd.md"].map(PathBuf::from);
        let absolute = |p: &str| std::path::absolute(p).unwrap();
        assert_eq!(paths_in(args), vec![absolute("/a.md"), absolute("-odd.md")]);
    }

    #[test]
    fn file_urls_become_paths() {
        let urls = vec![
            "file:///Users/me/My%20Notes/%D0%B7%D0%B0%D0%BC%D0%B5%D1%82%D0%BA%D0%B0.md".to_string(),
            "file://localhost/tmp/a.md".to_string(),
            "https://example.com/x.md".to_string(),
        ];
        assert_eq!(
            paths_from_urls(&urls),
            vec![PathBuf::from("/Users/me/My Notes/заметка.md"), PathBuf::from("/tmp/a.md")]
        );
    }
}
