//! What git sync tells the user, in their language.

use l10n::{t, tf};

/// What went wrong, as one sentence.
pub fn error_text(error: &gitsync::Error) -> String {
    match error {
        gitsync::Error::Auth => t("git.error.auth").to_string(),
        gitsync::Error::Network(_) => t("git.error.network").to_string(),
        gitsync::Error::NotFound => t("git.error.repo_not_found").to_string(),
        gitsync::Error::HostKey(host) => tf("git.error.host_key", &[("host", host)]),
        gitsync::Error::InProgress => t("git.error.in_progress").to_string(),
        gitsync::Error::Lfs => t("git.error.lfs").to_string(),
        other => tf("status.failed", &[("error", other)]),
    }
}

/// What a sync did.
pub fn outcome_text(outcome: &gitsync::Outcome) -> String {
    if outcome.pulled == 0 && outcome.pushed == 0 && outcome.conflicts.is_empty() {
        if outcome.committed > 0 {
            // Nothing was sent: there is no remote.
            return t("git.done.committed").to_string();
        }
        return t("git.done.up_to_date").to_string();
    }
    let mut text = tf("git.done.synced", &[("sent", &outcome.pushed), ("received", &outcome.pulled)]);
    if !outcome.conflicts.is_empty() {
        text.push_str(". ");
        text.push_str(&tf("git.done.conflicts", &[("count", &outcome.conflicts.len())]));
    }
    text
}

/// How far a clone has come.
pub fn progress_text(progress: gitsync::Progress) -> String {
    match progress {
        gitsync::Progress::Receiving { objects, total, .. } if total > 0 => {
            tf("git.receiving", &[("percent", &(objects * 100 / total))])
        }
        gitsync::Progress::CheckingOut { files, total } if total > 0 => {
            tf("git.checking_out", &[("percent", &(files * 100 / total))])
        }
        _ => t("git.connecting").to_string(),
    }
}
