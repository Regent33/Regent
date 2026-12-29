//! Which file a `regent-create` request may read: one file inside one
//! project's folder, `$REGENT_HOME/artifacts/create/<slug>/`, and nothing else.
//!
//! The request path is `/<slug>/<file>`. It is percent-decoded, checked
//! segment by segment, then canonicalised, and the real path must sit inside
//! the project's real folder, so a symbolic link or junction that leads out is
//! refused even though its name looks harmless. The project folder itself must
//! be a real folder in the store, not a link to somewhere else.

use std::path::{Path, PathBuf};

const MAX_SLUG: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The request tried to leave the project, or is not a request we answer (403).
    Forbidden,
    /// There is no such project or file (404).
    NotFound,
}

fn valid_slug(slug: &str) -> bool {
    (1..=MAX_SLUG).contains(&slug.len())
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `%XX` decoding. A malformed escape is refused, never passed through.
pub(crate) fn decode(text: &str) -> Result<String, Refusal> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3).ok_or(Refusal::Forbidden)?;
            let hex = std::str::from_utf8(hex).map_err(|_| Refusal::Forbidden)?;
            out.push(u8::from_str_radix(hex, 16).map_err(|_| Refusal::Forbidden)?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| Refusal::Forbidden)
}

/// A file or folder name that cannot mean anything but itself on any system.
pub(crate) fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name
            .chars()
            .any(|c| matches!(c, '\\' | ':' | '\0') || c.is_control())
}

/// The project `uri_path` names and its file under `home`, or why not. Pure:
/// it reads the disk only to canonicalise.
pub(crate) fn resolve(home: &Path, uri_path: &str) -> Result<(String, PathBuf), Refusal> {
    let decoded = decode(uri_path)?;
    let rest = decoded.strip_prefix('/').unwrap_or(&decoded);
    let mut parts: Vec<&str> = rest.split('/').collect();
    // `/<slug>/` and `/<slug>` mean the page.
    if parts.last() == Some(&"") && parts.len() >= 2 {
        parts.pop();
    }
    let slug = parts[0];
    if !valid_slug(slug) {
        // Just `/` names nothing; `//x` is a doubled slash, which is never ours.
        return Err(if slug.is_empty() && parts.len() == 1 {
            Refusal::NotFound
        } else {
            Refusal::Forbidden
        });
    }
    let file: Vec<&str> = if parts.len() == 1 {
        vec!["index.html"]
    } else {
        parts[1..].to_vec()
    };
    if !file.iter().all(|p| plain_name(p)) {
        return Err(Refusal::Forbidden);
    }
    let store = home.join("artifacts").join("create");
    let project = store.join(slug);
    let root = project.canonicalize().map_err(|_| Refusal::NotFound)?;
    // The project folder must itself be real: a folder that is a link or
    // junction (out of the store, or into another project) would serve
    // whatever it points at (critic M4).
    let real_store = store.canonicalize().map_err(|_| Refusal::NotFound)?;
    if root != real_store.join(slug) {
        return Err(Refusal::Forbidden);
    }
    let real = file
        .iter()
        .fold(project, |p, name| p.join(name))
        .canonicalize()
        .map_err(|_| Refusal::NotFound)?;
    if !real.starts_with(&root) {
        return Err(Refusal::Forbidden);
    }
    if !real.is_file() {
        return Err(Refusal::NotFound);
    }
    Ok((slug.to_owned(), real))
}

#[cfg(test)]
#[path = "tests/create_path.rs"]
pub(crate) mod tests;
