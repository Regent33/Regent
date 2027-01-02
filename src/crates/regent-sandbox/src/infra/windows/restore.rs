//! Comparing protected paths with the store, and acting on the difference
//! (sandbox critic r2 CR1, CR2, I3): `refresh` takes what changed while no
//! command ran into the store as the owner's; `restore` puts back what a
//! command changed. Both work from the metadata walk; bytes are read only to
//! confirm a file whose metadata changed, and nothing is ever deleted.

use super::restore_git::{
    GIT, NOT_THEIRS, SETTINGS, changed_settings, keep_settings, label, tamed,
};
use super::store::{Manifest, Store};
use super::walk::{Node, Tree, at, walk};
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Report {
    pub put_back: Vec<String>,
    pub failed: Vec<String>,
    /// The roots with something put back under their `.git`.
    pub git: Vec<PathBuf>,
    /// Whether the manifest changed (and must be saved).
    pub changed: bool,
}

/// Takes what changed since the store was written into it. `Err`: a path
/// can't be guarded (over a cap, unreadable), so the command must not start.
pub(super) fn refresh(store: &Store, m: &mut Manifest) -> Result<bool, String> {
    let mut changed = false;
    for (i, (root, names)) in m.roots.iter().enumerate() {
        let cant = |what: &str, e: &dyn std::fmt::Display| format!("{what}: {e}");
        let now = walk(root, names).map_err(|e| cant(&root.display().to_string(), &e))?;
        if let Some((rel, _)) = now.iter().find(|(_, n)| **n == Node::Over) {
            return Err(format!(
                "{} is too large or too deep for the sandbox to guard (20,000 entries, 256 MB, 32 \
                 levels). Move it out of the workspace, or run this command yourself.",
                at(root, rel).display()
            ));
        }
        if now.contains_key(SETTINGS) {
            label(&at(root, SETTINGS)).map_err(|e| cant("git's settings", &e))?;
        }
        let old = &m.trees[i];
        if now == *old {
            continue;
        }
        for (rel, node) in &now {
            if matches!(node, Node::File { .. }) && old.get(rel) != Some(node) {
                let (from, to) = (at(root, rel), store.copy(i, rel));
                let copied = to.parent().map_or(Ok(()), fs::create_dir_all);
                copied
                    .and_then(|()| fs::copy(&from, &to).map(drop))
                    .and_then(|()| label(&from))
                    .map_err(|e| cant(&format!("can't keep a copy of {}", from.display()), &e))?;
            }
        }
        for rel in old.keys().filter(|k| !now.contains_key(*k)) {
            let _ = fs::remove_file(store.copy(i, rel));
        }
        m.trees[i] = now;
        changed = true;
    }
    Ok(changed)
}

/// Puts back every protected path a command changed: what stands there
/// instead moves to `displaced/<stamp>/<root>/` (or to `.regent-displaced/
/// <stamp>` in the root, on another volume), then the store's copies go back.
pub(super) fn restore(store: &Store, m: &mut Manifest, displaced: &Path, stamp: &str) -> Report {
    let mut r = Report::default();
    for (i, (root, names)) in m.roots.iter().enumerate() {
        let want = &mut m.trees[i];
        let mut now = match walk(root, names) {
            Ok(now) => now,
            Err(e) => {
                r.failed.push(format!("{} ({e})", root.display()));
                continue;
            }
        };
        let aside = [
            displaced.join(stamp).join(i.to_string()),
            root.join(".regent-displaced").join(stamp),
        ];
        // Made by a command in a project that had none. It becomes the owner's
        // with the next command (`refresh`).
        let new = !want.contains_key(GIT) && now.contains_key(GIT);
        let stays = new && tamed(&root.join(GIT), &aside, &mut r);
        now.retain(|rel, _| !(stays && (rel == GIT || rel.starts_with(".git/"))));
        if changed_settings(store, i, root, want, &now) {
            match keep_settings(store, i, root) {
                true => want.extend(
                    now.get_key_value(SETTINGS)
                        .map(|(k, v)| (k.clone(), v.clone())),
                ),
                // Another time and number than any file has: it goes.
                false => drop(now.insert(SETTINGS.to_owned(), NOT_THEIRS)),
            }
            r.changed = true;
        }
        if now == *want {
            continue;
        }
        r.changed = true;
        let moved = move_unexpected(store, i, root, &now, want, &aside, &mut r);
        let now = match moved.is_empty() {
            true => now,
            false => walk(root, names).unwrap_or_default(),
        };
        let mut copied = Vec::new();
        for (rel, node) in want.iter() {
            if now.contains_key(rel) {
                continue;
            }
            let path = at(root, rel);
            let done = match node {
                Node::Dir => fs::create_dir(&path),
                Node::File { .. } => fs::copy(store.copy(i, rel), &path)
                    .map(drop)
                    .and_then(|()| label(&path)),
                Node::Link { target } => junction(&path, target),
                Node::Over => Ok(()),
            };
            match done {
                Ok(()) => {
                    copied.push(rel.clone());
                    note(&mut r, root, rel, &moved);
                }
                Err(e) => r.failed.push(format!("{} ({e})", path.display())),
            }
        }
        if copied.is_empty() {
            continue;
        }
        // What was copied back has a new file ID.
        let after = walk(root, names).unwrap_or_default();
        for rel in copied {
            if let Some(node) = after.get(&rel) {
                want.insert(rel, node.clone());
            }
        }
    }
    r
}

/// Moves aside each path that is not what the store holds (the topmost of
/// a changed subtree). A file with a new ID but the same bytes stays.
fn move_unexpected(
    store: &Store,
    i: usize,
    root: &Path,
    now: &Tree,
    want: &mut Tree,
    aside: &[PathBuf; 2],
    r: &mut Report,
) -> Vec<String> {
    let mut moved: Vec<String> = Vec::new();
    for (rel, node) in now {
        if moved.iter().any(|m| rel.starts_with(&format!("{m}/"))) || want.get(rel) == Some(node) {
            continue;
        }
        let path = at(root, rel);
        if let (Some(Node::File { size: a, .. }), Node::File { size: b, .. }) =
            (want.get(rel), node)
            && a == b
            && same_bytes(&path, &store.copy(i, rel)).unwrap_or(false)
            && label(&path).is_ok()
        {
            want.insert(rel.clone(), node.clone());
            continue;
        }
        match move_aside(&path, &at(&aside[0], rel), &at(&aside[1], rel)) {
            Ok(()) => {
                moved.push(rel.clone());
                note(r, root, rel, &[]);
            }
            Err(e) => r.failed.push(format!("{} ({e})", path.display())),
        }
    }
    moved
}

/// Names a put-back path once, by its topmost changed folder.
fn note(r: &mut Report, root: &Path, rel: &str, moved: &[String]) {
    let top = moved
        .iter()
        .find(|m| rel == m.as_str() || rel.starts_with(&format!("{m}/")))
        .map_or(rel, String::as_str);
    let shown = at(root, top).display().to_string();
    if !r.put_back.contains(&shown) {
        r.put_back.push(shown);
    }
    let first = top.split('/').next().unwrap_or_default();
    if first.eq_ignore_ascii_case(".git") && !r.git.iter().any(|g| g == root) {
        r.git.push(root.to_path_buf());
    }
}

/// A rename, never a copy (sandbox critic r2 M3): to `to` under the home,
/// else to `fallback` in the root (the home is on another volume).
pub(super) fn move_aside(from: &Path, to: &Path, fallback: &Path) -> io::Result<()> {
    let go = |to: &Path| {
        to.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::rename(from, to)
    };
    go(to).or_else(|_| go(fallback))
}

/// The owner's junction, made again (a junction needs no privilege).
fn junction(path: &Path, target: &Path) -> io::Result<()> {
    let out = regent_kernel::helper::helper("cmd")
        .raw_arg(format!(
            r#"/C mklink /J "{}" "{}""#,
            path.display(),
            target.display()
        ))
        .output()?;
    match out.status.success() {
        true => Ok(()),
        false => Err(io::Error::other(format!(
            "was a link to {}; mklink /J failed",
            target.display()
        ))),
    }
}

/// Compared in chunks: never a whole file in memory.
pub(super) fn same_bytes(a: &Path, b: &Path) -> io::Result<bool> {
    let (mut a, mut b) = (File::open(a)?, File::open(b)?);
    let (mut x, mut y) = (vec![0u8; 65536], vec![0u8; 65536]);
    loop {
        let n = a.read(&mut x)?;
        let mut got = 0;
        while got < n {
            match b.read(&mut y[got..n])? {
                0 => return Ok(false),
                k => got += k,
            }
        }
        if x[..n] != y[..n] {
            return Ok(false);
        }
        if n == 0 {
            return Ok(b.read(&mut y[..1])? == 0);
        }
    }
}
