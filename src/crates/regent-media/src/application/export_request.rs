//! What a tool or an RPC asks of a project: the words (`html`, `pdf`, `mp4`,
//! `preview`...) turned into a [`ProjectExport`], and the poster every write
//! makes, with what the page tried to load and how it keeps to its timeline.

use super::export_place::save_poster;
use super::export_project::{ProjectExport, copy_tree};
use super::project::Project;
use super::project_list::save_checks;
use super::timeline_check::poster_checked;
use crate::domain::composition::Composition;
use crate::domain::error::MediaError;
use crate::domain::export::ExportFormat;
use std::path::PathBuf;

pub const FORMATS: [&str; 8] = ["html", "pdf", "png", "poster", "mp4", "mov", "webm", "gif"];

impl ProjectExport {
    /// `format` is one of [`FORMATS`]; `codec` (h264|h265) only goes with mp4;
    /// `preset` is `"preview"` or nothing. A preview ignores the format.
    pub fn parse(
        format: &str,
        codec: Option<&str>,
        preset: Option<&str>,
    ) -> Result<Self, MediaError> {
        match preset.map(str::trim).filter(|p| !p.is_empty()) {
            Some("preview") => return Ok(Self::Preview),
            Some(other) => {
                return Err(MediaError::Invalid(format!(
                    "preset '{other}' must be \"preview\" or left out"
                )));
            }
            None => {}
        }
        let words = format.trim().to_ascii_lowercase();
        let plain = |what: Self| match codec {
            Some(_) => Err(MediaError::Invalid(
                "codec only applies to the mp4 format".into(),
            )),
            None => Ok(what),
        };
        match words.as_str() {
            "html" => plain(Self::Html),
            "pdf" => plain(Self::Pdf),
            "png" => plain(Self::Png),
            "poster" => plain(Self::Poster),
            "mp4" | "mov" | "webm" | "gif" => Ok(Self::Video(ExportFormat::parse(&words, codec)?)),
            other => Err(MediaError::Invalid(format!(
                "format '{other}' must be one of {}",
                FORMATS.join(", ")
            ))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PosterReport {
    pub path: PathBuf,
    /// URLs the page asked for that the lockdown refused.
    pub blocked: Vec<String>,
    /// Where a motion does not follow its timeline (it stands still for most
    /// of its length, or uses one-shot code), and which of a prototype's
    /// controls do nothing. Warnings, never failures.
    pub warnings: Vec<String>,
}

/// Renders the poster from a snapshot of the project and saves it as
/// `poster.png`; a motion's timeline is checked on the way. A page that
/// throws fails with the page's own message.
pub async fn make_poster(project: &Project) -> Result<PosterReport, MediaError> {
    let snapshot = tempfile::tempdir()?;
    copy_tree(&project.dir, snapshot.path(), true)?;
    let comp = Composition::load(snapshot.path())?;
    let checked = poster_checked(snapshot.path(), &comp).await?;
    let path = save_poster(&project.dir, &checked.png)?;
    // Kept for the Create page, which shows a note while they stand.
    save_checks(&project.dir, &checked.warnings)?;
    Ok(PosterReport {
        path,
        blocked: checked.blocked,
        warnings: checked.warnings,
    })
}

#[cfg(test)]
#[path = "tests/export_request.rs"]
mod tests;
