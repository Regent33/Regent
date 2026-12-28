//! `$REGENT_HOME/.env` file primitives: owner-only writes, hot-apply to the
//! process env, and masked reads (the raw value is never returned).

use regent_kernel::key_lock::{open, renamed};
use std::path::{Path, PathBuf};

#[path = "env_file/credentials.rs"]
mod credentials;
#[path = "env_file/locked.rs"]
mod locked;
#[path = "env_file/publication.rs"]
mod publication;
pub use credentials::reload_credentials_from_dotenv;
#[cfg(test)]
use credentials::{apply_credential_lines, dotenv_moved};
pub(super) use locked::shown;
pub use locked::{KeyFileChange, lock_key_file, locked_for_saving, unlock_key_file};
#[cfg(all(test, windows))]
use publication::parse_whoami_sid;
use publication::write_lines;
#[cfg(test)]
use publication::write_lines_with;

#[path = "env_file/locking.rs"]
mod locking;
use locking::with_env_lock;

/// Insert or replace `KEY=value` in `$REGENT_HOME/.env`, with the same
/// owner-only-permission write as key storage. For non-secret knobs too
/// (the deacon's `voice.set` uses it for REGENT_WHISPER_SIZE).
pub fn upsert_env_var(key: &str, value: &str) -> Result<(), String> {
    validate_env_pair(key, value)?;
    let path = env_path()?;
    with_env_lock(&path, || {
        upsert_env_var_at(&path, key, value)?;
        // Hot-apply while still locked: concurrent threads must leave the
        // process environment matching the last file writer too.
        // SAFETY: same set_var pattern the boot .env merge uses.
        unsafe { std::env::set_var(key, value) };
        regent_kernel::refresh_own_secrets(); // masked from here on
        Ok(())
    })
}

/// Swap the VALUES of two `.env` keys (both must exist) — the multi-key
/// "activate" primitive: the runtime always resolves the base slot first, so
/// swapping slot N into the base makes it the active key while keeping the
/// other stored. Hot-applies both to the process env.
pub fn swap_env_vars(a: &str, b: &str) -> Result<(), String> {
    validate_env_name(a)?;
    validate_env_name(b)?;
    let path = env_path()?;
    with_env_lock(&path, || {
        let (va, vb) = swap_env_vars_at(&path, a, b)?;
        // SAFETY: mirrors upsert_env_var's hot-apply.
        unsafe {
            std::env::set_var(a, &vb);
            std::env::set_var(b, &va);
        }
        regent_kernel::refresh_own_secrets();
        Ok(())
    })
}

/// Remove `KEY=...` from `$REGENT_HOME/.env`. Returns whether a line existed.
pub fn remove_env_var(key: &str) -> Result<bool, String> {
    validate_env_name(key)?;
    let path = env_path()?;
    with_env_lock(&path, || {
        let removed = remove_env_var_at(&path, key)?;
        if removed {
            // SAFETY: mirrors upsert_env_var's hot-apply.
            unsafe { std::env::remove_var(key) };
        }
        Ok(removed)
    })
}

fn upsert_env_var_at(path: &Path, key: &str, value: &str) -> Result<(), String> {
    let mut lines = read_lines(path)?;
    let value = locked::as_kept(&lines, key, value)?;
    // Normalize externally-created duplicates while setting: one key has one
    // active assignment, and a later delete cannot expose a hidden old value.
    lines.retain(|line| !is_key_line(line, key));
    lines.push(format!("{key}={value}"));
    write_lines(path, &lines)
}

fn swap_env_vars_at(path: &Path, a: &str, b: &str) -> Result<(String, String), String> {
    let mut lines = read_lines(path)?;
    let value_of = |key: &str| {
        lines
            .iter()
            .find(|line| is_key_line(line, key))
            .and_then(|line| line.split_once('='))
            .map(|(_, value)| value.to_owned())
    };
    let (va, vb) = match (value_of(a), value_of(b)) {
        (Some(va), Some(vb)) => (va, vb),
        _ => return Err(format!("both {a} and {b} must be set to swap")),
    };
    validate_env_pair(a, &vb)?;
    validate_env_pair(b, &va)?;
    // The lines swap still locked; this process gets the opened values.
    let (plain_a, plain_b) = (open(a, &va)?.into_owned(), open(b, &vb)?.into_owned());
    let (for_a, for_b) = (renamed(b, a, &vb)?, renamed(a, b, &va)?);
    lines.retain(|line| !is_key_line(line, a) && !is_key_line(line, b));
    lines.push(format!("{a}={for_a}"));
    lines.push(format!("{b}={for_b}"));
    write_lines(path, &lines)?;
    Ok((plain_a, plain_b))
}

fn remove_env_var_at(path: &Path, key: &str) -> Result<bool, String> {
    let mut lines = read_lines(path)?;
    let before = lines.len();
    lines.retain(|line| !is_key_line(line, key));
    let removed = lines.len() != before;
    if removed {
        write_lines(path, &lines)?;
    }
    Ok(removed)
}

/// `(is_set, masked_value)` for `key` in `$REGENT_HOME/.env` — the value itself
/// is NEVER returned, only a `****last4` mask, so a UI can show presence without
/// re-leaking the secret.
#[must_use]
pub fn env_var_status(key: &str) -> (bool, Option<String>) {
    let Ok(path) = env_path() else {
        return (false, None);
    };
    // Read-only: an unreadable file reports "not set" rather than failing a
    // status probe. Nothing is written on this path, so there is nothing to lose.
    let lines = read_lines(&path).unwrap_or_default();
    match line_index(&lines, key)
        .and_then(|i| lines[i].split_once('=').map(|(_, v)| v.trim().to_owned()))
    {
        Some(v) if !v.is_empty() => (true, Some(shown(key, &v))),
        _ => (false, None),
    }
}

pub(super) fn env_path() -> Result<PathBuf, String> {
    let home = std::env::var("REGENT_HOME").map_err(|_| "REGENT_HOME is not set".to_owned())?;
    Ok(PathBuf::from(home).join(".env"))
}

/// The `.env` lines, or an error — **never** an empty file standing in for one
/// we could not read.
///
/// A missing file is genuinely empty: that is the first save on a fresh
/// install, and it must succeed. Every OTHER error is fatal to the caller,
/// because the write path is read-modify-publish: swallowing a permission or
/// I/O failure here produced an empty `Vec`, the caller pushed its one new key
/// onto it, and `write_lines` atomically replaced the user's entire credential
/// file with that single line. Silent, total, and indistinguishable from a
/// successful save. `unwrap_or_default()` on a read whose result is about to be
/// written back is the whole bug.
pub(super) fn read_lines(path: &Path) -> Result<Vec<String>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    // Strip a leading UTF-8 BOM (editors / PowerShell often prepend one).
    // Without this the FIRST var is invisible to `line_index` — its line
    // starts with U+FEFF, which `trim_start` does not remove.
    Ok(text
        .strip_prefix('\u{feff}')
        .unwrap_or(&text)
        .lines()
        .map(str::to_owned)
        .collect())
}

fn validate_env_name(key: &str) -> Result<(), String> {
    if key.is_empty()
        || !key.as_bytes()[0].is_ascii_uppercase()
        || !key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err("environment name must be an UPPER_SNAKE identifier".to_owned());
    }
    Ok(())
}

fn validate_env_pair(key: &str, value: &str) -> Result<(), String> {
    validate_env_name(key)?;
    if value.contains(['\n', '\r', '\0']) {
        return Err("environment value must be one line and cannot contain NUL bytes".to_owned());
    }
    Ok(())
}

pub(super) fn line_index(lines: &[String], key: &str) -> Option<usize> {
    lines.iter().position(|line| is_key_line(line, key))
}

/// Does this line assign `key`? Must accept exactly what the LOADER accepts.
///
/// `apply_credential_lines` splits on the first `=` and then trims the name, so
/// `ANTHROPIC_API_KEY =secret` is a live assignment. This predicate required
/// `=` to touch the key, so it did not match that line — and it is what
/// `remove_env_var` and the duplicate-normalising `upsert` use to find lines.
/// The result: removing a key left the spaced copy in place and the deleted
/// credential kept loading on the next boot. A writer that recognises less
/// than its loader does not delete, it hides.
fn is_key_line(line: &str, key: &str) -> bool {
    line.trim_start()
        .strip_prefix(key)
        .is_some_and(|tail| tail.trim_start().starts_with('='))
}

pub(super) fn mask(v: &str) -> String {
    let t = v.trim();
    if t.chars().count() <= 4 {
        "****".into()
    } else {
        let tail: String = t
            .chars()
            .rev()
            .take(4)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("****{tail}")
    }
}

#[cfg(test)]
#[path = "tests/env_file.rs"]
mod tests;
