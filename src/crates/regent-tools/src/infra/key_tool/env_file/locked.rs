//! Locking and unlocking the whole key file (`regent keys lock | unlock`), and
//! keeping it locked when a key is saved. The owner runs these from the CLI;
//! no tool and no RPC reaches them.

use super::locking::with_env_lock;
use super::publication::write_lines_checked;
use super::{mask, read_lines};
#[cfg(all(test, windows))]
use regent_kernel::key_lock::seal;
use regent_kernel::key_lock::{is_locked, is_setting, needs_master_key, open, seal_for};
use std::path::Path;

/// What one `lock` did. Names only, never a value.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct KeyFileChange {
    /// The keys that are locked now (after an unlock: that were opened).
    pub keys: Vec<String>,
    /// Regent's own settings, left readable.
    pub settings: Vec<String>,
    /// Comment lines that seem to hold a key (`# GROQ_API_KEY=…`), left as
    /// they are.
    pub commented: Vec<String>,
}

/// Locks every key in `path`; settings, comments and the order stay.
///
/// # Errors
/// Says what went wrong, with the file as it was.
pub fn lock_key_file(path: &Path) -> Result<KeyFileChange, String> {
    lock_with(path, seal_for)
}

fn lock_with(
    path: &Path,
    seal: impl Fn(&str, &str, bool) -> Result<String, String>,
) -> Result<KeyFileChange, String> {
    let depended = any_value(&read_lines(path)?, needs_master_key);
    rewrite(path, |name, value| {
        // Never report a value as locked that a lost master key can't open.
        if needs_master_key(value) {
            open(name, value)?;
        }
        if is_setting(name) || is_locked(value) {
            return Ok(value.to_owned());
        }
        seal(name, value, depended)
    })
}

fn any_value(lines: &[String], is: fn(&str) -> bool) -> bool {
    lines
        .iter()
        .any(|line| assignment(line).is_some_and(|(_, _, value)| is(value)))
}

/// Turns every locked value in `path` back into a plain one.
///
/// # Errors
/// Says what went wrong, with the file as it was: one value that can't be
/// opened stops the whole change.
pub fn unlock_key_file(path: &Path) -> Result<KeyFileChange, String> {
    rewrite(path, |name, value| open(name, value).map(Into::into))
}

/// `value` as `lines` keeps it: locked when that file is locked and `key` is a
/// key, else as given.
pub(super) fn as_kept(lines: &[String], key: &str, value: &str) -> Result<String, String> {
    // ponytail: "locked" means a locked value is in the file. Remove the last
    // key and the next one is saved plain; a marker line would remember it.
    let locked = any_value(lines, is_locked);
    if locked && !value.is_empty() && !is_setting(key) && !is_locked(value) {
        seal_for(key, value, any_value(lines, needs_master_key))
    } else {
        Ok(value.to_owned())
    }
}

/// The text the owner's CLI should write for `key` when it saves one itself,
/// or `None` when it is written as given.
///
/// # Errors
/// When the file can't be read or the system refuses.
pub fn locked_for_saving(path: &Path, key: &str, value: &str) -> Result<Option<String>, String> {
    let kept = as_kept(&read_lines(path)?, key, value)?;
    Ok((kept != value).then_some(kept))
}

/// What a list may show of a saved value: its last four characters, or that it
/// can't be opened.
pub(in crate::infra::key_tool) fn shown(name: &str, value: &str) -> String {
    open(name, value).map_or_else(
        |_| "locked, can't be opened here: enter it again".to_owned(),
        |plain| mask(&plain),
    )
}

/// `(before, name, value)` of an assignment, the value without the space and
/// quotes around it, `before` being everything up to it. `None` for a comment,
/// a blank line or an empty value.
fn assignment(line: &str) -> Option<(&str, &str, &str)> {
    if line.trim_start().starts_with('#') {
        return None;
    }
    let (name, rest) = line.split_once('=')?;
    let (name, value) = (name.trim(), rest.trim().trim_matches('"'));
    if name.is_empty() || value.is_empty() {
        return None;
    }
    // Only space and quotes come before the value, so its first match is it.
    let at = line.len() - rest.len() + rest.find(value)?;
    Some((&line[..at], name, value))
}

fn map_line(
    line: &str,
    change: &impl Fn(&str, &str) -> Result<String, String>,
) -> Result<String, String> {
    let Some((before, name, value)) = assignment(line) else {
        return Ok(line.to_owned());
    };
    let after = &line[before.len() + value.len()..];
    Ok(format!("{before}{}{after}", change(name, value)?))
}

fn rewrite(
    path: &Path,
    change: impl Fn(&str, &str) -> Result<String, String>,
) -> Result<KeyFileChange, String> {
    with_env_lock(path, || {
        let old = read_lines(path)?;
        let new = old
            .iter()
            .map(|line| map_line(line, &change))
            .collect::<Result<Vec<_>, _>>()?;
        if new != old {
            // Read back from the disk before it replaces the old file: every
            // line must open to exactly what the old one did.
            write_lines_checked(path, &new, |written| {
                let written = read_lines(written)?;
                let same = written.len() == old.len()
                    && old.iter().zip(&written).all(|(old, new)| {
                        old == new || matches!((opened(old), opened(new)), (Ok(a), Ok(b)) if a == b)
                    });
                same.then_some(())
                    .ok_or_else(|| "the new file did not read back the same".to_owned())
            })?;
        }
        Ok(summary(&old, &new))
    })
}

fn opened(line: &str) -> Result<String, String> {
    map_line(line, &|name, value| open(name, value).map(Into::into))
}

fn summary(old: &[String], new: &[String]) -> KeyFileChange {
    let mut out = KeyFileChange::default();
    for (old, new) in old.iter().zip(new) {
        if let Some((_, name, value)) = assignment(new) {
            if is_locked(value) || old != new {
                out.keys.push(name.to_owned());
            } else {
                out.settings.push(name.to_owned());
            }
        } else if let Some(comment) = new.trim_start().strip_prefix('#')
            && let Some((_, name, _)) = assignment(comment)
            && regent_kernel::child_env::is_key_name(name)
            && !name.contains(char::is_whitespace)
        {
            out.commented.push(name.to_owned());
        }
    }
    out
}

#[cfg(test)]
#[path = "../tests/locked.rs"]
mod tests;
