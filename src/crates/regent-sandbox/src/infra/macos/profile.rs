//! The pure half of the macOS tier: the Seatbelt profile for one command and
//! the arguments that start it, built without touching either, so every OS
//! tests them.
//!
//! Everything is closed (`deny default`), and each `allow` opens what it names.
//! The few `deny`s come last ([`LAST`], [`Profile::pin`]): of the rules that fit,
//! macOS takes the last one. They name the narrow operation, because its rules
//! are asked before those of `file-write*`. Paths never appear in the profile's
//! text: each is a parameter (`-D P0=/path`), so no path can be read as syntax.

pub use super::limits::{MACOS_LIMITS, MISSING_HINT, SANDBOX_EXEC};
use super::rules::{BASE, LAST};
use crate::domain::defaults::{GIT_DATA, GIT_DATA_STARTS};
use crate::domain::paths::within;
use std::path::{Path, PathBuf};

/// What one command's profile opens and guards.
pub struct Opens<'a> {
    pub writable: &'a [PathBuf],
    pub denied: &'a [PathBuf],
    /// Closed folders whose names may be listed.
    pub listable: &'a [PathBuf],
    pub protected: &'a [PathBuf],
    /// Git folders outside the writable ones that belong to them.
    pub git: &'a [PathBuf],
    /// The session's temp folder, where Unix sockets work.
    pub temp: &'a Path,
    pub proxy_port: u16,
    pub local_servers: bool,
    /// Whether the proxy lets any website through.
    pub websites: bool,
    /// Made-up names of services. Only this sandbox may look them up, which is
    /// how its programs are found again (`inside.rs`).
    pub marks: &'a [String],
}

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

    fn network(&mut self, opens: &Opens<'_>) {
        // Another port here may be the person's own database, or Docker.
        let port = match opens.local_servers {
            true => "*".to_owned(),
            false => opens.proxy_port.to_string(),
        };
        self.text += &format!("(allow network-outbound (remote ip \"localhost:{port}\"))\n");
        let temp = self.param(opens.temp);
        // For sockets alone: macOS refuses to link a file into a folder that
        // allows more for it than where it lies.
        self.text += &format!(
            "(with-filter (vnode-type SOCKET)\n  \
             (allow network-bind (local unix-socket (subpath {temp})))\n  \
             (allow network-outbound (remote unix-socket (subpath {temp}))))\n"
        );
        // Go and Apple's own tools have macOS check a website's certificate. It
        // fetches an address that is named in one, past the proxy, so it is
        // open only to those who allowed a website.
        if opens.websites {
            self.text += "(allow mach-lookup (global-name \"com.apple.trustd.agent\"))\n";
        }
        for mark in opens.marks {
            self.text += &format!("(allow mach-lookup (global-name \"{mark}\"))\n");
        }
    }

    /// Git's data in the folder `git` is writable ([`git_data_regex`]).
    fn git_data(&mut self, git: &Path) {
        let Some(regex) = git
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(git_data_regex)
        else {
            return;
        };
        let g = self.param(git);
        self.text +=
            &format!("(allow file-write* (require-all (subpath {g}) (regex #\"{regex}\")))\n");
    }

    /// Keeps the writable folders in their place, and every folder between one
    /// and a path in it that has rules of its own. Rules go by path: a folder
    /// under another name had none, and a link in its place led out of the
    /// sandbox (critic, 2027-01-02).
    fn pin(&mut self, opens: &Opens<'_>) {
        let ruled = || {
            [opens.writable, opens.protected, opens.denied]
                .into_iter()
                .flatten()
        };
        let mut pinned = opens.writable.to_vec();
        for w in opens.writable {
            for path in ruled().filter(|p| within(p, w)) {
                for between in path.ancestors().skip(1).take_while(|a| within(a, w)) {
                    if !pinned.iter().any(|p| p == between) {
                        pinned.push(between.to_path_buf());
                    }
                }
            }
        }
        let names: Vec<String> = (pinned.iter())
            .map(|p| format!("(literal {})", self.param(p)))
            .collect();
        if !names.is_empty() {
            let names = names.join(" ");
            self.text += &format!("(deny file-write-unlink file-write-create {names})\n");
        }
    }
}

/// Git's data in a git folder called `name`, and its lock files: what `git
/// commit` writes ([`GIT_DATA`]). Under `modules/` and `worktrees/`, a data name
/// at any depth, as `defaults::git_data` reads it. `None` for a name that would
/// need quoting: git makes none.
fn git_data_regex(name: &str) -> Option<String> {
    let fine = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    if name.is_empty() || !name.chars().all(fine) {
        return None;
    }
    let plain = |name: &str| name.replace('.', r"\.");
    let names: Vec<String> = (GIT_DATA.iter().map(|name| plain(name)))
        .chain(GIT_DATA_STARTS.iter().map(|name| plain(name) + "[^/]*"))
        .collect();
    Some(format!(
        r"/{}/((modules|worktrees)/(.+/)?)?({})(\.lock|\.new)?(/|$)",
        plain(name),
        names.join("|")
    ))
}

/// The profile for one command. Reads: everywhere but the denied paths; inside
/// each writable root but what is denied deeper; and the names in each
/// `listable` folder. Writes: each writable root but its protected paths and
/// what is denied in it, plus git's data. Network: the proxy's port here.
pub fn profile(opens: &Opens<'_>) -> Profile {
    let mut pr = Profile {
        text: BASE.to_string(),
        params: Vec::new(),
    };
    pr.network(opens);
    let (denied, protected) = (opens.denied, opens.protected);
    pr.allow("file-read*", None, &denied.iter().collect::<Vec<_>>());
    for w in opens.writable {
        pr.allow("file-read*", Some(w), &inside(w, denied));
    }
    if !opens.listable.is_empty() {
        let names: Vec<String> = (opens.listable.iter())
            .map(|l| format!("(literal {})", pr.param(l)))
            .collect();
        pr.text += &format!("(allow file-read* {})\n", names.join(" "));
    }
    for w in opens.writable {
        let minus = [inside(w, protected), inside(w, denied)].concat();
        pr.allow("file-write*", Some(w), &minus);
    }
    let own = protected.iter().filter(|p| p.ends_with(".git"));
    for git in own.chain(opens.git) {
        pr.git_data(git);
    }
    pr.pin(opens);
    pr.text += LAST;
    pr
}

/// The `paths` at or under `w`.
fn inside<'a>(w: &Path, paths: &'a [PathBuf]) -> Vec<&'a PathBuf> {
    paths.iter().filter(|p| within(p, w)).collect()
}

#[cfg(test)]
#[path = "tests/profile.rs"]
mod tests;
