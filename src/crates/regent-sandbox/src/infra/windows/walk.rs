//! Listing the protected paths of a writable root by their metadata (sandbox
//! critic r2 CR2, I3, M3, M4). A sandboxed command shaped these trees, so
//! the walk is iterative and capped (depth, entries, bytes), never reads a
//! file, and never follows a link: a link is its target, compared as text.
//! One directory read returns every entry's size, write time and file ID.

use super::sys::{Handle, wide};
use crate::domain::defaults::git_data;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_BOTH_DIR_INFO,
    FILE_LIST_DIRECTORY, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    FileIdBothDirectoryInfo, FileIdBothDirectoryRestartInfo, GetFileInformationByHandleEx,
    OPEN_EXISTING,
};

/// What stood at one path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Node {
    Dir,
    /// A file's size, last write time and NTFS file ID: a replaced file has
    /// a new ID, and an in-place write is refused by its label.
    File {
        size: u64,
        mtime: i64,
        id: i64,
    },
    Link {
        target: PathBuf,
    },
    /// A protected path over a cap: never listed, always "changed".
    Over,
}

/// Paths relative to the writable root, joined with `/`.
pub(super) type Tree = BTreeMap<String, Node>;

const MAX_DEPTH: usize = 32;
const MAX_ENTRIES: usize = 20_000;
/// Logical sizes, so a sparse 100 GB file is over it.
const MAX_BYTES: u64 = 256 << 20;

/// `rel` under `root`, built name by name (a `\\?\` path takes no `/`).
pub(super) fn at(root: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(root.to_path_buf(), |p, n| p.join(n))
}

/// The protected paths among `names` (compared without case) in `root`,
/// each with everything under it. `Err` when `root` itself can't be read.
pub(super) fn walk(root: &Path, names: &[String]) -> io::Result<Tree> {
    let mut tree = Tree::new();
    for e in list(root)? {
        if names.iter().any(|n| n.eq_ignore_ascii_case(&e.name)) {
            unit(root, e, &mut tree);
        }
    }
    Ok(tree)
}

fn unit(root: &Path, top: Entry, tree: &mut Tree) {
    let git = top.name.eq_ignore_ascii_case(".git");
    let name = top.name.clone();
    let (mut found, mut bytes) = (Vec::new(), 0u64);
    let mut stack = vec![(name.clone(), top, 0usize)];
    while let Some((rel, e, depth)) = stack.pop() {
        let node = e.node(&at(root, &rel));
        if let Node::File { size, .. } = node {
            bytes += size;
        }
        let over = depth > MAX_DEPTH || found.len() + stack.len() >= MAX_ENTRIES;
        if over || bytes > MAX_BYTES {
            tree.insert(name, Node::Over);
            return;
        }
        if node == Node::Dir {
            let Ok(children) = list_at_most(&at(root, &rel), MAX_ENTRIES) else {
                tree.insert(name, Node::Over);
                return;
            };
            for c in children {
                let child = format!("{rel}/{}", c.name);
                let rest = child.split_once('/').map_or("", |(_, r)| r);
                if !(git && git_data(Path::new(rest))) {
                    stack.push((child, c, depth + 1));
                }
            }
        }
        found.push((rel, node));
    }
    tree.extend(found);
}

pub(super) struct Entry {
    pub name: String,
    attributes: u32,
    size: u64,
    mtime: i64,
    id: i64,
}

impl Entry {
    fn node(&self, path: &Path) -> Node {
        if self.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            let target = std::fs::read_link(path).unwrap_or_default();
            Node::Link { target }
        } else if self.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            Node::Dir
        } else {
            Node::File {
                size: self.size,
                mtime: self.mtime,
                id: self.id,
            }
        }
    }
}

/// `C:\x` as `\\?\C:\x`, so a deep path still opens.
pub(super) fn verbatim(p: &Path) -> PathBuf {
    let s = p.as_os_str().to_string_lossy();
    match s.strip_prefix(r"\\") {
        _ if s.starts_with(r"\\?\") => p.to_path_buf(),
        Some(unc) => PathBuf::from(format!(r"\\?\UNC\{unc}")),
        None => PathBuf::from(format!(r"\\?\{s}")),
    }
}

/// One folder's entries, without following it if it is a link.
pub(super) fn list(dir: &Path) -> io::Result<Vec<Entry>> {
    list_at_most(dir, usize::MAX)
}

/// [`list`], failing once there are more than `max` entries.
fn list_at_most(dir: &Path, max: usize) -> io::Result<Vec<Entry>> {
    let name = wide(verbatim(dir));
    // SAFETY: a NUL-terminated name; the handle is closed by `Handle`.
    let h = Handle(unsafe {
        CreateFileW(
            name.as_ptr(),
            FILE_LIST_DIRECTORY,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    });
    if h.0.is_null() || h.0 == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let mut out = Vec::new();
    let mut buf = vec![0u64; 8192];
    let mut class = FileIdBothDirectoryRestartInfo;
    loop {
        // SAFETY: the buffer is 64 KiB, 8-byte aligned, for this class.
        let ok =
            unsafe { GetFileInformationByHandleEx(h.0, class, buf.as_mut_ptr().cast(), 65536) };
        if ok == 0 {
            let e = io::Error::last_os_error();
            return match e.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                true => Ok(out),
                false => Err(e),
            };
        }
        class = FileIdBothDirectoryInfo;
        let mut off = 0usize;
        loop {
            // SAFETY: Windows filled a chain of records inside `buf`.
            let info = unsafe {
                &*buf
                    .as_ptr()
                    .cast::<u8>()
                    .add(off)
                    .cast::<FILE_ID_BOTH_DIR_INFO>()
            };
            let len = info.FileNameLength as usize / 2;
            // SAFETY: the name's UTF-16 units follow the record header.
            let units = unsafe { std::slice::from_raw_parts(info.FileName.as_ptr(), len) };
            let name = String::from_utf16_lossy(units);
            if name != "." && name != ".." {
                out.push(Entry {
                    name,
                    attributes: info.FileAttributes,
                    size: info.EndOfFile as u64,
                    mtime: info.LastWriteTime,
                    id: info.FileId,
                });
            }
            if out.len() > max {
                return Err(io::Error::other("too many entries"));
            }
            if info.NextEntryOffset == 0 {
                break;
            }
            off += info.NextEntryOffset as usize;
        }
    }
}
