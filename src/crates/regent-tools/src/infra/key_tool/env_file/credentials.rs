//! Credential reload on the turn boundary; routing owns its derived keys.
use super::{env_path, read_lines};
use std::path::Path;
use std::sync::Mutex;
use std::time::SystemTime;

/// Re-merge credential vars from `$REGENT_HOME/.env` into the running process
/// env, so a key saved AFTER this (possibly long-lived — e.g. the voice
/// server's) process started takes effect on the next read WITHOUT a restart.
/// Called at turn start. Only credentials and exact messaging fields apply (never a
/// runtime knob like REGENT_MODEL), and only when the value actually changed.
/// Returns how many values were updated.
#[must_use]
pub fn reload_credentials_from_dotenv() -> usize {
    // Every turn pays for this, on the async executor thread, and on the
    // overwhelming majority of turns the file has not moved since the last
    // one — so stat it first and skip the read+parse+set_var sweep when it
    // hasn't. Behaviour when it HAS moved is unchanged.
    static LAST_SEEN: Mutex<Option<(SystemTime, u64)>> = Mutex::new(None);
    let changed = match env_path() {
        Ok(path) => {
            let mut last = LAST_SEEN.lock().unwrap_or_else(|e| e.into_inner());
            if dotenv_moved(&path, &mut last) {
                apply_credential_lines(&read_lines(&path).unwrap_or_default())
            } else {
                0
            }
        }
        Err(_) => 0,
    };
    // Re-arm log redaction on the new values. Without this a key added
    // mid-session is live for provider calls but absent from the mask set, so
    // the one window where it is most likely to appear in an error is exactly
    // the window where it would not be masked.
    if changed > 0 {
        let armed = regent_kernel::refresh_own_secrets();
        tracing::debug!(changed, armed, "credentials re-merged; redaction re-armed");
    }
    changed
}

/// Has `.env` changed since `last` saw it? Records the new stamp and says yes;
/// says no when the stamp matches or the file cannot be stat'd (a missing file
/// has nothing to merge, which is what the read path did anyway).
///
/// mtime+len can in principle miss a same-length rewrite inside one filesystem
/// timestamp tick, but the only writer that fast is this process — and every
/// in-process writer (`upsert_env_var`, `swap_env_vars`, `remove_env_var`)
/// already hot-applies to the process env, so it never needed the re-read.
/// What this path exists for is an edit from OUTSIDE the process, which happens
/// on human timescales.
///
/// State comes in by `&mut` rather than off the static, so the logic is
/// testable without racing the process-wide stamp.
pub(super) fn dotenv_moved(path: &Path, last: &mut Option<(SystemTime, u64)>) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let stamp = (
        meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        meta.len(),
    );
    if *last == Some(stamp) {
        return false;
    }
    *last = Some(stamp);
    true
}

/// Pure core of [`reload_credentials_from_dotenv`] (env_path split out so it's
/// testable without racing the global `REGENT_HOME`).
pub(super) fn apply_credential_lines(lines: &[String]) -> usize {
    const CRED_SUFFIXES: [&str; 3] = ["_KEY", "_TOKEN", "_SECRET"];
    // Vars the deacon's vision routing set (it lists them here) stay its own:
    // a stale REGENT_VISION_API_KEY in .env replaced the configured
    // provider's key after any key save, and screen reads ran dry on it.
    let routed = std::env::var("REGENT_VISION_AUTO").unwrap_or_default();
    let mut changed = 0;
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        // Credentials only, and a plain identifier — never let a malformed
        // `.env` line reach set_var (which panics on '=' or NUL in the key).
        let credential_name = numbered_credential_base(key);
        if value.is_empty()
            || value.contains('\0')
            || !key
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            || key.is_empty()
            || !(CRED_SUFFIXES.iter().any(|s| credential_name.ends_with(s)) || gateway_field(key))
            || routed.split(',').any(|owned| owned == key)
        {
            continue;
        }
        let held = std::env::var(key).ok();
        let value = match regent_kernel::key_lock::open(key, value) {
            Ok(value) => value,
            Err(why) => {
                tracing::warn!("{why}");
                // Never leave locked text where a key is read from.
                if held.is_some_and(|held| regent_kernel::key_lock::is_locked(&held)) {
                    // SAFETY: as below.
                    unsafe { std::env::remove_var(key) };
                }
                continue;
            }
        };
        if held.as_deref() != Some(value.as_ref()) {
            // SAFETY: same hot-apply pattern as upsert_env_var; the key is
            // validated as a plain identifier above, so set_var cannot panic.
            unsafe { std::env::set_var(key, value.as_ref()) };
            changed += 1;
        }
    }
    changed
}

fn numbered_credential_base(name: &str) -> &str {
    let Some((base, slot)) = name.rsplit_once('_') else {
        return name;
    };
    if super::super::catalog::canonical_slot(slot).is_some() {
        base
    } else {
        name
    }
}

/// The webhook registry reads these exact fields as well as ordinary keys,
/// secrets and tokens. A UI group or vendor prefix is not permission to load
/// arbitrary runtime options, numbered endpoints or authorization policy.
fn gateway_field(key: &str) -> bool {
    matches!(
        key,
        "WHATSAPP_PHONE_NUMBER_ID"
            | "MATTERMOST_URL"
            | "TWILIO_ACCOUNT_SID"
            | "TWILIO_FROM_NUMBER"
            | "TWILIO_VOICE_GREETING"
            | "WECOM_AGENT_ID"
            | "MAILGUN_DOMAIN"
            | "MAILGUN_FROM"
            | "JIRA_EMAIL"
            | "JIRA_BASE_URL"
            | "AZURE_DEVOPS_ORG_URL"
            | "AZURE_DEVOPS_BASIC_USER"
            | "AZURE_DEVOPS_PAT"
            | "AZURE_DEVOPS_BASIC_PASS"
            | "GCHAT_AUDIENCE"
    )
}
