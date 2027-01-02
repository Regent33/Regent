//! Whether a sandbox may read or write one path. Split from `policy.rs`
//! (file-size rule).

use super::policy::Resolved;
use super::{defaults, paths};
use std::path::{Path, PathBuf};

impl Resolved {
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
