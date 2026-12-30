//! `show_media`: puts a picture, GIF, video or 3D model on the caller's screen
//! while Regent talks. The model says WHAT to show, never where it is: a link
//! from memory is usually dead, so the media is looked up here, in public
//! sources that need no key. The result travels the same road as `point_at`'s
//! (voice server → App), and a call that carries `say` is the whole answer.

use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::{Duration, Instant};

mod find;

/// Somebody is waiting for it, on a call in silence.
const TIMEOUT: Duration = Duration::from_secs(3);
/// The 3D site took the question and never answered it (2026-12-27): it isn't
/// asked again for this long.
const RESTS: Duration = Duration::from_secs(300);
static SILENT: Mutex<Option<Instant>> = Mutex::new(None);

/// A 3D model or, while that site doesn't answer, something that moves.
async fn model(query: &str) -> Result<Option<Value>, String> {
    let silent = *SILENT.lock().unwrap_or_else(|e| e.into_inner());
    if silent.is_none_or(|since| since.elapsed() > RESTS) {
        match find::model(query).await {
            Ok(found) => return Ok(found),
            Err(_) => {
                *SILENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
            }
        }
    }
    find::gif(query).await
}

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "show_media".into(),
        description: "Show the user a picture, GIF, video or 3D model of something. It looks the \
                      media up for you and, on a call, opens it on their screen at once. In text \
                      chat, put the returned url in your reply as a markdown image (a link for a \
                      video or model). Never guess a media link yourself."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "kind": {
                    "type": "string",
                    "enum": ["image", "gif", "video", "model"],
                    "description": "image (a photo or picture), gif (a short moving picture), \
                                    video (YouTube) or model (3D, they can turn it)."
                },
                "query": {
                    "type": "string",
                    "description": "What to show, in a few words: 'red panda', 'four stroke engine'."
                },
                "say": {
                    "type": "string",
                    "description": "On a call: your whole spoken answer, said as it appears."
                }
            },
            "required": ["kind", "query"]
        }),
        toolset: "media".into(),
    }
}

pub struct ShowMediaTool;

#[async_trait]
impl ToolExecutor for ShowMediaTool {
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        let text = |key| args.get(key).and_then(Value::as_str).unwrap_or("").trim();
        let (kind, query) = (text("kind"), text("query"));
        if query.is_empty() {
            return Ok(tool_error_json("missing required parameter: query"));
        }
        let found = match kind {
            "image" => find::image(query).await,
            "gif" => find::gif(query).await,
            "video" => find::video(query).await,
            "model" => model(query).await,
            _ => return Ok(tool_error_json("kind must be image, gif, video or model")),
        };
        Ok(match found {
            Ok(Some(media)) => json!({ "media": media }).to_string(),
            Ok(None) => tool_error_json(format!(
                "found no {kind} of \"{query}\". Say so, or try a shorter query or another kind"
            )),
            Err(e) => tool_error_json(format!("couldn't look up a {kind}: {e}")),
        })
    }
}

#[cfg(test)]
#[path = "tests/show_media.rs"]
mod tests;
