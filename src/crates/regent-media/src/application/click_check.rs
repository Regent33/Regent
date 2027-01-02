//! A prototype's poster, then its controls tried out: every visible button and
//! in-page link is clicked once, and the model is told which do nothing, throw
//! or would load the page again. Like a motion's timeline check it is best
//! effort under a time limit: it only ever adds warnings, never fails a write.

use super::export_pages as pages;
use super::session::PageSession;
use super::timeline_check::Checked;
use crate::domain::composition::Composition;
use crate::domain::error::MediaError;
use serde::Deserialize;
use std::path::Path;
use std::time::Duration;

const CLICKS_JS: &str = include_str!("../infra/clicks.js");
const LIMIT: Duration = Duration::from_secs(5);
/// More names than this say no more to the model.
const NAMES: usize = 8;

#[derive(Default, Deserialize)]
struct Clicks {
    dead: Vec<String>,
    thrown: Vec<String>,
    reload: Vec<String>,
    dialogs: bool,
}

pub(super) async fn poster_clicked(dir: &Path, comp: &Composition) -> Result<Checked, MediaError> {
    let session = PageSession::open(dir, comp).await?;
    session.seek(0.0).await?;
    pages::check(&session)?;
    let (png, blocked) = (session.capture_png().await?, session.blocked());
    let clicks = tokio::time::timeout(LIMIT, session.eval(CLICKS_JS))
        .await
        .ok()
        .and_then(Result::ok)
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    Ok(Checked {
        png,
        blocked,
        warnings: warnings(clicks),
        ..Checked::default()
    })
}

fn listed(names: &[String]) -> String {
    let shown: Vec<_> = names
        .iter()
        .take(NAMES)
        .map(|n| format!("\"{n}\""))
        .collect();
    let more = names.len().saturating_sub(NAMES);
    let rest = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    shown.join(", ") + &rest
}

fn warnings(c: Clicks) -> Vec<String> {
    let mut out = Vec::new();
    if !c.dead.is_empty() {
        out.push(format!(
            "clicking these does nothing: {}. Make each do what it says, or take it out",
            listed(&c.dead)
        ));
    }
    if !c.thrown.is_empty() {
        out.push(format!("clicking these throws: {}", listed(&c.thrown)));
    }
    if !c.reload.is_empty() {
        out.push(format!(
            "these send a form nobody handles, which loads the page again: {}. Handle the \
             form's submit event and call preventDefault()",
            listed(&c.reload)
        ));
    }
    if c.dialogs {
        out.push(
            "alert(), confirm() and prompt() do not open in the preview: draw the message or the \
             question in the page"
                .into(),
        );
    }
    out
}

#[cfg(test)]
#[path = "tests/click_check.rs"]
mod tests;
