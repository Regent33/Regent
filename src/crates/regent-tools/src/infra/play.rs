//! `play` — open a song's or video's own page on YouTube, by its name. A
//! *search* page doesn't play; the *watch* URL does. Resolve the public web
//! search payload natively, with yt-dlp as an optional compatibility fallback,
//! then open the watch URL.

use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::process::Command;

/// Cap each yt-dlp resolve so a stalled/throttled yt-dlp can't hang the whole
/// turn ("stuck on thinking"). On timeout we fall back to opening a search.
const RESOLVE_TIMEOUT_SECS: u64 = 15;

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "play".into(),
        // What it does, and not what YouTube does then: asked to "play" a
        // song, GPT-6.2 Sol said each time that it can't stream copyrighted
        // music, and it opened YouTube's pages gladly (owner, 2026-12-31).
        description: "Open a song's or video's page on YouTube in their browser, by its name; \
                      YouTube starts it there. For 'play', 'put on' or 'pull up <song>'. It is \
                      opening a web page: you stream or copy nothing and need no file."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Its name, e.g. 'AC/DC Thunderstruck'."
                },
                "say": {"type": "string", "description": "Your whole answer, if this is all they asked."}
            },
            "required": ["query"]
        }),
        toolset: "media".into(),
    }
}

pub struct PlayTool;

#[async_trait]
impl ToolExecutor for PlayTool {
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(query) = args
            .get("query")
            .and_then(Value::as_str)
            .filter(|q| !q.trim().is_empty())
        else {
            return Ok(tool_error_json("missing required parameter: query"));
        };
        if let Ok(Some((id, title))) = resolve_video(query).await {
            let url = format!("https://www.youtube.com/watch?v={id}&autoplay=1");
            crate::infra::open_url::open(&url);
            Ok(json!({ "playing": title, "url": url }).to_string())
        } else {
            // yt-dlp missing/failed → open a search so the user can pick.
            let url = format!(
                "https://www.youtube.com/results?search_query={}",
                url_encode(query)
            );
            crate::infra::open_url::open(&url);
            Ok(json!({
                "note": "couldn't resolve a playable result — opened a search instead",
                "url": url
            })
            .to_string())
        }
    }
}

/// Minimal percent-encoding for the search fallback query.
fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".to_owned(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
use resolve::pick_best;
pub(crate) use resolve::resolve_video;

mod resolve;
mod youtube;

#[cfg(test)]
#[path = "tests/play.rs"]
mod tests;
