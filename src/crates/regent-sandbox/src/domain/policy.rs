//! The sandbox policy: the `sandbox:` section of `config.yaml`, and what it
//! means for one session once the workspace and home are known.
//!
//! ```yaml
//! sandbox:
//!   enabled: true          # false: the owner's local sessions run on the host
//!   vm: true               # false: the owner's local sessions use the native tier
//!   writable: []           # more writable folders, beyond the workspace and turn temp
//!   deny_read: []          # more unreadable paths (`~/` is the home folder)
//!   allow_domains: []      # network allowlist: `example.com`, `.example.com`, an IP
//! ```

use super::allowlist::Allowlist;
use super::tier::OwnerSetting;
use super::{defaults, paths};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Unknown keys are refused: a misspelt `deny_read` must not drop a rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    pub enabled: bool,
    pub vm: bool,
    pub writable: Vec<PathBuf>,
    pub deny_read: Vec<PathBuf>,
    pub allow_domains: Vec<String>,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            enabled: true,
            vm: true,
            writable: Vec::new(),
            deny_read: Vec::new(),
            allow_domains: Vec::new(),
        }
    }
}

/// The folders a session is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roots {
    pub home: PathBuf,
    pub regent_home: PathBuf,
    pub workspace: PathBuf,
    pub turn_tmp: PathBuf,
}

impl Policy {
    /// What the owner chose for their own local sessions.
    pub fn owner_setting(&self) -> OwnerSetting {
        match (self.enabled, self.vm) {
            (false, _) => OwnerSetting::SandboxOff,
            (true, false) => OwnerSetting::PreferNative,
            (true, true) => OwnerSetting::UseVm,
        }
    }

    /// The policy for one session. The built-in denied reads always apply;
    /// `deny_read` adds to them.
    pub fn resolve(&self, roots: &Roots) -> Resolved {
        let expand = |p: &Path| match p.strip_prefix("~") {
            Ok(rest) => roots.home.join(rest),
            Err(_) => p.to_path_buf(),
        };
        let resolve_all = |paths: Vec<PathBuf>| {
            let mut out: Vec<PathBuf> = Vec::new();
            for p in paths {
                let p = paths::resolve_root(&p);
                if !out.contains(&p) {
                    out.push(p);
                }
            }
            out
        };
        let writable = [roots.workspace.clone(), roots.turn_tmp.clone()]
            .into_iter()
            .chain(self.writable.iter().map(|p| expand(p)))
            .collect();
        let denied = defaults::denied(roots)
            .into_iter()
            .chain(self.deny_read.iter().map(|p| expand(p)))
            .collect();
        let writable = resolve_all(writable);
        let turn_tmp = paths::resolve_root(&roots.turn_tmp);
        // The turn temp is scratch nobody's tools open: nothing to guard.
        let inside = |names: &[&str]| -> Vec<PathBuf> {
            (writable.iter().filter(|w| **w != turn_tmp))
                .flat_map(|w| names.iter().map(|n| w.join(n)))
                .collect()
        };
        let homes = resolve_all(defaults::regent_homes(roots));
        let home = paths::resolve_root(&roots.home);
        let mut denied = resolve_all(denied);
        for h in &homes {
            if !denied.contains(h) {
                denied.push(h.clone());
            }
        }
        Resolved {
            refusal: (writable.iter()).find_map(|w| defaults::unsafe_root(w, &home, &homes)),
            listable: defaults::ways_in(&homes, &writable),
            protected: inside(defaults::PROTECTED_IN_WRITABLE),
            writable,
            regent_home: paths::resolve_root(&roots.regent_home),
            denied,
            allow: Allowlist::new(&self.allow_domains),
            turn_tmp,
        }
    }
}

/// A policy with every path resolved, ready to answer questions about paths
/// and to feed the per-OS wrappers.
#[derive(Debug, Clone)]
pub struct Resolved {
    writable: Vec<PathBuf>,
    denied: Vec<PathBuf>,
    /// Denied folders whose own listing stays readable ([`defaults::ways_in`]).
    listable: Vec<PathBuf>,
    /// Not the sandbox's to change, inside the writable roots
    /// ([`defaults::PROTECTED_IN_WRITABLE`]).
    protected: Vec<PathBuf>,
    regent_home: PathBuf,
    refusal: Option<String>,
    allow: Allowlist,
    turn_tmp: PathBuf,
}

impl Resolved {
    /// The per-turn temp dir (also in [`Resolved::writable`]): a wrapped
    /// command's `TEMP`.
    pub fn turn_tmp(&self) -> &Path {
        &self.turn_tmp
    }

    pub fn writable(&self) -> &[PathBuf] {
        &self.writable
    }

    pub fn denied_reads(&self) -> &[PathBuf] {
        &self.denied
    }

    pub fn protected(&self) -> &[PathBuf] {
        &self.protected
    }

    /// The Regent homes and the folders between them and a writable root
    /// inside one: denied, but a sandbox may list them (names only) on its
    /// way in.
    pub fn listable(&self) -> &[PathBuf] {
        &self.listable
    }

    /// Why no sandbox may be built on these folders, if one may not.
    pub fn refusal(&self) -> Option<String> {
        self.refusal.clone()
    }

    /// Where the per-OS wrappers keep their state (`sandbox/`).
    pub fn regent_home(&self) -> &Path {
        &self.regent_home
    }

    pub fn allowlist(&self) -> &Allowlist {
        &self.allow
    }

    /// Readable unless it is, or lies under, a denied path. Denial wins over
    /// everything, including a workspace that holds the home folder.
    pub fn can_read(&self, path: &Path) -> bool {
        self.allowed(path, false)
    }

    /// Writable only inside the workspace, the turn temp or another writable
    /// folder, never inside a denied path, and never a protected one.
    pub fn can_write(&self, path: &Path) -> bool {
        // Under `.git`, the repo's data stays writable.
        let guarded = |f: &Path, p: &Path| {
            paths::within(f, p)
                && !(p
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case(".git"))
                    && f.strip_prefix(p).is_ok_and(defaults::git_data))
        };
        let protected = || {
            paths::forms(path).is_none_or(|forms| {
                forms
                    .iter()
                    .any(|f| self.protected.iter().any(|p| guarded(f, p)))
            })
        };
        self.allowed(path, true) && !protected()
    }

    /// Every reading of the path must pass. A path that cannot be resolved,
    /// or that is a UNC path outside the writable folders, is refused.
    fn allowed(&self, path: &Path, write: bool) -> bool {
        let Some(forms) = paths::forms(path) else {
            return false;
        };
        // The deepest root holding the path decides: a session's folder inside
        // a denied Regent home is open, a denied path inside it is not.
        let depth = |roots: &[PathBuf], form: &Path| {
            let holding = roots.iter().filter(|r| paths::within(form, r));
            holding.map(|r| r.components().count()).max()
        };
        forms.iter().all(|form| {
            let writable = depth(&self.writable, form);
            let denied = depth(&self.denied, form);
            match (writable, denied) {
                (_, Some(d)) if writable.is_none_or(|w| d >= w) => false,
                (Some(_), _) => true,
                _ => !write && !paths::is_unc(form),
            }
        })
    }
}

#[cfg(test)]
#[path = "tests/policy.rs"]
mod tests;
