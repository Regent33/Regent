//! Exports of a Create project: HTML (self-contained), PDF (one page per
//! screen), PNG (a folder with one file per screen), a poster, a small preview
//! and every video format. An export first copies the project into a temporary
//! snapshot, so an edit made while it runs cannot change what it writes; where
//! it lands is `export_place`.

use super::export_pages as pages;
use super::export_place::{exports_dir, finish, placed, save, unused};
use super::export_walk::{prepare_walkthrough, thin_for_preview, to_preview};
use super::output::Partial;
use super::project::Project;
use super::render::render_progress;
use crate::domain::composition::{Composition, Kind};
use crate::domain::error::MediaError;
use crate::domain::export::ExportFormat;
use crate::infra::cdn_fetch::fetch_cdn;
use crate::infra::inline_html::inline_html;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectExport {
    Html,
    Pdf,
    Png,
    Poster,
    /// The whole film as a small file to look at: 1280 px, at most 150 frames
    /// (a mockup gives its first screen as a PNG).
    Preview,
    Video(ExportFormat),
}

/// Files and folders that are not part of what a page loads.
const NOT_COPIED: [&str; 6] = [
    super::project_actions::ARCHIVE,
    "exports",
    "versions",
    "poster.png",
    super::export_place::STILLS,
    "timeline.json",
];

/// Refuses a project folder that is itself a link or junction: its real
/// place must be its own name in its store's real folder (critic M4).
fn real_folder(dir: &Path) -> Result<(), MediaError> {
    let real = dir.canonicalize()?;
    let home = match (dir.parent(), dir.file_name()) {
        (Some(store), Some(name)) => store.canonicalize()?.join(name),
        _ => PathBuf::new(),
    };
    if real == home {
        return Ok(());
    }
    Err(MediaError::Invalid(format!(
        "{} is a link to another folder, not a project folder; it is not read",
        dir.display()
    )))
}

/// Copies `from` into `to`, leaving out symbolic links so nothing outside the
/// project can be read through the snapshot. At the top, `from` (the project
/// folder) must not be a link itself.
pub(super) fn copy_tree(from: &Path, to: &Path, top: bool) -> Result<(), MediaError> {
    if top {
        real_folder(from)?;
    }
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)?.flatten() {
        let name = entry.file_name();
        if top && NOT_COPIED.iter().any(|n| name == *n) {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &to.join(&name), false)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), to.join(&name))?;
        }
    }
    Ok(())
}

/// A name that is safe on every file system, from a screen's name.
fn file_stem(name: &str, taken: &[String]) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_ .".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let clean = clean.trim_matches(['.', ' ']).replace(' ', "-");
    let base = if clean.is_empty() {
        "screen".to_owned()
    } else {
        clean
    };
    (1..)
        .map(|n| {
            if n == 1 {
                base.clone()
            } else {
                format!("{base}-{n}")
            }
        })
        .find(|s| !taken.contains(s))
        .expect("a free name exists")
}

/// [`export_for`] in the owner's own session.
pub async fn export(
    project: &Project,
    what: ProjectExport,
    progress: impl Fn(f32),
) -> Result<Vec<PathBuf>, MediaError> {
    export_for(project, what, progress, false).await
}

/// What `what` makes of `project`, as it was when the call began. `progress`
/// gets 0.0 first, 1.0 last, and steps between for the slow kinds.
/// `untrusted` (a chat-platform session) renders in the one slot such
/// sessions share, never in the owner's two.
pub async fn export_for(
    project: &Project,
    what: ProjectExport,
    progress: impl Fn(f32),
    untrusted: bool,
) -> Result<Vec<PathBuf>, MediaError> {
    let snapshot = tempfile::tempdir()?;
    copy_tree(&project.dir, snapshot.path(), true)?;
    let dir = snapshot.path();
    let comp = Composition::load(dir)?;
    if matches!(what, ProjectExport::Video(_)) && comp.kind == Kind::Mockup {
        return Err(MediaError::Invalid(
            "a mockup has no video; use PNG or PDF".into(),
        ));
    }
    progress(0.0);
    let own = project.dir.as_path();
    let stem = format!(
        "{}-{}",
        project.slug,
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    );
    let paths = match what {
        ProjectExport::Html => {
            let html = std::fs::read_to_string(dir.join("index.html"))?;
            let page = inline_html(&html, dir, fetch_cdn).await?;
            vec![save(own, &format!("{stem}.html"), page.as_bytes())?]
        }
        ProjectExport::Pdf => {
            let pdf = pages::pdf(dir, &comp).await?;
            vec![save(own, &format!("{stem}.pdf"), &pdf)?]
        }
        // An export, never the project's own poster.png: that is made only
        // by a write, under its hold, so this can't land stale (critic M3).
        ProjectExport::Poster => {
            let (png, _) = pages::poster(dir, &comp).await?;
            vec![save(own, &format!("{stem}-poster.png"), &png)?]
        }
        // A folder per export, `exports/<stem>/<screen>.png` (critic M8).
        ProjectExport::Png => {
            let shots = pages::screens_png(dir, &comp, &progress).await?;
            let folder = Partial::beside(&exports_dir(own)?.join(&stem));
            std::fs::create_dir(folder.path())?;
            let mut names = Vec::new();
            for (screen, png) in shots {
                let name = file_stem(&screen, &names);
                std::fs::write(folder.path().join(format!("{name}.png")), png)?;
                names.push(name);
            }
            let kept = finish(own, folder)?;
            names
                .iter()
                .map(|n| kept.join(format!("{n}.png")))
                .collect()
        }
        ProjectExport::Video(fmt) => {
            if comp.kind == Kind::Prototype {
                prepare_walkthrough(dir, &comp)?;
            }
            let target = unused(&exports_dir(own)?, &stem, fmt.extension());
            vec![placed(
                own,
                render_progress(dir, fmt, &target, untrusted, &progress)
                    .await?
                    .path,
            )?]
        }
        ProjectExport::Preview => {
            preview(&project.slug, own, dir, &comp, untrusted, &progress).await?
        }
    };
    progress(1.0);
    Ok(paths)
}

/// `own` is the project folder, `dir` the snapshot being exported.
async fn preview(
    slug: &str,
    own: &Path,
    dir: &Path,
    comp: &Composition,
    untrusted: bool,
    progress: &impl Fn(f32),
) -> Result<Vec<PathBuf>, MediaError> {
    if comp.kind == Kind::Mockup {
        let (png, _) = pages::poster(dir, comp).await?;
        return Ok(vec![save(own, &format!("{slug}-preview.png"), &png)?]);
    }
    if comp.kind == Kind::Prototype {
        prepare_walkthrough(dir, comp)?;
    }
    thin_for_preview(dir)?;
    let scratch = tempfile::tempdir()?;
    let full = scratch.path().join("preview.mp4");
    let format = ExportFormat::parse("mp4", None)?;
    render_progress(dir, format, &full, untrusted, progress).await?;
    let partial = Partial::beside(&exports_dir(own)?.join(format!("{slug}-preview.mp4")));
    progress(0.95);
    to_preview(&full, comp, partial.path()).await?;
    Ok(vec![finish(own, partial)?])
}

#[cfg(test)]
#[path = "tests/export_gaps.rs"]
mod gap_tests;
#[cfg(test)]
#[path = "tests/export_project_pages.rs"]
mod page_tests;
#[cfg(test)]
#[path = "tests/export_project.rs"]
pub(crate) mod tests;
