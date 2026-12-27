//! What a program Regent starts may see of Regent's own environment.
//!
//! Regent's keys live in its process environment, and a child program
//! inherits that by default: a test script the agent just wrote, `npm`, a
//! browser, `ffmpeg`. Every launch goes through [`without_keys`], so none of
//! them gets a key. Regent's own processes (the deacon, the voice server) are
//! the exception: they need the keys to work.
//!
//! Two rules, because either alone leaves a gap: the variable's name says it
//! is a credential, or its value holds one of the credentials Regent has
//! (`REGENT_PROVIDER_CHAIN` names no key and carries several).

use crate::redact_env::holds_own_key;
use std::ffi::{OsStr, OsString};
use std::process::Command;

/// Anywhere in a name. `COOKIE` and `WEBHOOK`: both are a login by themselves.
const IN_NAME: &[&str] = &[
    "SECRET",
    "TOKEN",
    "PASSWORD",
    "PASSWD",
    "PASSPHRASE",
    "CREDENTIAL",
    "APIKEY",
    "API_KEY",
    "PRIVATE_KEY",
    "SESSION_KEY",
    "ACCESS_KEY",
    "CONNECTION_STRING",
    "COOKIE",
    "WEBHOOK",
];

/// Only at the end, where the short words mean what they say: `SSH_AUTH_SOCK`
/// and `OLDPWD` stay.
const AT_END: &[&str] = &[
    "_KEY", "_KEYS", "_PAT", "_PASS", "_PWD", "_CREDS", "_AUTH", "_DSN",
];

/// Never withheld for its value: a credential variable set to a folder would
/// otherwise take these with it, and nothing starts without them.
const SYSTEM: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "TEMP",
    "TMP",
    "TMPDIR",
    "APPDATA",
    "LOCALAPPDATA",
    "SYSTEMROOT",
    "COMSPEC",
    "REGENT_HOME",
];

/// Whether a variable's name says it holds a credential.
#[must_use]
pub fn is_key_name(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    IN_NAME.iter().any(|word| name.contains(word)) || AT_END.iter().any(|end| name.ends_with(end))
}

/// `scheme://user:password@host`. A proxy is let through: without it nothing
/// the child does on the network works.
fn has_login_in_url(name: &str, value: &str) -> bool {
    let login = value
        .split_once("://")
        .and_then(|(_, rest)| rest.split(['/', '?', '#']).next())
        .and_then(|host| host.rsplit_once('@'))
        .is_some_and(|(login, _)| login.contains(':'));
    login && !name.to_ascii_uppercase().ends_with("_PROXY")
}

fn withheld(name: &OsStr, value: &OsStr, own: impl Fn(&str) -> bool) -> bool {
    let (name, value) = (name.to_string_lossy(), value.to_string_lossy());
    is_key_name(&name)
        || has_login_in_url(&name, &value)
        || (!SYSTEM.iter().any(|s| s.eq_ignore_ascii_case(&name)) && own(&value))
}

/// Takes Regent's keys out of what `cmd` inherits. A variable the caller set
/// on `cmd` itself stays: that one was meant for the child. For a tokio
/// command, pass `cmd.as_std_mut()`.
pub fn without_keys(cmd: &mut Command) -> &mut Command {
    let given: Vec<OsString> = cmd
        .get_envs()
        .filter(|(_, value)| value.is_some())
        .map(|(name, _)| name.to_owned())
        .collect();
    // `vars_os`: `vars` panics on a name or value that isn't Unicode.
    for (name, value) in std::env::vars_os() {
        // Without case, as Windows compares names.
        let set = given.iter().any(|g| g.eq_ignore_ascii_case(&name));
        if !set && withheld(&name, &value, holds_own_key) {
            cmd.env_remove(name);
        }
    }
    cmd
}

#[cfg(test)]
#[path = "child_env_tests.rs"]
mod tests;
