//! How a command is started: the arguments, and what it gets in its variables
//! on macOS besides [`posix_env`](crate::infra::env::posix_env). Pure, so every
//! OS tests it.

use super::profile::{Profile, SANDBOX_EXEC};
use std::ffi::OsString;

pub const SHELL: &str = "/bin/sh";

/// Ends the command's process group when Regent goes, also by `kill -9`: then
/// nobody holds the other end of its input any more. It runs outside the sandbox,
/// so a command can't end it, and as nobody's child, so that no program waits for
/// it. The command itself gets no input.
const WATCHED: &str = r#"exec 3<&0 </dev/null
({ read -r x <&3; kill -9 0; } >/dev/null 2>&1 &)
exec "$@" 3<&-"#;

/// [`SHELL`]'s arguments to run `cmd` under `pr`.
pub fn arguments(pr: &Profile, cmd: &str) -> Vec<OsString> {
    let watched = ["-c", WATCHED, "regent", SANDBOX_EXEC, "-p", &pr.text];
    let mut out: Vec<OsString> = watched.map(OsString::from).into();
    for (name, path) in &pr.params {
        let mut kv = OsString::from(format!("{name}="));
        kv.push(path);
        out.extend(["-D".into(), kv]);
    }
    out.extend([SHELL, "-c", cmd].map(OsString::from));
    out
}

/// macOS tells a sandbox nothing about changed files, so Vite and webpack look
/// for themselves, twice a second. Java asks a server here under an address that
/// the profile's `localhost` doesn't know, unless it keeps to IPv4.
pub fn variables(local_servers: bool) -> impl Iterator<Item = (String, String)> {
    let polling = [
        ("CHOKIDAR_USEPOLLING", "1"),
        ("CHOKIDAR_INTERVAL", "500"),
        ("WATCHPACK_POLLING", "500"),
    ];
    let java = local_servers.then_some(("JAVA_TOOL_OPTIONS", "-Djava.net.preferIPv4Stack=true"));
    let all = polling.into_iter().chain(java);
    all.map(|(name, value)| (name.to_owned(), value.to_owned()))
}

#[cfg(test)]
#[path = "tests/start.rs"]
mod tests;
