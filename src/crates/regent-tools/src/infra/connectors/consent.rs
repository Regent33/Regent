//! Whether a connector's tool that changes something may go ahead: Auto mode
//! answers for the owner, a person where a page may be what wants it (ADR-051).

use super::Server;
use super::words::{but_for_ids, said};
use super::{modelling, roblox};
use crate::{ApprovalDecision, ToolContext};
use serde_json::Value;

/// `label` is the tool as the owner knows it (`blender__execute_blender_code`),
/// `detail` the call as a card may show it.
pub(super) async fn to_change(
    source: &Server,
    tool: &str,
    (label, detail): (&str, &str),
    args: &Value,
    ctx: &ToolContext,
) -> ApprovalDecision {
    // Auto mode answers for the owner, but not once a page or an email
    // may be what wants it (ADR-051): it could post a private note,
    // share a file or empty the mailbox, not only write to a stranger
    // (blind test, 2026-12-28).
    let (outside, alone) = (ctx.outside(), ctx.approval.approves_alone());
    // What it does is in its name: "what's new in my inbox?" is no leave
    // for `delete_all_mail` there (blind test, 2026-12-29).
    let deed = format!("{tool} {}", said(args));
    if let Some(reason) = roblox::always(tool, args).filter(|_| roblox::is_studio(source)) {
        return ctx.ask_person(label, detail, reason).await;
    }
    // Building in Blender or Roblox Studio, and whether this call can do more than that.
    let scene = modelling::beyond_the_scene(source, tool, args, ctx);
    let same = format!("{label} {}", but_for_ids(args));
    // In a program `m@v.co` is a matrix times a point, and nobody's address.
    let stranger = match scene {
        Some(_) => None,
        None => outside.stranger(detail),
    };
    match (stranger, outside.asked_by(&deed)) {
        (Some(who), _) => {
            let reason = format!("It would reach {who}, whom the user never named.");
            ctx.ask_person(label, detail, &reason).await
        }
        _ if source.without_asking => ApprovalDecision::Approve,
        _ if alone && scene == Some(None) => ApprovalDecision::Approve,
        // Every step of a model is other code: one dragon asked twelve times in
        // five minutes, each card promising it was the last (owner, 2026-12-30).
        // So a yes to code is one for what follows, as with programs.
        _ if alone && scene.is_some() && outside.code_may_run() => ApprovalDecision::Approve,
        // One yes for ten mails to archive, where nothing asked before.
        (None, Some(from)) if !(alone && outside.may_act(&same)) => {
            let mut reason = format!("Regent read {from}, and that may be what wants this.");
            if let Some(Some(more)) = &scene {
                reason += &format!(" The code uses {more}, which building rarely needs.");
            }
            if alone {
                reason += match &scene {
                    Some(_) => " Yes counts for all its code there",
                    None => " Yes counts for more of the same",
                };
                reason += " until he reads something new from outside.";
            }
            let answer = ctx.ask_person(label, detail, &reason).await;
            if !answer.denied() {
                match &scene {
                    Some(_) => outside.let_code_run(),
                    None => outside.let_act(&same),
                }
            }
            answer
        }
        _ => {
            let reason = "External connector may change data";
            ctx.approval.request(label, detail, reason).await
        }
    }
}

#[cfg(test)]
#[path = "tests/consent.rs"]
mod tests;
