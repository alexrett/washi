//! Talking to the remote: credentials, fetching one branch, pushing one
//! branch, and the transfer half of a clone.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::sync::Once;

use git2::cert::CertHostkey;
use git2::{
    AutotagOption, CertificateCheckStatus, Cred, CredentialType, Direction, ErrorCode, FetchOptions, Oid,
    PushOptions, Remote, RemoteCallbacks, Repository,
};

use crate::error::classify;
use crate::{Credentials, Error, Progress};

/// libgit2-wide settings, applied once per process: give up on servers that
/// don't connect or answer instead of hanging a background thread forever.
pub(crate) fn init() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        // SAFETY: called once, before any other libgit2 use on this path
        // (the options are process-global and not synchronized).
        let _ = git2::opts::set_server_connect_timeout_in_milliseconds(30_000);
        let _ = git2::opts::set_server_timeout_in_milliseconds(120_000);
    });
}

/// Supplies [`Credentials`] to libgit2 and remembers whether they were
/// rejected.
///
/// libgit2 calls the credentials callback again every time the server
/// answers 401, forever if the callback keeps returning the same (wrong)
/// credentials. Each set of callbacks made by [`Auth::callbacks`] answers
/// once; the second call means the server refused them, so it fails the
/// operation and marks it as an authentication failure.
///
/// It also checks SSH servers' host keys (see `ssh::host_key_ok`) and
/// remembers a host whose key didn't match.
pub(crate) struct Auth<'a> {
    creds: &'a Credentials,
    rejected: Cell<bool>,
    wrong_host: RefCell<Option<String>>,
}

impl<'a> Auth<'a> {
    pub(crate) fn new(creds: &'a Credentials) -> Self {
        Auth { creds, rejected: Cell::new(false), wrong_host: RefCell::new(None) }
    }

    /// Callbacks for one connection.
    pub(crate) fn callbacks<'cb>(&'cb self) -> RemoteCallbacks<'cb> {
        let mut cb = RemoteCallbacks::new();
        let asked = Cell::new(false);
        cb.credentials(move |_url, user_from_url, allowed| {
            let fail = |msg: &str| {
                self.rejected.set(true);
                Err(git2::Error::from_str(msg))
            };
            let from_url = user_from_url.filter(|u| !u.is_empty());
            // SSH: first the user name when the URL has none, then the key.
            if allowed.contains(CredentialType::USERNAME) {
                return Cred::username(from_url.unwrap_or("git"));
            }
            if allowed.contains(CredentialType::SSH_MEMORY) || allowed.contains(CredentialType::SSH_KEY) {
                let Some(key) = &self.creds.ssh else {
                    return fail("the remote needs an SSH key");
                };
                if asked.replace(true) {
                    return fail("the remote rejected the SSH key");
                }
                let passphrase = Some(key.passphrase.as_str()).filter(|p| !p.is_empty());
                // libssh2 derives the public key from the private one.
                return Cred::ssh_key_from_memory(from_url.unwrap_or("git"), None, &key.private_key, passphrase);
            }
            if asked.replace(true) {
                return fail("the remote rejected the credentials");
            }
            if !allowed.contains(CredentialType::USER_PASS_PLAINTEXT) {
                return Err(git2::Error::from_str(
                    "the remote asks for a kind of authentication other than username and token",
                ));
            }
            let Credentials { username, token, .. } = self.creds;
            if username.is_empty() && token.is_empty() {
                return fail("the remote needs a username and access token");
            }
            // Hosts ignore the user name for personal access tokens but
            // libgit2 needs one.
            let user = Some(username.as_str()).filter(|u| !u.is_empty()).or(from_url).unwrap_or("git");
            Cred::userpass_plaintext(user, token)
        });
        cb.certificate_check(move |cert, host| {
            let Some(hostkey) = cert.as_hostkey() else {
                // TLS: libgit2 checks it against the system's trust store.
                return Ok(CertificateCheckStatus::CertificatePassthrough);
            };
            if self.host_ok(&hostkey, host) {
                Ok(CertificateCheckStatus::CertificateOk)
            } else {
                *self.wrong_host.borrow_mut() = Some(host.to_string());
                Err(git2::Error::from_str("the server's SSH key isn't the one expected"))
            }
        });
        cb
    }

    fn host_ok(&self, hostkey: &CertHostkey<'_>, host: &str) -> bool {
        match hostkey.hash_sha256() {
            Some(sha256) => crate::ssh::host_key_ok(host, sha256, self.creds.known_hosts.as_deref().map(Path::new)),
            // libssh2 always offers SHA-256; without it there's nothing to check.
            None => false,
        }
    }

    pub(crate) fn error(&self, e: &git2::Error, url: &str) -> Error {
        if let Some(host) = self.wrong_host.borrow().clone() {
            return Error::HostKey(host);
        }
        classify(e, self.rejected.get(), url)
    }
}

/// The remote to sync with: `origin`, or the only remote there is.
pub(crate) fn default_remote(repo: &Repository) -> Option<String> {
    let names = repo.remotes().ok()?;
    let names: Vec<&str> = names.iter().flatten().flatten().collect();
    if names.contains(&"origin") {
        return Some("origin".into());
    }
    match names.as_slice() {
        [only] => Some(only.to_string()),
        _ => None,
    }
}

/// Fetches `refs/heads/<branch>` from `remote` into
/// `refs/remotes/<remote>/<branch>` and returns its commit, or `None` (and
/// deletes a stale tracking ref) when the remote has no such branch, e.g.
/// because it is empty.
pub(crate) fn fetch_branch(
    repo: &Repository,
    remote_name: &str,
    branch: &str,
    auth: &Auth<'_>,
) -> Result<Option<Oid>, Error> {
    let mut remote = repo.find_remote(remote_name)?;
    let url = remote.url().unwrap_or_default().to_string();
    let net = |e: git2::Error| auth.error(&e, &url);
    let mut conn = remote.connect_auth(Direction::Fetch, Some(auth.callbacks()), None).map_err(net)?;
    let wanted = format!("refs/heads/{branch}");
    let oid = conn.list().map_err(net)?.iter().find(|h| h.name() == wanted).map(|h| h.oid());
    let tracking = format!("refs/remotes/{remote_name}/{branch}");
    let Some(oid) = oid else {
        if let Ok(mut stale) = repo.find_reference(&tracking) {
            stale.delete()?;
        }
        return Ok(None);
    };
    if !repo.odb()?.exists(oid) {
        let mut opts = FetchOptions::new();
        opts.remote_callbacks(auth.callbacks()).download_tags(AutotagOption::None);
        conn.remote()
            .download(&[format!("+{wanted}:{tracking}")], Some(&mut opts))
            .map_err(net)?;
    }
    drop(conn);
    repo.reference(&tracking, oid, true, "sync: fetch")?;
    Ok(Some(oid))
}

/// How a push ended when it didn't fail outright.
pub(crate) enum Pushed {
    Done,
    /// The remote branch moved since we fetched (non-fast-forward).
    Rejected,
}

/// Pushes `refs/heads/<branch>` to the same name on `remote`.
pub(crate) fn push_branch(
    repo: &Repository,
    remote_name: &str,
    branch: &str,
    auth: &Auth<'_>,
) -> Result<Pushed, Error> {
    let mut remote = repo.find_remote(remote_name)?;
    let refused: RefCell<Option<String>> = RefCell::new(None);
    let mut cb = auth.callbacks();
    cb.push_update_reference(|_name, status| {
        if let Some(status) = status {
            *refused.borrow_mut() = Some(status.to_string());
        }
        Ok(())
    });
    let mut opts = PushOptions::new();
    opts.remote_callbacks(cb);
    let spec = format!("refs/heads/{branch}:refs/heads/{branch}");
    match push(&mut remote, &spec, &mut opts) {
        Ok(()) => {}
        // libgit2 checks fast-forward itself before sending anything.
        Err(e) if e.code() == ErrorCode::NotFastForward => return Ok(Pushed::Rejected),
        Err(e) => return Err(auth.error(&e, remote.url().unwrap_or_default())),
    }
    drop(opts);
    match refused.into_inner() {
        None => Ok(Pushed::Done),
        Some(status) => {
            let lower = status.to_lowercase();
            if ["fast-forward", "fast forward", "fetch first", "stale info"].iter().any(|n| lower.contains(n)) {
                Ok(Pushed::Rejected)
            } else {
                Err(Error::other(format!("The remote refused the push: {status}.")))
            }
        }
    }
}

fn push(remote: &mut Remote<'_>, spec: &str, opts: &mut PushOptions<'_>) -> Result<(), git2::Error> {
    #[cfg(test)]
    crate::tests::before_push();
    remote.push(&[spec], Some(opts))
}

/// What the remote has, as found by [`fetch_all`].
pub(crate) struct RemoteHeads {
    /// Branch names and commits.
    pub(crate) branches: Vec<(String, Oid)>,
    /// The branch the remote's HEAD points to, when it says.
    pub(crate) default: Option<String>,
}

/// Fetches every branch of `remote` into `refs/remotes/<remote>/*`,
/// reporting transfer progress.
pub(crate) fn fetch_all(
    repo: &Repository,
    remote_name: &str,
    auth: &Auth<'_>,
    progress: &RefCell<&mut dyn FnMut(Progress)>,
) -> Result<RemoteHeads, Error> {
    let mut remote = repo.find_remote(remote_name)?;
    let url = remote.url().unwrap_or_default().to_string();
    let net = |e: git2::Error| auth.error(&e, &url);
    let mut conn = remote.connect_auth(Direction::Fetch, Some(auth.callbacks()), None).map_err(net)?;
    let branches: Vec<(String, Oid)> = conn
        .list()
        .map_err(net)?
        .iter()
        .filter_map(|h| Some((h.name().strip_prefix("refs/heads/")?.to_string(), h.oid())))
        .collect();
    let default = conn
        .default_branch()
        .ok()
        .and_then(|b| b.as_str().ok().and_then(|s| s.strip_prefix("refs/heads/")).map(String::from));
    if !branches.is_empty() {
        let mut cb = auth.callbacks();
        cb.transfer_progress(|p| {
            let event = if p.received_objects() < p.total_objects() {
                Progress::Receiving {
                    objects: p.received_objects(),
                    total: p.total_objects(),
                    bytes: p.received_bytes(),
                }
            } else {
                Progress::Resolving { deltas: p.indexed_deltas(), total: p.total_deltas() }
            };
            (progress.borrow_mut())(event);
            true
        });
        let mut opts = FetchOptions::new();
        opts.remote_callbacks(cb).download_tags(AutotagOption::None);
        let spec = format!("+refs/heads/*:refs/remotes/{remote_name}/*");
        conn.remote().download(&[spec], Some(&mut opts)).map_err(net)?;
    }
    drop(conn);
    for (name, oid) in &branches {
        repo.reference(&format!("refs/remotes/{remote_name}/{name}"), *oid, true, "clone")?;
    }
    if let Some(default) = &default {
        let _ = repo.reference_symbolic(
            &format!("refs/remotes/{remote_name}/HEAD"),
            &format!("refs/remotes/{remote_name}/{default}"),
            true,
            "clone",
        );
    }
    Ok(RemoteHeads { branches, default })
}
