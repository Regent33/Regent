//! `try_page`: Regent's own screen for the web pages it builds. It starts the
//! project's server, uses the page in a hidden browser like a person would, and
//! gets to see it. Nothing of it shows on the owner's screen.

use super::terminal::TerminalTool;
use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::{TerminalBackend, ToolExecutor};
use crate::domain::entities::ToolContext;
use crate::domain::paths::contained;
use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use regent_kernel::{Picture, RegentError, ToolDefinition, tool_error_json};
use regent_media::application::try_page::{Place, Step, Tried, try_page};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::TcpStream;

/// A server that builds first takes a while.
const STARTS: Duration = Duration::from_secs(60);
const LIMIT: Duration = Duration::from_secs(300);
const MOST_STEPS: usize = 60;

const STEPS: &str = "In this order, each an object with one of: {\"click\": what it says or a CSS \
    selector}, {\"type\": text} where the focus is, {\"press\": \"Enter\" or \"Control+z\"}, \
    {\"look\": \"name\"}, {\"run\": JavaScript, gives its value}, {\"wait\": ms}, {\"size\": [390, \
    844]}, {\"dark\": true}, {\"window\": 2} a second person's, {\"reload\": true}.";

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "try_page".into(),
        description: "Use a web page of this project in a browser of your own that the user \
                      doesn't see, and look at it. Starts the project's server, does the steps, \
                      stops both. You get the picture of each `look` (one is always taken at the \
                      end), what failed, errors from the console and how many ms each step took. \
                      It reaches that server alone, nothing else on this computer."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "page": {"type": "string", "description": "http://localhost:PORT/… of the server that `start` starts, or an .html file."},
                "start": {"type": "string", "description": "Command that starts the server on that port and stays."},
                "steps": {"type": "array", "maxItems": MOST_STEPS, "items": {"type": "object"}, "description": STEPS}
            },
            "required": ["page"]
        }),
        toolset: "code".into(),
    }
}

pub fn register(
    catalog: &mut ToolCatalog,
    backend: Arc<dyn TerminalBackend>,
) -> Result<(), RegentError> {
    let terminal = TerminalTool::with_backend(backend);
    catalog.register(definition(), Arc::new(TryPageTool { terminal }))
}

pub struct TryPageTool {
    terminal: TerminalTool,
}

#[async_trait]
impl ToolExecutor for TryPageTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let done = tokio::time::timeout(LIMIT, self.look(&args, ctx)).await;
        Ok(match done {
            Ok(Ok(tried)) => shown(tried, ctx).to_string(),
            Ok(Err(why)) => tool_error_json(why),
            Err(_) => tool_error_json(format!("stopped after {LIMIT:?}")),
        })
    }
}

impl TryPageTool {
    async fn look(&self, args: &Value, ctx: &ToolContext) -> Result<Tried, String> {
        let page = args["page"].as_str().unwrap_or_default().trim();
        let steps = steps(&args["steps"])?;
        let start = args["start"].as_str().filter(|s| !s.trim().is_empty());
        if !page.starts_with("http") {
            let place = file(page, ctx)?;
            return try_page(place, steps).await.map_err(|e| e.to_string());
        }
        let place = Place::server(page).ok_or(
            "`page` has to be http://localhost:PORT/…; for a page on the web use web_fetch",
        )?;
        let Place::Server { port, .. } = place else {
            return Err("`page` is no address of a server".to_owned());
        };
        let start =
            start.ok_or("`start`: the command that starts the server behind this address")?;
        if answers(port).await {
            return Err(format!(
                "something answers on port {port} already, and it may be the user's. Start yours \
                 on another port."
            ));
        }
        let run = json!({ "command": start, "timeout_secs": 600 });
        // It lives as long as this future: dropped, all that it started ends.
        let server = self.terminal.execute(run, ctx);
        tokio::pin!(server);
        let text = |said: Result<String, RegentError>| said.unwrap_or_else(|e| e.to_string());
        tokio::select! {
            said = &mut server => {
                let said = text(said);
                return Err(format!("the server ended before the page could be opened: {said}"));
            }
            up = up(port) => if !up {
                return Err(nobody(port));
            },
        }
        let trying = try_page(place, steps);
        tokio::pin!(trying);
        tokio::select! {
            tried = &mut trying => tried.map_err(|e| e.to_string()),
            said = &mut server => {
                let mut tried = trying.await.map_err(|e| e.to_string())?;
                let said = text(said);
                tried.opened.push(format!("the server ended while the page was used: {said}"));
                Ok(tried)
            }
        }
    }
}

fn nobody(port: u16) -> String {
    let linux = match cfg!(target_os = "linux") {
        true => {
            " In the Linux sandbox a server has a network of its own, and no browser outside gets \
              to it. Use the page as an .html file, or test the server with a script that runs in \
              the same command."
        }
        false => "",
    };
    format!("nothing answered on port {port} in {STARTS:?}. Does `start` use that port?{linux}")
}

fn steps(given: &Value) -> Result<Vec<Step>, String> {
    let all = given.as_array().cloned().unwrap_or_default();
    if all.len() > MOST_STEPS {
        return Err(format!("{MOST_STEPS} steps at most in one call"));
    }
    let read = |(n, step): (usize, Value)| {
        serde_json::from_value(step).map_err(|e| format!("step {}: {e}", n + 1))
    };
    all.into_iter().enumerate().map(read).collect()
}

/// A page that lies in the project as a file.
fn file(page: &str, ctx: &ToolContext) -> Result<Place, String> {
    let path = ctx.resolve(page).map_err(|e| e.to_string())?;
    let kind = path.extension().and_then(|kind| kind.to_str());
    if !kind.is_some_and(|kind| ["html", "htm"].contains(&kind.to_lowercase().as_str())) {
        return Err("`page` has to be an address on localhost or an .html file".to_owned());
    }
    if !path.is_file() {
        return Err(format!("there is no {}", path.display()));
    }
    let beside = path.parent().unwrap_or(&path).to_owned();
    let folder = contained(&ctx.cwd, &path).map_or(beside, |_| ctx.cwd.clone());
    Place::file(&path, folder).map_err(|e| e.to_string())
}

async fn answers(port: u16) -> bool {
    for host in ["127.0.0.1", "::1"] {
        let call = TcpStream::connect((host, port));
        if matches!(
            tokio::time::timeout(Duration::from_secs(1), call).await,
            Ok(Ok(_))
        ) {
            return true;
        }
    }
    false
}

async fn up(port: u16) -> bool {
    let wait = async {
        while !answers(port).await {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    };
    tokio::time::timeout(STARTS, wait).await.is_ok()
}

fn shown(tried: Tried, ctx: &ToolContext) -> Value {
    let mut said = json!({ "steps": tried.steps, "text": tried.text });
    if !tried.opened.is_empty() {
        said["when_it_opened"] = json!(tried.opened);
    }
    if !tried.picture.is_empty() {
        // For a model that gets no pictures: `vision_analyze` opens it.
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let name = format!("page-{}.jpg", now.map_or(0, |d| d.as_millis()));
        let kept = ctx.artifacts_dir.as_ref();
        let kept = kept.map(|dir| dir.join("looks").join(name));
        if let Some(kept) = kept.filter(|at| save(at, &tried.picture).is_ok()) {
            said["picture"] = json!(kept);
        }
        let picture = Picture::new("image/jpeg", B64.encode(&tried.picture), || true);
        ctx.outside().show(picture);
    }
    said
}

fn save(at: &Path, picture: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(at.parent().unwrap_or(at))?;
    std::fs::write(at, picture)
}

#[cfg(test)]
#[path = "tests/try_page.rs"]
mod tests;
