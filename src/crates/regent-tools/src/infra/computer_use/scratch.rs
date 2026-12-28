//! Where a screenshot goes before vision reads it.

use crate::domain::entities::ToolContext;

/// Backends write screenshots to the system temp folder, which a jailed
/// session (every Butler call) may not read; move the shot into the
/// session's scratch area so vision can. As is when there is none, or the
/// move fails (vision then reports the path problem itself).
///
/// Copied, never renamed: a renamed file keeps the temp folder's
/// permissions, while a copy takes the scratch area's own, which in a Regent
/// home no sandboxed command can read (sandbox critic r2 CR4).
pub(super) fn into_scratch(path: &str, ctx: &ToolContext) -> String {
    let (Some(dir), Some(name)) = (
        ctx.scratch_dir.as_ref(),
        std::path::Path::new(path).file_name(),
    ) else {
        return path.to_owned();
    };
    let dest = dir.join(name);
    let moved = std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::copy(path, &dest))
        .and_then(|_| std::fs::remove_file(path));
    if moved.is_ok() {
        prune(dir);
        dest.display().to_string()
    } else {
        path.to_owned()
    }
}

/// Where shots go when the session has no scratch area: a folder of Regent's
/// own, so `prune` never looks through (or deletes from) the system temp root.
pub(super) fn shots_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("regent-shots")
}

/// How many screen pictures a scratch folder keeps. They are the contents of
/// the owner's screen (a password field, a mail), so they do not pile up.
const KEEP: usize = 20;

/// Deletes all but the newest [`KEEP`] pictures `computer_use` wrote to
/// `dir` (`computer-use-*` from the look, `regent-shot-*` from a backend).
/// Best effort: a file that will not go is left, never an error.
pub(super) fn prune(dir: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut ours: Vec<_> = entries
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.starts_with("computer-use-") || name.starts_with("regent-shot-")
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    ours.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    for (_, path) in ours.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(path);
    }
}

/// The longest a screen read may hold up an answer. One takes 4-10 s; a
/// vision host that hung held a Regent anywhere turn on filler for up to
/// 120 s, then again when the model retried the look (live, 2026-12-17).
pub(super) const READ_LIMIT: std::time::Duration = std::time::Duration::from_secs(20);

/// `read`, stopped at `limit` with a reason the model can act on.
pub(super) async fn within(
    read: impl std::future::Future<Output = Result<String, String>>,
    limit: std::time::Duration,
) -> Result<String, String> {
    tokio::time::timeout(limit, read).await.unwrap_or_else(|_| {
        Err(format!(
            "the screen couldn't be read within {} s (the vision service is slow or down); \
             answer without it, say you couldn't see the screen, and don't look again now",
            limit.as_secs()
        ))
    })
}

/// The longest side the screen read sees. A 2560x1600 PNG took 3.8-10.1 s to
/// describe, the same shot at 1600 px 4.6-5.2 s, with the same file name and
/// line numbers read off it (measured 2026-10-20).
const READ_SIDE: u32 = 1600;

/// A copy of the screenshot sized for reading it, beside it: `<name>.read.jpg`.
/// The full-size shot stays for pointing, which works in its pixels. As is
/// when it is small enough already, or anything fails.
pub(super) fn for_reading(path: &str) -> String {
    let shrink = || -> Option<String> {
        let img = image::open(path).ok()?;
        if img.width().max(img.height()) <= READ_SIDE {
            return None;
        }
        let small = img.thumbnail(READ_SIDE, READ_SIDE).to_rgb8();
        let dest = std::path::Path::new(path).with_extension("read.jpg");
        let mut out = std::io::BufWriter::new(std::fs::File::create(&dest).ok()?);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85)
            .encode_image(&small)
            .ok()?;
        Some(dest.display().to_string())
    };
    shrink().unwrap_or_else(|| path.to_owned())
}

#[cfg(test)]
#[path = "tests/scratch.rs"]
mod tests;
