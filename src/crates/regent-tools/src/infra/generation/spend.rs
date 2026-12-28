//! Asking before money is spent, and asking which kind of video is meant.

use super::settings::Provider;
use crate::domain::contracts::NOBODY_TO_ASK;
use crate::domain::entities::ToolContext;
use regent_kernel::contracts::questionnaire::{
    Answer, Question, QuestionKind, QuestionOption, Questionnaire,
};

/// The refusal for a session from outside, and for one with nobody to ask (a
/// scheduled job), before any card and before any request. `free` costs no
/// money, so a job of the owner's own may go ahead.
pub(super) fn refuse_unattended(ctx: &ToolContext, tool: &str, free: bool) -> Result<(), String> {
    if ctx.is_untrusted() {
        let what = match free {
            true => "keeps the owner's graphics card busy or uses up their plan",
            false => "spends the owner's money",
        };
        return Err(format!(
            "{tool} {what}, so it only runs in a session they started themselves, in the App or \
             the CLI."
        ));
    }
    if !free && !ctx.approval.can_ask_to_spend() {
        return Err(NOBODY_TO_ASK.to_owned());
    }
    Ok(())
}

/// `what` names the model, the provider and the cost. Auto mode doesn't answer
/// this, unless it is free.
pub(super) async fn approve(
    ctx: &ToolContext,
    tool: &str,
    what: &str,
    provider: Provider,
) -> Result<(), String> {
    let name = provider.label();
    let decision = if provider.is_free() {
        let reason = match provider {
            Provider::ChatGpt => "it uses some of your plan's Codex limit".to_owned(),
            _ => format!("{name} may keep this computer busy for some minutes"),
        };
        ctx.approval.request(tool, what, &reason).await
    } else {
        let reason = format!("it is paid for with the {name} key saved in Regent");
        ctx.approval.request_spend(tool, what, &reason).await
    };
    if !decision.denied() {
        return Ok(());
    }
    Err(match decision.feedback() {
        Some(why) => format!("Nothing was made and nothing was spent: {why}"),
        None => "The user said no, so nothing was made and nothing was spent.".to_owned(),
    })
}

#[derive(Debug, PartialEq)]
pub(super) enum Which {
    Create,
    Ai,
}

/// "AI video or Regent Create?" Only picking one counts. `ai` is what the AI
/// video's option says: its price too, because a call reads out only that, and
/// picking it is also the yes to paying.
pub(super) async fn which(ctx: &ToolContext, ai: String, clip: &str) -> Result<Which, String> {
    let option = |id: &str, label: &str, description: String| QuestionOption {
        id: id.to_owned(),
        label: label.to_owned(),
        description: Some(description),
    };
    let create = "Animated on this computer from your words, pictures and logo. Exact text, easy \
                  to change later, up to 4K or see-through. Nothing extra to pay.";
    let card = Questionnaire {
        id: format!("which-{}", uuid::Uuid::new_v4().simple()),
        questions: vec![Question {
            id: "kind".to_owned(),
            prompt: "AI video or Regent Create?".to_owned(),
            header: Some("Video".to_owned()),
            kind: QuestionKind::SingleSelect,
            options: vec![
                option("create", "Regent Create", create.to_owned()),
                option("ai", &ai, format!("Footage made by a model: {clip}.")),
            ],
            allow_custom: true,
            required: true,
        }],
    };
    let answer = ctx.approval.request_structured(&card).await;
    match answer.get("kind") {
        _ if answer.cancelled => {}
        Some(Answer::Selected { option_ids }) if option_ids.len() == 1 => {
            match option_ids[0].as_str() {
                "create" => return Ok(Which::Create),
                "ai" => return Ok(Which::Ai),
                _ => {}
            }
        }
        Some(Answer::Text { text }) => {
            return Err(format!(
                "Nothing was made yet. The user answered: {text}. If that is the AI video, call \
                 this again without `ask_which`, and a card asks them about the price. If it is \
                 Regent Create, use create_project."
            ));
        }
        _ => {}
    }
    Err("The user didn't pick a kind of video, so nothing was made. Ask them which.".to_owned())
}
