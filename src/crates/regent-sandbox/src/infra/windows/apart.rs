//! Keeps a sandbox out of what its restricting SIDs would let it into
//! (ADR-066). They hold the Administrators, whom most folders let write, so two
//! kinds of folders at a low level say no themselves:
//!
//! - one held for somebody else. Each token carries sixteen SIDs that spell a
//!   number of its workspace bit by bit, and sixteen for the sandbox itself. A
//!   held folder denies the sixteen that spell the opposite: whoever differs in
//!   one bit stays out. Two share a number once in 65,536;
//! - `LocalLow`, where games and other apps keep their things, and its twin in
//!   the registry. They deny [`ANY`], which every sandbox carries.
//!
//! No account has these SIDs, so they stop nobody else. Deleting isn't asked of
//! restricting SIDs at all, before ADR-066 neither: SECURITY.md says so.

use super::own_rights::{below, left_out};
use super::security::{Entry, dacl_of, set_on};
use super::spec::stable_hash;
use super::sys::{Sid, wide};
use crate::domain::paths::resolve_root;
use std::io;
use std::path::Path;
use windows_sys::Win32::Security::Authorization::{
    DENY_ACCESS, REVOKE_ACCESS, SE_FILE_OBJECT, SE_OBJECT_TYPE, SE_REGISTRY_KEY,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_APPEND_DATA, FILE_WRITE_ATTRIBUTES, FILE_WRITE_DATA, FILE_WRITE_EA,
};

pub(super) const ANY: &str = "S-1-5-21-1380404821-0-0-0";
const BITS: u32 = 16;
pub(super) const CHANGES: u32 =
    FILE_WRITE_DATA | FILE_APPEND_DATA | FILE_WRITE_EA | FILE_WRITE_ATTRIBUTES;

/// Whose number: a workspace's, or one sandbox's.
#[derive(Clone, Copy)]
pub(super) enum Of {
    Workspace = 1,
    Sandbox = 2,
}

fn bit(of: Of, at: u32, set: bool) -> String {
    format!("S-1-5-21-1380404821-{}-{at}-{}", of as u32, u32::from(set))
}

fn spelled(of: Of, sid: &str, other: bool) -> impl Iterator<Item = String> {
    let number = stable_hash(sid, 0);
    (0..BITS).map(move |at| bit(of, at, (number >> at & 1 == 1) != other))
}

/// What a sandbox's token carries, from its two SIDs.
pub(super) fn carried(workspace: &str, own: &str) -> Vec<String> {
    (spelled(Of::Workspace, workspace, false))
        .chain(spelled(Of::Sandbox, own, false))
        .chain([ANY.to_owned()])
        .collect()
}

/// The SIDs of a folder's entries, kept until they are set.
pub(super) struct Marks(Vec<Sid>, i32);

impl Marks {
    /// Says no to every sandbox but those with this SID.
    pub fn others(of: Of, sid: &str) -> io::Result<Self> {
        let sids: io::Result<_> = spelled(of, sid, true).map(|s| Sid::parse(&s)).collect();
        Ok(Self(sids?, DENY_ACCESS))
    }

    /// Takes all of them back.
    pub fn gone() -> io::Result<Self> {
        let all = [Of::Workspace, Of::Sandbox]
            .into_iter()
            .flat_map(|of| (0..BITS).flat_map(move |at| [bit(of, at, false), bit(of, at, true)]));
        let sids: io::Result<_> = all.map(|s| Sid::parse(&s)).collect();
        Ok(Self(sids?, REVOKE_ACCESS))
    }

    pub fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        self.0.iter().map(|sid| (sid, CHANGES, self.1))
    }
}

/// The registry's `LocalLow`.
const LOW_KEY: &str = r"CURRENT_USER\Software\AppDataLow";
/// KEY_SET_VALUE | KEY_CREATE_SUB_KEY | KEY_CREATE_LINK.
const KEY_CHANGES: u32 = 0x2 | 0x4 | 0x20;

/// Closes `LocalLow` to every sandbox, once and for good.
pub(super) fn close_low(folder: &Path) -> io::Result<()> {
    low(folder, true)
}

/// Takes that back: the owner's "remove the labels".
pub(super) fn open_low(folder: &Path) -> io::Result<()> {
    low(folder, false)
}

fn low(folder: &Path, closed: bool) -> io::Result<()> {
    let changed = mark(SE_FILE_OBJECT, &wide(folder), CHANGES, closed)?;
    // Once, like the folder: one that gets such an entry later isn't seen.
    for own in if changed { below(folder)? } else { Vec::new() } {
        left_out(&own, mark(SE_FILE_OBJECT, &wide(&own), CHANGES, closed));
    }
    // The registry is that of whoever runs Regent: never for a made-up home.
    match std::env::home_dir().is_some_and(|home| folder.starts_with(resolve_root(&home))) {
        true => mark(SE_REGISTRY_KEY, &wide(LOW_KEY), KEY_CHANGES, closed).map(drop),
        false => Ok(()),
    }
}

/// Whether that changed anything.
fn mark(kind: SE_OBJECT_TYPE, name: &[u16], what: u32, closed: bool) -> io::Result<bool> {
    let now = match dacl_of(kind, name) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        text => text?.contains(ANY),
    };
    if now == closed {
        return Ok(false);
    }
    let mode = if closed { DENY_ACCESS } else { REVOKE_ACCESS };
    let any = Sid::parse(ANY)?;
    set_on(kind, name, &[(&any, what, mode)], None).map(|()| true)
}

#[cfg(test)]
#[path = "tests/apart.rs"]
mod tests;
