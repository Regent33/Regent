//! The folder grants of one sandbox (sandbox critic C2, I4, I6).
//!
//! - **Denied paths** wear a Medium no-read-up label, set once and left
//!   (owner, 2026-11-23): it never limits the owner (Medium), so there is
//!   nothing to undo and no race between processes. Only the root is
//!   checked, so a later sandbox pays nothing for a labelled tree. On a
//!   folder it is inherited, so whatever is created in it later, or made
//!   beside a file and renamed over it, is born with it (sandbox critic r2
//!   CR4). A writable root inside one wears its own label, which replaces
//!   the inherited one (measured 2026-11-29; no privilege needed), and
//!   inherits it again once released.
//! - **Writable roots** get an inherited Modify ACE for one SID plus a Low
//!   label: the workspace's own SID for the folders every sandbox on it
//!   shares, the sandbox's own SID for its turn temp (sandbox critic r2 M7).
//!   The grant is recorded in the machine-wide journal (`journal.rs`): the
//!   first holder in any process grants, the last one undoes, and the undo
//!   computes its target (the ACE gone, and the label too unless another
//!   SID still holds the folder) rather than restoring a label another
//!   process recorded. A dead holder (a crash, a kill) is dropped the next
//!   time anyone looks, and `sweep` clears every grant whose holders are all
//!   dead.
//!
//! ponytail: the journal's lock is held through a first grant's walk (about
//! 100 µs a file), so a cold grant of a huge workspace delays other
//! processes' grants and drops; a per-root lock if that ever shows.

use super::apart::{Marks, Of};
use super::journal::{self, Holder, Journal};
use super::own_rights;
use super::program_parts;
use super::security::{MODIFY, label_of, set};
use super::spec::{DENIED_DIR_LABEL, DENIED_FILE_LABEL, LISTABLE_DIR_LABEL, WRITABLE_LABEL};
use super::sys::{Sid, wide};
use std::io;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Security::Authorization::{GRANT_ACCESS, REVOKE_ACCESS};

pub(super) struct Grants {
    home: PathBuf,
    holder: Holder,
    /// Each writable root this sandbox holds in the journal, with its SID.
    held: Vec<(PathBuf, String)>,
}

impl Grants {
    /// Labels the denied paths (once) and holds each SID's writable roots,
    /// granting those no live sandbox holds yet. Paths that do not exist are
    /// skipped: nothing there to protect or open.
    pub fn apply(
        writable: &[(Of, &str, &[PathBuf])],
        denied: &[PathBuf],
        listable: &[PathBuf],
        once_closed: &[PathBuf],
        regent_home: &Path,
    ) -> io::Result<Self> {
        let mut locked = journal::lock(regent_home)?;
        // A held sibling workspace in a labelled home keeps its own label.
        label_denied(denied, listable)?;
        open_again(once_closed);
        program_parts::open(denied);
        let mut grants = Self {
            home: regent_home.to_path_buf(),
            holder: Holder::mine(),
            held: Vec::new(),
        };
        let mut hold = |root: &PathBuf, of: Of, sid_text: &str, sid: &Sid| -> io::Result<()> {
            // One that two sandboxes use says no to neither.
            let used = |e: &journal::Entry| {
                e.path == *root && e.sid != sid_text && e.holders.iter().any(Holder::alive)
            };
            let marks = match locked.journal.grants.iter().any(used) {
                true => Marks::gone()?,
                false => Marks::others(of, sid_text)?,
            };
            let entry = locked.journal.entry(root, sid_text);
            entry.holders.retain(Holder::alive);
            let first = entry.holders.is_empty();
            let cache = regent_home.join("sandbox-cache");
            entry.workspace = matches!(of, Of::Workspace) && !root.starts_with(cache);
            entry.holders.push(grants.holder);
            grants.held.push((root.clone(), sid_text.to_string()));
            // Recorded before the grant, so a crash mid-walk is swept.
            locked.save()?;
            match first {
                true => {
                    let its = marks.entries().chain([(sid, MODIFY, GRANT_ACCESS)]);
                    set(&wide(root), &its.collect::<Vec<_>>(), Some(WRITABLE_LABEL))
                }
                false => Ok(()),
            }
        };
        let held = writable.iter().try_for_each(|(of, sid_text, roots)| {
            let sid = Sid::parse(sid_text)?;
            let mut roots = roots.iter().filter(|p| p.exists());
            roots.try_for_each(|root| hold(root, *of, sid_text, &sid))
        });
        let held = held.and_then(|()| own_rights::keep_apart(&mut locked));
        drop(locked);
        // On an error, dropping `grants` releases what it holds.
        held.map(|()| grants)
    }

    /// Clears every grant in `regent_home`'s journal whose holders are all
    /// dead. Returns how many were cleared. Run once at deacon start.
    pub fn sweep(regent_home: &Path) -> io::Result<usize> {
        let mut locked = journal::lock(regent_home)?;
        let cleared = release(&mut locked.journal, |_| true, None);
        locked.save()?;
        Ok(cleared)
    }
}

impl Drop for Grants {
    fn drop(&mut self) {
        // A lock held past its wait leaves the grant to the next sweep.
        let mut locked = match journal::lock(&self.home) {
            Ok(locked) => locked,
            Err(e) => return tracing::warn!(error = %e, "sandbox: grants not released"),
        };
        let held = |e: &journal::Entry| self.held.iter().any(|(p, s)| *s == e.sid && *p == e.path);
        release(&mut locked.journal, held, Some(self.holder));
        let _ = locked.save();
    }
}

/// Drops `gone` (if any) and every dead holder from the entries `pick`
/// chooses, and undoes the grants left with no holder. Returns how many.
fn release(
    journal: &mut Journal,
    pick: impl Fn(&journal::Entry) -> bool,
    gone: Option<Holder>,
) -> usize {
    let mut undone = Vec::new();
    journal.grants.retain_mut(|e| {
        if !pick(e) {
            return true;
        }
        e.holders.retain(|h| Some(*h) != gone && h.alive());
        if !e.holders.is_empty() {
            return true;
        }
        own_rights::as_before(e.own_rights.as_deref().unwrap_or_default());
        undone.push((e.path.clone(), e.sid.clone()));
        false
    });
    for (path, sid) in &undone {
        // The target, computed: no ACE for the SID, and no label unless
        // another SID still holds the folder (a turn temp two sandboxes
        // share keeps the label the other one writes through).
        let shared = (journal.grants.iter()).any(|e| e.path.as_os_str().eq_ignore_ascii_case(path));
        let (Ok(sid), Ok(marks)) = (Sid::parse(sid), Marks::gone()) else {
            continue;
        };
        let mut its = vec![(&sid, MODIFY, REVOKE_ACCESS)];
        its.extend(marks.entries().filter(|_| !shared));
        let _ = set(&wide(path), &its, (!shared).then_some("S:"));
    }
    undone.len()
}

/// Sets the Medium no-read-up label where it is not already set; on a
/// `listable` folder for what is in it only, so the folder itself lists.
pub(super) fn label_denied(paths: &[PathBuf], listable: &[PathBuf]) -> io::Result<()> {
    let only = paths.iter().filter(|p| !listable.contains(p));
    for p in only.chain(listable).filter(|p| p.exists()) {
        let path = wide(p);
        let want = if listable.contains(p) {
            LISTABLE_DIR_LABEL
        } else if p.is_dir() {
            DENIED_DIR_LABEL
        } else {
            DENIED_FILE_LABEL
        };
        // `S:(ML;...)` minus the `S:`, so an `S:AI(...)` reading matches too.
        if !label_of(&path)?.contains(&want[2..]) {
            set(&path, &[], Some(want))?;
        }
    }
    Ok(())
}

/// Takes the denied label off folders an older Regent closed as a whole. Only
/// after [`label_denied`]: what stays closed in them has a label of its own by
/// then, which this leaves, so nothing is open in between. One that can't be
/// changed is no reason to have no sandbox.
fn open_again(folders: &[PathBuf]) {
    for p in folders.iter().filter(|p| p.exists()) {
        let path = wide(p);
        let opened =
            label_of(&path).and_then(|label| match label.contains(&DENIED_DIR_LABEL[2..]) {
                true => set(&path, &[], Some("S:")),
                false => Ok(()),
            });
        if let Err(error) = opened {
            tracing::warn!(%error, folder = %p.display(), "sandbox: a label was not taken off");
        }
    }
}

/// Takes the denied label off every path (the owner's "remove the labels").
pub(super) fn unlabel(paths: &[PathBuf]) -> io::Result<()> {
    for p in paths.iter().filter(|p| p.exists()) {
        let path = wide(p);
        let label = label_of(&path)?;
        if label.contains("NWNR;;;ME)") {
            set(&path, &[], Some("S:"))?;
        }
    }
    Ok(())
}
