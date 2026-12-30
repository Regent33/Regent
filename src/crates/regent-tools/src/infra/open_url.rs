//! `open_url` — open a website in the user's default browser (a bare domain is
//! upgraded to https first). URLs only: launching an arbitrary local path from
//! an unapproved, voice-reachable tool would be a foot-gun, so files go through
//! `reveal`/`terminal` (gated). The OS launcher [`open`] is shared with `play`.

use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::helper::helper;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "open_url".into(),
        description: "Open a website in the user's default browser — use this for 'pull up \
                      <site>', 'open <url>', 'go to <website>'. Accepts a full URL or a bare \
                      domain like 'facebook.com' (opened as https). Opens on the user's screen and \
                      returns immediately. (For a song or video use `play`; for a local file, \
                      computer_use open.)"
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "A website URL or bare domain, e.g. 'https://facebook.com' or 'facebook.com'."
                },
                "say": {"type": "string", "description": "Your whole answer, if this is all they asked."}
            },
            "required": ["target"]
        }),
        toolset: "web".into(),
    }
}

pub struct OpenUrlTool;

#[async_trait]
impl ToolExecutor for OpenUrlTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let target = args.get("target").and_then(Value::as_str).unwrap_or("");
        match normalize_url(target) {
            Some(url) => {
                if let Err(error) = crate::infra::net::refuse_own_key(&url) {
                    return Ok(tool_error_json(error));
                }
                if let Some(no) = refused(&url, ctx).await {
                    return Ok(tool_error_json(no));
                }
                open(&url);
                Ok(json!({ "opened": url }).to_string())
            }
            None => Ok(tool_error_json(
                "open_url takes a website URL or bare domain (e.g. 'facebook.com'); for a local \
                 file use computer_use, action open, with its path, and for a song or video use play",
            )),
        }
    }
}

/// Why `url` stays closed. A page the owner's browser opens in their own network
/// or on this computer meets their sign-ins, and one address can restart a
/// router, so once something from outside was read a person says yes to one the
/// owner didn't write. `web_fetch` never goes there.
/// ponytail: a site can still send its visitor on to such a page, or answer the
/// browser's own look-up differently; only the browser can stop that.
async fn refused(url: &str, ctx: &ToolContext) -> Option<String> {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return Some("this is not a web address a browser can open".into());
    };
    let from = ctx.outside().source().filter(|_| !typed(url, ctx))?;
    if !crate::infra::net::leads_home(&parsed).await {
        return None;
    }
    let reason = format!(
        "This opens a page in your own network or on this computer, with your sign-ins there. \
         Regent read {from}, and you didn't write this address."
    );
    let answer = ctx.ask_person("open_url", url, &reason).await;
    answer.denied().then(|| {
        let no = "the user did not allow opening an address in their own network";
        answer.feedback().unwrap_or(no).to_owned()
    })
}

/// Whether the owner wrote this very address in this conversation.
fn typed(url: &str, ctx: &ToolContext) -> bool {
    let bare = |address: &str| {
        let address = address.trim_end_matches('/').to_lowercase();
        let rest = address.split_once("://").map(|(_, rest)| rest.to_owned());
        rest.unwrap_or(address)
    };
    let url = bare(url);
    // The record passes over short numbers (`10.0.0.1`), so their last message
    // is looked at as well.
    let in_message = |message: String| {
        message
            .split(|c: char| c.is_whitespace() || "\"'()<>,;`".contains(c))
            .any(|word| bare(word.trim_matches(['.', ':', '!', '?'])) == url)
    };
    // The record compares a name without a dot by its words, not letter by
    // letter: `localhost` is enough for a first page there, not for a path.
    let whole = url.contains('.') || !url.contains(['/', '?', '#']);
    (whole && ctx.outside().source_of(&url).is_none())
        || ctx.outside().message().is_some_and(in_message)
}

/// Accept an http(s) URL as-is, upgrade a bare domain ("facebook.com") to
/// https, and reject everything else (other schemes, local paths, junk) — so an
/// unapproved, voice-reachable tool can never launch an arbitrary local program.
/// ponytail: URLs only; files go through the gated reveal/terminal path.
fn normalize_url(target: &str) -> Option<String> {
    let t = target.trim();
    // SECURITY: this tool is unapproved and voice-reachable, so `target` is
    // untrusted. It ends up inside `cmd /c start "" "<url>"` — a `"` would break
    // out of the quotes (command injection) and a `%` would trigger cmd env-var
    // expansion (info leak). Reject those, whitespace, and control chars up front
    // so only a clean URL ever reaches the launcher. (Rules out %-encoded URLs —
    // fine for a "pull up <site>" affordance.)
    if t.is_empty()
        || t.chars()
            .any(|c| c == '"' || c == '%' || c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        Some(t.to_owned())
    } else if !t.contains(':') && t.contains('.') {
        Some(format!("https://{t}"))
    } else {
        None
    }
}

/// Launch `url` in the OS default handler (the browser, for http/https). Shared
/// with the `play` tool. Fire-and-forget: a spawn error is ignored (nothing to
/// recover, and the caller already returned success to the model).
pub(crate) fn open(url: &str) {
    #[cfg(windows)]
    {
        // `explorer.exe <url>` mis-parses a query string (`?`/`&`) and opens a
        // FOLDER; `start` hands the URL to the default browser. raw_arg keeps it
        // quoted so an `&` isn't split as a cmd separator.
        use std::os::windows::process::CommandExt;
        let mut start = helper("cmd");
        start.raw_arg(format!("/c start \"\" \"{url}\""));
        let _ = start.spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = helper("open").arg(url).spawn();
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = helper("xdg-open").arg(url).spawn();
    }
}

#[cfg(test)]
#[path = "tests/open_url.rs"]
mod tests;
