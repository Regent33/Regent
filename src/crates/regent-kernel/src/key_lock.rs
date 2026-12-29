//! Locking the values of `$REGENT_HOME/.env`: on Windows with its own per-user
//! protection (DPAPI, `enc:v1:<base64>`), on macOS and Linux with a master key
//! in the system's key store (`enc:k1:<base64>`, `master.rs`). Anything else is
//! a plain value and passes through [`open`] unchanged, so every reader calls
//! it and none of them needs to know whether the owner locked the file.
//!
//! What this stops: someone who copies the file, a backup or a synced folder.
//! What it does not stop: a program already running as the same user, which can
//! ask the system for the same thing Regent does.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

#[cfg(windows)]
mod dpapi;
#[cfg(any(test, not(windows)))]
mod master;
#[cfg(not(windows))]
mod system;

/// What a value locked by Windows starts with, and one locked with the master
/// key of macOS or Linux. Each system knows the other's, so a file that moved
/// says "enter it again". The CLI knows both too (`keyLock.ts`).
pub const LOCKED: &str = "enc:v1:";
const STORED: &str = "enc:k1:";

/// Whether `value` is locked. Quotes around it don't count: `.env` values may
/// carry them, and some readers have taken them off already.
#[must_use]
pub fn is_locked(value: &str) -> bool {
    bare(value).starts_with(LOCKED) || needs_master_key(value)
}

/// Whether only the master key of macOS or Linux opens `value`.
#[must_use]
pub fn needs_master_key(value: &str) -> bool {
    bare(value).starts_with(STORED)
}

fn bare(value: &str) -> &str {
    value.trim().trim_matches('"')
}

/// Whether `name` is one of Regent's own settings (`REGENT_WHISPER_LANG`), which
/// the App and the CLI read as they are, and not a key or an account detail.
/// Any name Regent doesn't know counts as a key.
#[must_use]
pub fn is_setting(name: &str) -> bool {
    name.starts_with("REGENT_") && !crate::child_env::is_key_name(name)
}

/// The value a reader may use: a locked one opened, any other as it is.
///
/// # Errors
/// When it can't be opened here (another account, another PC, damage, a locked
/// key store). The message names the key and never holds the value.
pub fn open<'a>(name: &str, value: &'a str) -> Result<Cow<'a, str>, String> {
    let opened = try_open(name, value);
    let mut why = NOT_OPENED.lock().unwrap_or_else(PoisonError::into_inner);
    match &opened {
        Ok(_) => why.remove(name),
        Err(said) => why.insert(name.to_owned(), said.clone()),
    };
    opened
}

static NOT_OPENED: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Why the locked key `name` did not open the last time this process tried, so
/// a key the owner has is not reported as one they still have to add.
#[must_use]
pub fn why_not_opened(name: &str) -> Option<String> {
    let why = NOT_OPENED.lock().unwrap_or_else(PoisonError::into_inner);
    why.get(name).cloned()
}

fn try_open<'a>(name: &str, value: &'a str) -> Result<Cow<'a, str>, String> {
    if let Some(sealed) = bare(value).strip_prefix(STORED) {
        return open_stored(name, sealed).map(Cow::Owned);
    }
    let Some(sealed) = bare(value).strip_prefix(LOCKED) else {
        return Ok(Cow::Borrowed(value));
    };
    STANDARD
        .decode(sealed)
        .ok()
        .and_then(|bytes| dpapi::unprotect(&bytes))
        .and_then(|bytes| String::from_utf8(bytes).ok())
        // One line, as it was saved: anything else isn't ours.
        .filter(|plain| !plain.contains(['\0', '\n', '\r']))
        .map(Cow::Owned)
        .ok_or_else(|| {
            again(
                name,
                "it was locked by another Windows user or on another PC, or it is damaged",
            )
        })
}

fn again(name: &str, why: &str) -> String {
    format!(
        "{name} is locked and can't be opened here ({why}): enter it again with `regent keys set \
         {name} --stdin`"
    )
}

#[cfg(windows)]
fn open_stored(name: &str, _: &str) -> Result<String, String> {
    Err(again(name, "it was locked on a Mac or on Linux"))
}

#[cfg(not(windows))]
fn open_stored(name: &str, sealed: &str) -> Result<String, String> {
    system::MASTER.open(name, sealed)
}

/// `value` as the locked text of the key `name`, on any system. `depended` says
/// whether the file already holds a value that [`needs_master_key`]: then a
/// missing master key is an error, and never replaced by a new one.
///
/// # Errors
/// When the system refuses or has no key store. Never holds the value.
pub fn seal_for(name: &str, value: &str, depended: bool) -> Result<String, String> {
    #[cfg(windows)]
    let sealed = {
        let _ = (name, depended);
        seal(value)
    };
    #[cfg(not(windows))]
    let sealed = system::MASTER
        .seal(name, value, depended)
        .map(|sealed| format!("{STORED}{sealed}"));
    sealed
}

/// The value of `from` as `to` may hold it: one locked with the master key
/// opens only under its own name, so it is locked again.
///
/// # Errors
/// As [`open`] and [`seal_for`].
pub fn renamed<'a>(from: &str, to: &str, value: &'a str) -> Result<Cow<'a, str>, String> {
    if !needs_master_key(value) {
        return Ok(Cow::Borrowed(value));
    }
    seal_for(to, &open(from, value)?, true).map(Cow::Owned)
}

/// `value` as locked text, checked to open to exactly `value` again.
///
/// # Errors
/// When Windows refuses. Never holds the value.
#[cfg(windows)]
pub fn seal(value: &str) -> Result<String, String> {
    let bytes = dpapi::protect(value.as_bytes()).ok_or("Windows could not lock a key")?;
    let sealed = format!("{LOCKED}{}", STANDARD.encode(bytes));
    match open("the key", &sealed) {
        Ok(back) if back == value => Ok(sealed),
        _ => Err("a locked key did not open to the same value".to_owned()),
    }
}

/// Opens every locked value in this process's environment. The App and the CLI
/// hand the file's values to the programs they start as they stand, so each of
/// those calls this first. One that can't be opened is taken out, so it is never
/// sent to a provider as if it were a key; the messages say which.
///
/// Call it before other threads read the environment.
#[must_use]
pub fn open_env() -> Vec<String> {
    let mut failed = Vec::new();
    for (name, value) in std::env::vars_os() {
        let (Some(name), Some(value)) = (name.to_str(), value.to_str()) else {
            continue;
        };
        if !is_locked(value) {
            continue;
        }
        // SAFETY: called first thing in `main`; the name came from the
        // environment and `open` returns no NUL.
        match open(name, value) {
            Ok(plain) => unsafe { std::env::set_var(name, plain.as_ref()) },
            Err(why) => {
                unsafe { std::env::remove_var(name) };
                failed.push(why);
            }
        }
    }
    failed
}

#[cfg(not(windows))]
mod dpapi {
    pub fn unprotect(_: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

#[cfg(test)]
#[path = "key_lock_tests.rs"]
mod tests;
