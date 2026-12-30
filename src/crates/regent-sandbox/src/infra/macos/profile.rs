//! The pure half of the macOS tier: the Seatbelt profile for one session
//! and the `sandbox-exec` arguments, built without touching either, so
//! every OS tests them.
//!
//! Every rule is an `allow` under `(deny default)`, so no rule's order
//! matters. Paths never appear in the profile's text: each is a parameter
//! (`-D P0=/path`), so no path can be read as profile syntax.

use crate::domain::defaults::GIT_DATA;
use crate::domain::paths::within;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What this tier blocks and what it doesn't, for the UI and the model.
pub const MACOS_LIMITS: &str = "This command ran in the macOS sandbox (Seatbelt). It can't \
    write outside the workspace and its temp folder, read the protected paths (keys, browser \
    profiles, Regent's own folders), reach the network except through Regent's allow-only \
    proxy (Regent's own local services included), connect to a Unix socket, or ask the \
    Keychain and most other system services for anything. Git config and hooks, editor and \
    tool config and AGENTS.md in the workspace can't be written or made. It runs as your own \
    user, so it can read everything else your user can, and nothing caps its memory or \
    process count. Its process group ends with it, but a program that starts a session of its \
    own (a daemon) can outlive it, and so can the command if Regent itself is killed.";

/// Where macOS keeps it; never looked up on `PATH`.
pub const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

/// Why the tier refuses when `sandbox-exec` is missing, and the fix.
pub const MISSING_HINT: &str = "macOS's sandbox-exec is missing from /usr/bin, and Regent runs \
    every command inside it. It ships with macOS, so this system is unusual: reinstall macOS's \
    command-line tools, or switch the sandbox off for your own sessions in Settings, Safety, \
    or with `regent config set sandbox.enabled false`.";

/// The rules every command needs: start programs, look itself up, make a
/// socket (where it may connect is `network-outbound`'s to say), ask the
/// user database (`getpwuid`) and certificate trust, and use the terminal
/// devices. Not the Keychain (`securityd`), not the pasteboard.
const BASE: &str = r#"(version 1)
(deny default)
(allow process-exec process-fork)
(allow signal (target same-sandbox))
(allow process-info* (target same-sandbox))
(allow sysctl-read)
(allow user-preference-read)
(allow ipc-posix-sem)
(allow pseudo-tty)
(allow system-socket)
(allow mach-lookup
  (global-name "com.apple.system.opendirectoryd.libinfo")
  (global-name "com.apple.trustd.agent"))
(allow file-read* file-write-data file-ioctl
  (literal "/dev/null") (literal "/dev/zero") (literal "/dev/tty") (literal "/dev/ptmx")
  (regex #"^/dev/ttys[0-9]+$") (regex #"^/dev/fd/[0-9]+$"))
"#;

/// A profile and the paths its `(param "Pn")` names stand for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub text: String,
    pub params: Vec<(String, PathBuf)>,
}

impl Profile {
    /// `(param "Pn")` for `path`, naming it the first time.
    fn param(&mut self, path: &Path) -> String {
        let at = self.params.iter().position(|(_, p)| p == path);
        let i = at.unwrap_or_else(|| {
            let name = format!("P{}", self.params.len());
            self.params.push((name, path.to_path_buf()));
            self.params.len() - 1
        });
        format!("(param \"{}\")", self.params[i].0)
    }

    /// `(allow <op> ...)`: under `root` (anywhere when `None`), minus `minus`.
    fn allow(&mut self, op: &str, root: Option<&Path>, minus: &[&PathBuf]) {
        let mut parts: Vec<String> = root
            .map(|r| format!("(subpath {})", self.param(r)))
            .into_iter()
            .collect();
        let not: Vec<String> = (minus.iter())
            .map(|m| format!("(subpath {})", self.param(m)))
            .collect();
        // "None of these" in one: as 170 single nots, macOS needed 100 ms more
        // for each command to read the profile (2026-12-29).
        match not.len() {
            0 => {}
            1 => parts.push(format!("(require-not {})", not[0])),
            _ => parts.push(format!("(require-not (require-any {}))", not.join(" "))),
        }
        let filter = match parts.len() {
            0 => String::new(),
            1 => format!(" {}", parts[0]),
            _ => format!(" (require-all {})", parts.join(" ")),
        };
        self.text += &format!("(allow {op}{filter})\n");
    }
}

/// Git's data under a protected `.git`, and its lock files: what `git
/// commit` writes ([`GIT_DATA`]). Under `modules/` and `worktrees/`, a
/// data name at any depth, as `defaults::git_data` reads it.
fn git_data_regex() -> String {
    let names: Vec<String> = (GIT_DATA.iter().map(|n| n.replace('.', r"\.")))
        .chain(["MERGE_[^/]*".to_string()])
        .collect();
    format!(
        r"/\.git/((modules|worktrees)/(.+/)?)?({})(\.lock)?(/|$)",
        names.join("|")
    )
}

/// The profile for one session. Reads: everywhere but the denied paths;
/// inside each writable root but what is denied deeper; and the names in
/// each `listable` folder. Writes: each writable root but its protected
/// paths and what is denied in it, plus git's data. Network: the proxy's
/// port on loopback, nothing else.
pub fn profile(
    writable: &[PathBuf],
    denied: &[PathBuf],
    listable: &[PathBuf],
    protected: &[PathBuf],
    proxy_port: u16,
) -> Profile {
    let mut pr = Profile {
        text: BASE.to_string(),
        params: Vec::new(),
    };
    pr.text += &format!("(allow network-outbound (remote ip \"localhost:{proxy_port}\"))\n");
    pr.allow("file-read*", None, &denied.iter().collect::<Vec<_>>());
    for w in writable {
        pr.allow("file-read*", Some(w), &inside(w, denied));
    }
    if !listable.is_empty() {
        let names: Vec<String> = (listable.iter())
            .map(|l| format!("(literal {})", pr.param(l)))
            .collect();
        pr.text += &format!("(allow file-read* {})\n", names.join(" "));
    }
    for w in writable {
        let minus = [inside(w, protected), inside(w, denied)].concat();
        pr.allow("file-write*", Some(w), &minus);
    }
    let regex = git_data_regex();
    for git in protected.iter().filter(|p| p.ends_with(".git")) {
        let g = pr.param(git);
        pr.text +=
            &format!("(allow file-write* (require-all (subpath {g}) (regex #\"{regex}\")))\n");
    }
    pr
}

/// The `paths` at or under `w`.
fn inside<'a>(w: &Path, paths: &'a [PathBuf]) -> Vec<&'a PathBuf> {
    paths.iter().filter(|p| within(p, w)).collect()
}

/// `sandbox-exec` arguments that run `cmd` with `/bin/sh -c` under `pr`.
pub fn sandbox_exec_args(pr: &Profile, cmd: &str) -> Vec<OsString> {
    let mut out: Vec<OsString> = vec!["-p".into(), pr.text.clone().into()];
    for (name, path) in &pr.params {
        let mut kv = OsString::from(format!("{name}="));
        kv.push(path);
        out.extend(["-D".into(), kv]);
    }
    out.extend(["/bin/sh", "-c", cmd].map(OsString::from));
    out
}

#[cfg(test)]
#[path = "tests/profile.rs"]
mod tests;
