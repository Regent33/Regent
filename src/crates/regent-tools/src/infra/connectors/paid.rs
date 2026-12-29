//! Connectors that make pictures, film or sound spend the owner's credits
//! there. No price comes with the call, so a person says yes first, also in
//! Auto mode: a page that Regent read could want a hundred films.

use super::Server;
use crate::domain::contracts::NOBODY_TO_ASK;
use crate::domain::entities::ToolContext;
use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

/// One yes is for this many things, or until the owner's next message.
const EACH_YES: usize = 12;

/// The name of the service, when it is one that spends. By its address, not by
/// what the owner calls it.
fn spends(server: &Server) -> Option<&'static str> {
    static LIST: OnceLock<Vec<(String, String)>> = OnceLock::new();
    let list = LIST.get_or_init(|| {
        let all = include_str!("../../../../../shared/contracts/mcpPresets.json");
        let all: Vec<Value> = serde_json::from_str(all).expect("built-in list");
        let paid = all.iter().filter(|preset| preset["spends"] == true);
        paid.filter_map(|p| Some((host(p["url"].as_str()?)?, p["label"].as_str()?.to_owned())))
            .collect()
    });
    let at = host(server.url.as_deref()?)?;
    let same = |theirs: &str| {
        at == theirs || (at.strip_suffix(theirs)).is_some_and(|rest| rest.ends_with('.'))
    };
    (list.iter().find(|(theirs, _)| same(theirs))).map(|(_, label)| label.as_str())
}

/// `mcp.kling.ai` and `kling.ai` are one service, and so are `api.elevenlabs.io`
/// and `api.us.elevenlabs.io`.
fn host(url: &str) -> Option<String> {
    let host = reqwest::Url::parse(url).ok()?.host_str()?.to_lowercase();
    Some(
        host.trim_start_matches("mcp.")
            .trim_start_matches("api.")
            .trim_start_matches("www.")
            .to_owned(),
    )
}

/// Tools that cost something and don't say so, by the program that offers them.
const KNOWN: &[(&str, &[&str])] = &[(
    "mcp-for-blender",
    &[
        "generate_3d",
        "generate_gaussian_world",
        "generate_image",
        "generate_video",
        "render_cloud",
    ],
)];

/// What the owner pays when a tool runs.
#[derive(Debug, PartialEq)]
pub(super) enum Paid {
    /// Credits at a service on the web, whichever of its tools it is.
    Service(&'static str),
    /// Something, for this one tool of a program or connector.
    Tool,
}

/// Whether running `tool` costs the owner something: by where it is, by what is
/// known of it, or because its description says so.
pub(super) fn by(server: &Server, tool: &str, about: &str) -> Option<Paid> {
    static SAYS_SO: OnceLock<Regex> = OnceLock::new();
    if let Some(service) = spends(server) {
        return Some(Paid::Service(service));
    }
    let program = server.command.as_deref().unwrap_or_default();
    let known = (KNOWN.iter()).any(|(at, tools)| program.contains(at) && tools.contains(&tool));
    let says = SAYS_SO.get_or_init(|| {
        let words = r"(?i)\b(uses?|costs?|spends?|consumes?|charges?|billed|paid from)\b[^.;]{0,40}\b(credits?|money)\b";
        Regex::new(words).expect("pattern")
    });
    (known || says.is_match(about)).then_some(Paid::Tool)
}

impl Paid {
    /// Asks, unless the owner said yes to the same for their last message.
    pub(super) async fn may_spend(
        &self,
        ctx: &ToolContext,
        tool: &str,
        detail: &str,
    ) -> Result<(), String> {
        let (what, why) = match self {
            Self::Service(name) => (*name, format!("it uses your {name} credits")),
            Self::Tool => (tool, "it costs money or credits".to_owned()),
        };
        if ctx.is_untrusted() {
            return Err(format!(
                "{what} spends the owner's credits, so it only runs in a session they started \
                 themselves."
            ));
        }
        if ctx.outside().spend_one(what) {
            return Ok(());
        }
        if !ctx.approval.can_ask_to_spend() {
            return Err(NOBODY_TO_ASK.to_owned());
        }
        let reason =
            format!("{why}. Yes is for up to {EACH_YES} things there, until your next message");
        let answer = ctx.approval.request_spend(tool, detail, &reason).await;
        if answer.denied() {
            return Err(answer.feedback().map_or_else(
                || "The user said no, so nothing was made and nothing was spent.".to_owned(),
                |why| format!("Nothing was made and nothing was spent: {why}"),
            ));
        }
        ctx.outside().may_spend(what, EACH_YES - 1);
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/paid.rs"]
mod tests;
