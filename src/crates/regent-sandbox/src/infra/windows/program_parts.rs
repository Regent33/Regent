//! Browsers keep parts of their program in the folder of the profiles: Widevine,
//! which Netflix needs, or speech recognition. Their own low-integrity processes
//! load them, so those stay readable while everything else in there is closed.

use super::security::{label_of, set};
use super::spec::PROGRAM_DIR_LABEL;
use super::sys::wide;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const PROGRAMS: &[&str] = &["dll", "exe", "node"];
/// Where one of these lies, somebody's own things do.
const OWN: &[&str] = &["Preferences", "Login Data", "Cookies", "Local State"];
/// `WidevineCdm/<version>/_platform_specific/win_x64/` is three deep.
const DEEPEST: usize = 5;

/// Opens the program parts in the browser profiles among `closed`. One that
/// can't be opened is no reason to have no sandbox.
pub(super) fn open(closed: &[PathBuf]) {
    let browsers = closed.iter().filter(|p| p.ends_with("User Data"));
    for part in browsers.flat_map(|data| fs::read_dir(data).into_iter().flatten().flatten()) {
        let part = part.path();
        if part.is_dir()
            && holds(&part, DEEPEST) == (true, false)
            && let Err(error) = label(&part)
        {
            tracing::warn!(%error, part = %part.display(), "sandbox: a browser's part stays closed");
        }
    }
}

fn label(part: &Path) -> io::Result<()> {
    let path = wide(part);
    match label_of(&path)?.contains(&PROGRAM_DIR_LABEL[2..]) {
        true => Ok(()),
        false => set(&path, None, Some(PROGRAM_DIR_LABEL)),
    }
}

/// Whether there is a program in `dir`, and whether there is something of
/// somebody's own. Extensions bring programs into a profile too: that stays
/// closed. What can't be looked through counts as somebody's own.
fn holds(dir: &Path, deeper: usize) -> (bool, bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (false, true);
    };
    let (mut program, mut own) = (false, false);
    for entry in entries.flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        own |= OWN.iter().any(|o| name.eq_ignore_ascii_case(o));
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let below = match deeper {
                0 => (false, true),
                _ => holds(&path, deeper - 1),
            };
            (program, own) = (program | below.0, own | below.1);
        } else {
            let kind = path.extension().and_then(|e| e.to_str());
            program |= kind.is_some_and(|k| PROGRAMS.iter().any(|p| k.eq_ignore_ascii_case(p)));
        }
        if own {
            break;
        }
    }
    (program, own)
}
