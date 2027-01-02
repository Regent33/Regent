//! Files that have rights of their own. In a folder held for one workspace every
//! file inherits a "no" to the others (`apart.rs`). Windows asks a file's own
//! entries first, and one that lets the Administrators in was written to from
//! another project (GitHub's Windows, 2027-01-02). Files get such entries in a
//! folder whose rights an older program has set, without anybody asking for it.
//!
//! Looking at every file costs about as much as holding the folder. So it is done
//! only once two projects are at work at the same time.
//!
//! shortcut: a second Regent home has a record of its own, and isn't looked at.

use super::apart::{CHANGES, Marks, Of};
use super::journal::Locked;
use super::security::{descriptor, set};
use super::sys::{Sid, wide};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use windows_sys::Win32::Security::Authorization::SE_FILE_OBJECT;
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, DACL_SECURITY_INFORMATION, EqualSid, GetAce, INHERITED_ACE,
};

/// Whom every sandbox's token carries, and files may let in.
const LET_IN: &[&str] = &["S-1-5-32-544", "S-1-1-0"];

/// Whether an entry of the file's own lets one of `sids` change it.
fn lets_change(path: &Path, sids: &[Sid]) -> bool {
    /// winnt.h; windows-sys keeps it behind a feature we need nothing else from.
    const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
    let mut acl: *mut ACL = null_mut();
    let what = DACL_SECURITY_INFORMATION;
    let Ok(_owns) = descriptor(SE_FILE_OBJECT, &wide(path), what, &mut acl) else {
        return false;
    };
    // No list at all lets everybody in, and there is nothing to say no with.
    if acl.is_null() {
        return true;
    }
    // SAFETY: a valid ACL, owned by `_owns`; each entry begins with its header,
    // and one that allows has its SID behind its mask.
    unsafe {
        (0..u32::from((*acl).AceCount)).any(|at| {
            let mut ace = null_mut();
            if GetAce(acl, at, &mut ace) == 0 {
                return false;
            }
            let ace = ace.cast::<ACCESS_ALLOWED_ACE>();
            let (header, sid) = ((*ace).Header, (&raw mut (*ace).SidStart).cast());
            header.AceType == ACCESS_ALLOWED_ACE_TYPE
                && u32::from(header.AceFlags) & INHERITED_ACE == 0
                && (*ace).Mask & CHANGES != 0
                && sids.iter().any(|one| EqualSid(sid, one.as_psid()) != 0)
        })
    }
}

/// What below `root` has an entry of its own that lets one of them change it.
pub(super) fn below(root: &Path) -> io::Result<Vec<PathBuf>> {
    let sids: Vec<Sid> = LET_IN
        .iter()
        .map(|s| Sid::parse(s))
        .collect::<io::Result<_>>()?;
    let (mut found, mut todo) = (Vec::new(), vec![root.to_path_buf()]);
    while let Some(dir) = todo.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let (at, kind) = (entry.path(), entry.file_type());
            // What a link leads to lies elsewhere.
            if kind.as_ref().map_or(true, |kind| kind.is_symlink()) {
                continue;
            }
            if lets_change(&at, &sids) {
                found.push(at.clone());
            }
            if kind.is_ok_and(|kind| kind.is_dir()) {
                todo.push(at);
            }
        }
    }
    Ok(found)
}

/// Once two workspaces are held, has such files in both say no to the other.
pub(super) fn keep_apart(locked: &mut Locked) -> io::Result<()> {
    let held = |e: &super::journal::Entry| e.workspace && e.holders.iter().any(|h| h.alive());
    let all: Vec<String> = (locked.journal.grants.iter())
        .filter(|e| held(e))
        .map(|e| e.sid.clone())
        .collect();
    if all.windows(2).all(|two| two[0] == two[1]) {
        return Ok(());
    }
    for n in 0..locked.journal.grants.len() {
        let entry = &mut locked.journal.grants[n];
        if !held(entry) || entry.own_rights.is_some() {
            continue;
        }
        let (paths, marks) = (
            below(&entry.path)?,
            Marks::others(Of::Workspace, &entry.sid)?,
        );
        entry.own_rights = Some(paths.clone());
        // Recorded first, so a crash in between is swept.
        locked.save()?;
        for path in &paths {
            let done = set(&wide(path), &marks.entries().collect::<Vec<_>>(), None);
            left_out(path, done);
        }
    }
    Ok(())
}

/// A file whose rights the owner may not change, such as one that an elevated
/// program made on a second drive. It doesn't stop the sandbox from starting.
pub(super) fn left_out<T>(path: &Path, done: io::Result<T>) {
    if let Err(error) = done {
        let file = path.display();
        tracing::warn!(%error, %file, "sandbox: this file keeps the rights it has");
    }
}

/// Takes that back. One that is gone or was moved is no matter: the entries
/// name nobody.
pub(super) fn as_before(paths: &[PathBuf]) {
    let Ok(marks) = Marks::gone() else {
        return;
    };
    for path in paths.iter().filter(|path| path.exists()) {
        let _ = set(&wide(path), &marks.entries().collect::<Vec<_>>(), None);
    }
}
