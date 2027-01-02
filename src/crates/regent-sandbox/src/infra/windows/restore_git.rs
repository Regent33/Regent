//! What a command may change in a project's `.git`, and how each protected file
//! is marked. Split from `restore.rs` (file-size rule).

use super::restore::{Report, move_aside, same_bytes};
use super::security::{label_of, set};
use super::spec::PROTECTED_FILE_LABEL;
use super::store::{Manifest, Store};
use super::sys::wide;
use super::walk::{Node, Tree, at};
use crate::domain::defaults::repositories_in;
use crate::domain::git_settings::harmless;
use crate::infra::own_git::tame;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(super) const GIT: &str = ".git";
pub(super) const SETTINGS: &str = ".git/config";

pub(super) const NOT_THEIRS: Node = Node::File {
    size: u64::MAX,
    mtime: 0,
    id: -1,
};

/// Whether the repository's settings say something else than before.
pub(super) fn changed_settings(
    store: &Store,
    i: usize,
    root: &Path,
    want: &Tree,
    now: &Tree,
) -> bool {
    let both = want.contains_key(SETTINGS) && now.contains_key(SETTINGS);
    both && !same_bytes(&at(root, SETTINGS), &store.copy(i, SETTINGS)).unwrap_or(false)
}

/// Whether the repository's settings, changed by a command, can stay: a remote,
/// a name. They are then what is put back from now on.
pub(super) fn keep_settings(store: &Store, i: usize, root: &Path) -> bool {
    let (path, copy) = (at(root, SETTINGS), store.copy(i, SETTINGS));
    let (Ok(new), Ok(old)) = (fs::read_to_string(&path), fs::read_to_string(&copy)) else {
        return false;
    };
    harmless(&new, &old).is_ok() && fs::copy(&path, &copy).is_ok()
}

/// A protected file wears Medium no-write-up, so a Low command can't write
/// it in place (or reset its times): it can only replace it, which gives
/// it a new file ID. Git's settings wear none, and lose an older Regent's: on a
/// second drive nothing with that label can be replaced, so `git remote add`
/// was refused. They are compared word for word instead.
pub(super) fn label(path: &Path) -> io::Result<()> {
    if !path.ends_with(Path::new(GIT).join("config")) {
        return set(&wide(path), &[], Some(PROTECTED_FILE_LABEL));
    }
    match label_of(&wide(path))?.contains(&PROTECTED_FILE_LABEL[2..]) {
        true => set(&wide(path), &[], Some("S:")),
        false => Ok(()),
    }
}

/// Whether a repository that a command made can stay, without what could start
/// a program. What was taken out of it is named.
pub(super) fn tamed(git: &Path, aside: &[PathBuf; 2], r: &mut Report) -> bool {
    let done = (aside.iter()).find_map(|aside| tame(git, &aside.join("git")).ok());
    let gone = done.as_deref().unwrap_or_default();
    let named = gone
        .iter()
        .map(|what| format!("{what} of {}", git.display()));
    r.put_back.extend(named);
    done.is_some()
}

/// The same for those that came right below a folder while a command ran: an
/// editor looks for them there and asks git about each. Theirs, made meanwhile,
/// stay as they are if they start nothing.
pub(super) fn tame_those_below(m: &Manifest, displaced: &Path, stamp: &str, r: &mut Report) {
    let known = |git: &PathBuf| (m.roots.iter()).any(|(root, _)| git.parent() == Some(root));
    let whole = m.roots.iter().filter(|(_, names)| names.len() > 1);
    let new = whole.flat_map(|(root, _)| repositories_in(root));
    for (n, git) in new.filter(|git| !known(git)).enumerate() {
        let below = git.parent().unwrap_or(&git);
        let aside = [
            displaced.join(stamp).join(format!("below-{n}")),
            below.join(".regent-displaced").join(stamp),
        ];
        if tamed(&git, &aside, r) {
            continue;
        }
        match move_aside(&git, &aside[0].join("whole"), &aside[1].join("whole")) {
            Ok(()) => r.put_back.push(git.display().to_string()),
            Err(e) => r.failed.push(format!("{} ({e})", git.display())),
        }
    }
}
