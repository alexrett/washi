//! SSH keys and host keys.
//!
//! Keys are made here (Ed25519, in OpenSSH's own file format, which libssh2
//! reads from memory) or pasted in by the user. Servers are checked against
//! the published keys of GitHub, GitLab and Bitbucket; any other server is
//! trusted on first contact and remembered in a `known_hosts`-like file.

use std::fs;
use std::io::Write as _;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{Ed25519KeyPair, KeyPair as _};

/// An SSH key pair. `passphrase` is empty for keys without one (the keys
/// made by [`generate_ssh_key`]).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SshKey {
    /// The private key file's text (`-----BEGIN OPENSSH PRIVATE KEY-----`, or
    /// an older PEM key).
    pub private_key: String,
    /// The one-line public key (`ssh-ed25519 AAAA… comment`), for adding to
    /// the server; empty when it can't be read from the private key.
    pub public_key: String,
    pub passphrase: String,
}

impl std::fmt::Debug for SshKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SshKey").field("public_key", &self.public_key).finish_non_exhaustive()
    }
}

/// A new Ed25519 key with `comment` (shown next to the public key).
pub fn generate_ssh_key(comment: &str) -> SshKey {
    let rng = SystemRandom::new();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).expect("the system's random source");
    let pkcs8 = pkcs8.as_ref();
    let pair = Ed25519KeyPair::from_pkcs8(pkcs8).expect("a key ring just made");
    // ring writes PKCS#8 v2 with a fixed layout: a sequence header, this
    // prefix (version, Ed25519, an octet string of 32 bytes), the 32-byte seed
    // (the private key proper), then the public key.
    const PREFIX: [u8; 14] = [0x02, 0x01, 0x01, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];
    assert_eq!(pkcs8[2..16], PREFIX, "ring's PKCS#8 layout changed");
    let seed = &pkcs8[16..48];
    let public = pair.public_key().as_ref();

    let mut blob = Vec::new();
    put_str(&mut blob, b"ssh-ed25519");
    put_str(&mut blob, public);

    let mut check = [0u8; 4];
    rng.fill(&mut check).expect("the system's random source");
    let mut secret = Vec::new();
    secret.extend_from_slice(&check);
    secret.extend_from_slice(&check);
    put_str(&mut secret, b"ssh-ed25519");
    put_str(&mut secret, public);
    let mut both = seed.to_vec();
    both.extend_from_slice(public);
    put_str(&mut secret, &both);
    put_str(&mut secret, comment.as_bytes());
    let mut pad = 1u8;
    while secret.len() % 8 != 0 {
        secret.push(pad);
        pad += 1;
    }

    let mut file = b"openssh-key-v1\0".to_vec();
    put_str(&mut file, b"none");
    put_str(&mut file, b"none");
    put_str(&mut file, b"");
    file.extend_from_slice(&1u32.to_be_bytes());
    put_str(&mut file, &blob);
    put_str(&mut file, &secret);

    let body = STANDARD.encode(&file);
    let mut private_key = String::from("-----BEGIN OPENSSH PRIVATE KEY-----\n");
    for line in body.as_bytes().chunks(70) {
        private_key.push_str(std::str::from_utf8(line).expect("base64"));
        private_key.push('\n');
    }
    private_key.push_str("-----END OPENSSH PRIVATE KEY-----\n");
    let public_key = format!("ssh-ed25519 {} {comment}", STANDARD.encode(&blob)).trim_end().to_string();
    SshKey { private_key, public_key, passphrase: String::new() }
}

/// The one-line public key stored in an OpenSSH private key file (it is kept
/// there unencrypted, also for keys with a passphrase). `None` for other
/// formats.
pub fn ssh_public_key(private_key: &str) -> Option<String> {
    let file = openssh_file(private_key)?;
    let mut r = Reader(&file);
    r.str()?; // cipher
    r.str()?; // kdf
    r.str()?; // kdf options
    if r.u32()? < 1 {
        return None;
    }
    let blob = r.str()?;
    let kind = std::str::from_utf8(Reader(blob).str()?).ok()?;
    Some(format!("{kind} {}", STANDARD.encode(blob)))
}

/// Whether the private key needs a passphrase.
pub fn ssh_key_is_encrypted(private_key: &str) -> bool {
    if let Some(file) = openssh_file(private_key) {
        let mut r = Reader(&file);
        return r.str().is_some_and(|cipher| cipher != b"none");
    }
    private_key.contains("ENCRYPTED")
}

/// Whether `text` looks like a private key file.
pub fn looks_like_private_key(text: &str) -> bool {
    let text = text.trim();
    text.starts_with("-----BEGIN ") && text.contains("PRIVATE KEY-----")
}

/// Whether `url` is an SSH address: `ssh://…` or the short `user@host:path`.
pub fn is_ssh_url(url: &str) -> bool {
    let url = url.trim();
    if url.starts_with("ssh://") || url.starts_with("git+ssh://") || url.starts_with("ssh+git://") {
        return true;
    }
    if url.contains("://") {
        return false;
    }
    // `host:path` with no slash before the colon (else it's a local path),
    // and not a Windows drive (`C:\notes`, `C:/notes`).
    match url.split_once(':') {
        Some((host, path)) => {
            let drive = host.len() == 1 && host.as_bytes()[0].is_ascii_alphabetic() && path.starts_with(['\\', '/']);
            !host.is_empty() && !host.contains(['/', '\\']) && !path.is_empty() && !drive
        }
        None => false,
    }
}

/// The binary content of an `OPENSSH PRIVATE KEY` file, after its magic.
fn openssh_file(private_key: &str) -> Option<Vec<u8>> {
    let text = private_key.trim();
    let body = text.strip_prefix("-----BEGIN OPENSSH PRIVATE KEY-----")?;
    let body = body.split("-----END OPENSSH PRIVATE KEY-----").next()?;
    let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let file = STANDARD.decode(body).ok()?;
    file.strip_prefix(b"openssh-key-v1\0").map(<[u8]>::to_vec)
}

fn put_str(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(&(s.len() as u32).to_be_bytes());
    out.extend_from_slice(s);
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn u32(&mut self) -> Option<u32> {
        let (head, rest) = self.0.split_first_chunk::<4>()?;
        self.0 = rest;
        Some(u32::from_be_bytes(*head))
    }

    fn str(&mut self) -> Option<&'a [u8]> {
        let len = self.u32()? as usize;
        if self.0.len() < len {
            return None;
        }
        let (s, rest) = self.0.split_at(len);
        self.0 = rest;
        Some(s)
    }
}

/// The SHA-256 fingerprints (as `ssh-keygen -l` prints them, without
/// `SHA256:`) of the hosts everyone uses, from their documentation.
const PINNED: &[(&str, &[&str])] = &[
    (
        "github.com",
        &[
            "+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU",
            "uNiVztksCsDhcc0u9e8BujQXVUpKZIDTMczCvj3tD2s",
            "p2QAMXNIC1TJYWeIOttrVc98/R1BUFWu3/LiyKgUfQM",
        ],
    ),
    // GitHub over port 443 (`Host github.com / HostName ssh.github.com`),
    // with the same keys.
    (
        "ssh.github.com",
        &[
            "+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU",
            "uNiVztksCsDhcc0u9e8BujQXVUpKZIDTMczCvj3tD2s",
            "p2QAMXNIC1TJYWeIOttrVc98/R1BUFWu3/LiyKgUfQM",
        ],
    ),
    (
        "gitlab.com",
        &[
            "eUXGGm1YGsMAS7vkcx6JOJdOGHPem5gQp4taiCfCLB8",
            "ROQFvPThGrW4RuWLoL9tq9I9zJ42fK4XywyRtbOz/EQ",
            "HbW3g8zUjNSksFbqTiUWPWg2Bq1x8xdGUrliXFzSnUw",
        ],
    ),
    (
        "bitbucket.org",
        &[
            "ybgmFkzwOSotHTHLJgHO0QN8L0xErw6vd0VhFA9m3SM",
            "46OSHA1Rmj8E8ERTC6xkNcmGOw9oFxYr0WF6zWW8l1E",
            "FC73VB6C4OQLSCrjEayhMp9UMxS97caD/Yyi2bhW/J0",
        ],
    ),
];

/// Whether `host` is checked against published keys.
pub(crate) fn is_pinned(host: &str) -> bool {
    let host = host.trim().to_lowercase();
    PINNED.iter().any(|(h, _)| *h == host)
}

/// Checks the key `host` presented (its SHA-256) and returns `false` when
/// it isn't the one expected: not a published key of a known host, or not
/// the key this host showed before. A host seen for the first time is
/// added to `known_hosts`, when given.
pub(crate) fn host_key_ok(host: &str, sha256: &[u8; 32], known_hosts: Option<&Path>) -> bool {
    let host = host.trim().to_lowercase();
    let print = STANDARD_NO_PAD.encode(sha256);
    if let Some((_, prints)) = PINNED.iter().find(|(h, _)| *h == host) {
        return prints.contains(&print.as_str());
    }
    let Some(path) = known_hosts else { return true };
    let known = fs::read_to_string(path).unwrap_or_default();
    let seen: Vec<&str> = known
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(h, _)| *h == host)
        .map(|(_, p)| p.trim())
        .collect();
    if !seen.is_empty() {
        return seen.contains(&print.as_str());
    }
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{host} {print}");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_key_reads_back() {
        let key = generate_ssh_key("washi@iphone");
        assert!(key.private_key.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----\n"));
        assert!(key.public_key.starts_with("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI"));
        assert!(key.public_key.ends_with(" washi@iphone"));
        assert!(looks_like_private_key(&key.private_key));
        assert!(!ssh_key_is_encrypted(&key.private_key));
        let public = ssh_public_key(&key.private_key).unwrap();
        assert_eq!(format!("{public} washi@iphone"), key.public_key);
        assert_ne!(generate_ssh_key("").private_key, key.private_key);
    }

    /// `ssh-keygen` (when there is one) accepts the key and derives the same
    /// public key.
    #[test]
    fn ssh_keygen_reads_generated_key() {
        if std::process::Command::new("ssh-keygen").arg("-?").output().is_err() {
            return;
        }
        let key = generate_ssh_key("test");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("id");
        fs::write(&path, &key.private_key).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        }
        let out = std::process::Command::new("ssh-keygen").args(["-y", "-f"]).arg(&path).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let derived = String::from_utf8(out.stdout).unwrap();
        assert_eq!(derived.split_whitespace().take(2).collect::<Vec<_>>(), key.public_key.split_whitespace().take(2).collect::<Vec<_>>());
    }

    #[test]
    fn ssh_urls() {
        assert!(is_ssh_url("git@github.com:me/notes.git"));
        assert!(is_ssh_url("ssh://git@example.com:2222/notes.git"));
        assert!(!is_ssh_url("https://github.com/me/notes.git"));
        assert!(!is_ssh_url("/tmp/notes"));
        assert!(!is_ssh_url("file:///tmp/notes"));
        assert!(!is_ssh_url("./a:b"));
        assert!(!is_ssh_url("C:\\Users\\me\\notes"));
        assert!(!is_ssh_url("C:/Users/me/notes"));
        assert!(is_ssh_url("box:notes.git"));
    }

    #[test]
    fn pinned_and_remembered_hosts() {
        let github = STANDARD_NO_PAD.decode("+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU").unwrap();
        let github: [u8; 32] = github.try_into().unwrap();
        let other = [7u8; 32];
        assert!(host_key_ok("github.com", &github, None));
        assert!(!host_key_ok("github.com", &other, None));

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("hosts");
        assert!(host_key_ok("git.example.com", &other, Some(&file)));
        assert!(host_key_ok("git.example.com", &other, Some(&file)));
        assert!(!host_key_ok("git.example.com", &github, Some(&file)));
        assert!(host_key_ok("another.example.com", &github, Some(&file)));
    }
}
