//! Protected paths inside the writable roots on the no-admin tier (sandbox
//! critic C1, r2 CR1, CR2, I1, I3): `.git` but its data, hooks managers,
//! editor and tool config, `AGENTS.md`.
//!
//! A label or a deny ACE can't keep them: Windows checks delete and rename
//! by parent (`FILE_DELETE_CHILD`), `DELETE` and `WRITE_DAC` against the
//! owner's identity only, never the restricting SIDs, so a Low process can
//! replace anything directly in a folder it may write (measured 2026-11-23).
//! A Medium no-write-up label on each protected file does stop an in-place
//! write, so a change always shows as a new file ID. So:
//! - the state is kept in a store shared by every Regent process
//!   (`store.rs`), written before a command starts;
//! - the first command on a workspace (in any process) takes in what the
//!   owner changed while none ran; the last one to end puts back what
//!   changed, after its Job has killed every process, so nothing races it;
//! - a crash leaves holders that are dead: the next command, or the
//!   deacon's start-up sweep, puts things back first;
//! - whatever stood there instead is moved to `$REGENT_HOME/sandbox/
//!   displaced/`, never deleted: it may be the owner's own edit made while a
//!   command ran. A path that can't be put back is named, never dropped.

use super::journal::Holder;
use super::restore::{Report, refresh, restore};
use super::restore_git::tame_those_below;
use super::store::{Manifest, Root, Store};
use crate::infra::nested::{Nested, git};
use crate::infra::own_git::{links, without_links};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Held while one command runs; dropping it ends the command's share.
pub(super) struct Guard {
    /// `None` once ended.
    store: Option<Store>,
    holder: Holder,
    home: PathBuf,
    /// The manifest as `begin` left it: no other process rewrites it while
    /// this command holds the workspace.
    manifest: Option<Manifest>,
}

/// The writable roots holding `units`, each with the names in it.
fn roots(units: &[PathBuf]) -> Vec<Root> {
    let mut out: Vec<Root> = Vec::new();
    for u in units {
        let (Some(root), Some(name)) = (u.parent(), u.file_name()) else {
            continue;
        };
        let name = name.to_string_lossy().into_owned();
        match out.iter_mut().find(|(r, _)| r == root) {
            Some((_, names)) => names.push(name),
            None => out.push((root.to_path_buf(), vec![name])),
        }
    }
    out.retain(|(r, _)| r.is_dir());
    out
}

/// The repositories among them.
fn gits(roots: &[Root]) -> impl Iterator<Item = PathBuf> {
    let git = roots.iter().map(|(root, _)| root.join(".git"));
    git.filter(|git| git.is_dir())
}

/// Starts a command on `workspace`: puts back what a command that never
/// finished left, takes in what changed while none ran, and records this
/// one, all before it starts. Returns a notice for the model (empty when
/// there is nothing to say). `Err`: the command must not start.
pub(super) fn begin(
    home: &Path,
    workspace: &Path,
    units: &[PathBuf],
) -> Result<(Guard, String), String> {
    let fail = |e: std::io::Error| format!("the sandbox can't guard this workspace: {e}");
    let store = Store::open(home, workspace).map_err(fail)?;
    let lock = store.lock().map_err(fail)?;
    let mut holders = store.holders();
    let crashed = !holders.is_empty() && !holders.iter().any(Holder::alive);
    holders.retain(Holder::alive);
    let (mut notice, mut manifest) = (String::new(), None);
    if holders.is_empty() {
        let mut m = store.manifest().unwrap_or_default();
        if crashed {
            notice = put_back(&store, &mut m, home, "a command that never finished").0;
        }
        let nested = Nested::now(units);
        let roots = roots(&[units, &nested.units()].concat());
        let rebuilt = m.roots != roots;
        if rebuilt {
            store.clear().map_err(fail)?;
            m = Manifest::new(roots.clone());
        }
        let links = gits(&roots).flat_map(|git| links(&git).unwrap_or_default());
        let links: Vec<PathBuf> = links.collect();
        let noted = m.nested != nested || m.links != links;
        (m.nested, m.links) = (nested, links);
        if refresh(&store, &mut m)? || rebuilt || crashed || noted {
            store.save_manifest(&m).map_err(fail)?;
        }
        manifest = Some(m);
    }
    let holder = Holder::mine();
    holders.push(holder);
    store.save_holders(&holders).map_err(fail)?;
    drop(lock);
    let guard = Guard {
        store: Some(store),
        holder,
        home: home.to_path_buf(),
        manifest,
    };
    Ok((guard, notice))
}

impl Guard {
    /// Ends the command; if it was the last, puts back what changed and
    /// returns a notice for the model (empty when nothing did).
    pub fn end(mut self) -> String {
        self.finish()
    }

    fn finish(&mut self) -> String {
        let Some(store) = self.store.take() else {
            return String::new();
        };
        let lock = match store.lock() {
            Ok(lock) => lock,
            Err(e) => return said(&format!("couldn't check the protected paths: {e}")),
        };
        let mut holders = store.holders();
        holders.retain(|h| *h != self.holder && h.alive());
        if let Err(e) = store.save_holders(&holders) {
            tracing::warn!(error = %e, "sandbox: couldn't record a command's end");
        }
        let last = holders.is_empty();
        let notice = match last.then(|| self.manifest.take().or_else(|| store.manifest())) {
            Some(Some(mut m)) => {
                let (notice, changed) =
                    put_back(&store, &mut m, &self.home, "a command in this workspace");
                if changed {
                    let _ = store.save_manifest(&m);
                }
                notice
            }
            _ => String::new(),
        };
        drop(lock);
        notice
    }
}

impl Drop for Guard {
    /// A dropped `run` future (turn ended, timeout) still puts things back.
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// Puts back what a dead process's command left, in every store on the
/// home. Returns how many stores. Run once when the deacon starts.
pub(super) fn sweep(home: &Path) -> usize {
    let mut swept = 0;
    for store in Store::all(home) {
        let Ok(_lock) = store.lock() else { continue };
        let holders = store.holders();
        if holders.is_empty() || holders.iter().any(Holder::alive) {
            continue;
        }
        if let Some(mut m) = store.manifest() {
            put_back(&store, &mut m, home, "a command that never finished");
            let _ = store.save_manifest(&m);
        }
        let _ = store.save_holders(&[]);
        swept += 1;
    }
    swept
}

fn said(text: &str) -> String {
    format!("\n[regent sandbox] {text}\n")
}

/// Restores `m`'s roots, checks git still opens its own folder, and words
/// the notice (logged too). Also says whether `m` changed.
fn put_back(store: &Store, m: &mut Manifest, home: &Path, who: &str) -> (String, bool) {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
        .to_string();
    let displaced = home.join("sandbox").join("displaced");
    let links: String = gits(&m.roots)
        .map(|git| without_links(&git, &m.links))
        .collect();
    let mut r: Report = restore(store, m, &displaced, &stamp);
    tame_those_below(m, &displaced, &stamp, &mut r);
    for root in std::mem::take(&mut r.git) {
        if let Some(why) = git_check(&root) {
            r.failed.push(why);
        }
    }
    let mut out = String::new();
    if !r.put_back.is_empty() {
        tracing::warn!(paths = ?r.put_back, "sandbox: protected paths put back");
        out += &said(&format!(
            "{who} changed paths that are not the sandbox's to change; they were put back: {}. If \
             the task needs one of them, make it with write_file. What stood there instead is in $REGENT_HOME/sandbox/displaced/{stamp} (or \
             .regent-displaced in the workspace).",
            r.put_back.join(", ")
        ));
    }
    if !r.failed.is_empty() {
        tracing::error!(paths = ?r.failed, "sandbox: protected paths NOT put back");
        out += &said(&format!(
            "these protected paths could NOT be put back: {}. Don't run git or open the \
             workspace in an editor until the owner has checked them.",
            r.failed.join("; ")
        ));
    }
    (out + &links + &m.nested.put_back(), r.changed)
}

/// After `.git` was put back: git must still find its folder, and its
/// common folder, inside `root/.git` (a `commondir` sends it elsewhere).
/// `Some` names what is wrong. Nothing to check without git, or with a `.git`
/// file: a submodule's leads out of it, and it is the owner's again.
fn git_check(root: &Path) -> Option<String> {
    if root.join(".git").is_file() {
        return None;
    }
    let out = (git(root).args([
        "rev-parse",
        "--path-format=absolute",
        "--git-dir",
        "--git-common-dir",
    ]))
    .output()
    .ok()?;
    let want = root.join(".git").to_string_lossy().to_lowercase();
    let text = String::from_utf8_lossy(&out.stdout).replace('/', "\\");
    let inside = |line: &str| line.to_lowercase().starts_with(&want);
    match out.status.success() && text.lines().all(inside) {
        true => None,
        false => Some(format!(
            "git no longer opens {}\\.git as its own folder ({}{})",
            root.display(),
            text.trim(),
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}
