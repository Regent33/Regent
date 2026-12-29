//! Connectors that make pictures, film or sound spend the owner's credits
//! there. No price comes with the call, so a person says yes first, also in
//! Auto mode: a page that Regent read could want a hundred films.

use super::Server;
use crate::domain::contracts::NOBODY_TO_ASK;
use crate::domain::entities::ToolContext;
use serde_json::Value;
use std::sync::OnceLock;

/// One yes is for this many things, or until the owner's next message.
const EACH_YES: usize = 12;

/// The name of the service, when it is one that spends. By its address, not by
/// what the owner calls it.
pub(super) fn spends(server: &Server) -> Option<&'static str> {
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

/// Asks, unless the owner said yes to this service for their last message.
pub(super) async fn may_spend(
    ctx: &ToolContext,
    service: &'static str,
    tool: &str,
    detail: &str,
) -> Result<(), String> {
    if ctx.is_untrusted() {
        return Err(format!(
            "{service} spends the owner's credits, so it only runs in a session they started \
             themselves."
        ));
    }
    if ctx.outside().spend_one(service) {
        return Ok(());
    }
    if !ctx.approval.can_ask_to_spend() {
        return Err(NOBODY_TO_ASK.to_owned());
    }
    let reason = format!(
        "it uses your {service} credits. Yes is for up to {EACH_YES} things there, until your next \
         message"
    );
    let answer = ctx.approval.request_spend(tool, detail, &reason).await;
    if answer.denied() {
        return Err(answer.feedback().map_or_else(
            || "The user said no, so nothing was made and nothing was spent.".to_owned(),
            |why| format!("Nothing was made and nothing was spent: {why}"),
        ));
    }
    ctx.outside().may_spend(service, EACH_YES - 1);
    Ok(())
}

#[cfg(test)]
#[path = "tests/paid.rs"]
mod tests;
