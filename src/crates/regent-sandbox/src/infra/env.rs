//! What a sandboxed command gets from the caller's environment, on every
//! tier: one allowlist, and the macOS and Linux tiers' environment built on
//! it (the Windows tier's is `windows::spec::sandbox_env`). Pure, so every
//! OS tests it.

use std::net::SocketAddr;
use std::path::Path;

/// The only names a command gets from the caller's environment (sandbox
/// critic I1): an allowlist, so a credential under any name stays out.
/// Each is named, never a prefix (r2 M2: `LC_` let `LC_MY_TOKEN` in).
/// Compared without case, as Windows does.
const PASSED: &[&str] = &[
    "PATH",
    "PATHEXT",
    "SystemRoot",
    "windir",
    "ComSpec",
    "LANG",
    "TERM",
    "NUMBER_OF_PROCESSORS",
    "OS",
    "LC_ALL",
    "LC_CTYPE",
    "LC_COLLATE",
    "LC_MESSAGES",
    "LC_MONETARY",
    "LC_NUMERIC",
    "LC_TIME",
    "PROCESSOR_ARCHITECTURE",
    "PROCESSOR_ARCHITEW6432",
    "PROCESSOR_IDENTIFIER",
    "PROCESSOR_LEVEL",
    "PROCESSOR_REVISION",
    // Windows' own folders (sandbox critic r2 I5): paths, never secrets, and
    // what a command reads under them is still decided by the labels.
    // Without `LOCALAPPDATA`, Python's install manager fails.
    "SystemDrive",
    "ProgramData",
    "ALLUSERSPROFILE",
    "PUBLIC",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "CommonProgramFiles",
    "CommonProgramFiles(x86)",
    "CommonProgramW6432",
    "LOCALAPPDATA",
    "APPDATA",
];

/// Whether the caller's variable `name` may reach a sandboxed command.
pub fn passed(name: &str) -> bool {
    PASSED.iter().any(|p| p.eq_ignore_ascii_case(name))
}

/// A variable the OS would refuse, or that would split the block.
fn well_formed((k, v): &(String, String)) -> bool {
    !k.is_empty() && !k.contains('=') && !k.contains('\0') && !v.contains('\0')
}

/// The macOS and Linux command's environment: the allowlisted names from
/// the caller's, plus the proxy in every spelling tools read (curl reads
/// only the lowercase `http_proxy`), and the turn temp dir as `TMPDIR` and
/// as `HOME`, so nothing home-relative of the owner's is read and tools
/// have somewhere to write. `NO_PROXY` is never set. Sorted by name.
pub fn posix_env(
    base: impl IntoIterator<Item = (String, String)>,
    proxy: SocketAddr,
    turn_tmp: &Path,
) -> Vec<(String, String)> {
    let (http, socks) = (format!("http://{proxy}"), format!("socks5h://{proxy}"));
    let tmp = turn_tmp.display().to_string();
    let mut home = None;
    let mut rustup = None;
    let mut env = Vec::new();
    for (k, v) in base.into_iter().filter(well_formed) {
        match k.as_str() {
            "HOME" if v.starts_with('/') => home = Some(v),
            "RUSTUP_HOME" if v.starts_with('/') => rustup = Some(v),
            _ if passed(&k) => env.push((k, v)),
            _ => {}
        }
    }
    // Find installed toolchains without forwarding Cargo credentials,
    // registry configuration or the caller's writable home.
    if let Some(root) =
        rustup.or_else(|| home.map(|p| format!("{}/.rustup", p.trim_end_matches('/'))))
    {
        env.push(("RUSTUP_HOME".into(), root));
    }
    env.push(("CARGO_HOME".into(), format!("{tmp}/.cargo")));
    env.push(("PYTHONNOUSERSITE".into(), "1".into()));
    env.push(("PYTHONPYCACHEPREFIX".into(), format!("{tmp}/pycache")));
    env.extend(
        [
            ("HTTP_PROXY", &http),
            ("HTTPS_PROXY", &http),
            ("ALL_PROXY", &socks),
            ("http_proxy", &http),
            ("https_proxy", &http),
            ("all_proxy", &socks),
            ("NODE_USE_ENV_PROXY", &"1".to_string()),
            ("TMPDIR", &tmp),
            ("HOME", &tmp),
        ]
        .map(|(k, v)| (k.to_string(), v.clone())),
    );
    env.sort();
    env.dedup_by(|a, b| a.0 == b.0);
    env
}

#[cfg(test)]
#[path = "tests/env.rs"]
mod tests;
