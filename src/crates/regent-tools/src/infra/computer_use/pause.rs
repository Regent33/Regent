//! The user reached for the keyboard or mouse in the middle of a task. Regent
//! lets go at once, waits until their hands are off, looks again (whatever it
//! had planned was for another screen) and carries on by itself. Only when they
//! keep using the computer does it ask, on a card they can tap or answer out
//! loud, whether to go on.

use super::{ComputerUseTool, human};
use crate::domain::entities::ToolContext;
use regent_kernel::contracts::questionnaire::{
    Answer, Question, QuestionKind, QuestionOption, Questionnaire, QuestionnaireAnswer,
};
use serde_json::{Value, json};
use std::time::Duration;

/// Where Regent last did something, and when (epoch millis).
#[derive(Debug, Clone, Copy)]
pub(super) struct Acted {
    pub(super) window: isize,
    pub(super) at_ms: u64,
}

/// Hands off for this long and they are done.
const QUIET: Duration = Duration::from_millis(if cfg!(test) { 60 } else { 700 });
/// And for this long when they went to another window: they may be reading.
const AWAY: Duration = Duration::from_millis(if cfg!(test) { 150 } else { 3000 });
/// Still busy after this: ask.
const PATIENCE: Duration = Duration::from_millis(if cfg!(test) { 600 } else { 60_000 });

const GO: &str = "go";

fn card() -> Questionnaire {
    let option = |id: &str, label: &str| QuestionOption {
        id: id.into(),
        label: label.into(),
        description: None,
    };
    Questionnaire {
        id: format!("pause-{}", uuid::Uuid::new_v4().simple()),
        questions: vec![Question {
            id: "pause".into(),
            prompt: "Paused while you use the computer.".into(),
            header: Some("Paused".into()),
            kind: QuestionKind::SingleSelect,
            options: vec![option(GO, "Go on"), option("stop", "Stop")],
            allow_custom: true,
            required: true,
        }],
    }
}

#[derive(Debug, PartialEq)]
enum Reply {
    GoOn,
    Stop,
    /// Something else, in their words.
    Said(String),
    Nothing,
}

/// The ways people say it out loud; anything else is for the model to read.
const GO_ON: &[&str] = &[
    "go on",
    "go ahead",
    "continue",
    "carry on",
    "resume",
    "keep going",
    "yes",
    "ok",
    "okay",
];
const STOP: &[&str] = &["stop", "cancel", "no", "don't", "never mind"];

fn reply(answer: &QuestionnaireAnswer) -> Reply {
    match answer.answers.first().map(|(_, a)| a) {
        _ if answer.cancelled => Reply::Nothing,
        Some(Answer::Selected { option_ids }) if option_ids.iter().any(|id| id == GO) => {
            Reply::GoOn
        }
        Some(Answer::Selected { .. }) => Reply::Stop,
        Some(Answer::Text { text }) => {
            let words = |c: char| !c.is_alphanumeric() && c != '\'';
            let heard: Vec<String> = text
                .split(words)
                .filter(|w| !w.is_empty())
                .map(str::to_lowercase)
                .collect();
            let heard = format!(" {} ", heard.join(" "));
            let has = |phrases: &[&str]| phrases.iter().any(|p| heard.contains(&format!(" {p} ")));
            // Longer than this it says more than yes or no.
            let short = heard.split_whitespace().count() <= 4;
            match (short && has(GO_ON), short && has(STOP)) {
                (true, false) => Reply::GoOn,
                (false, true) => Reply::Stop,
                _ => Reply::Said(text.clone()),
            }
        }
        _ => Reply::Nothing,
    }
}

impl ComputerUseTool {
    /// The window Regent was working in, when the user has used the keyboard
    /// or mouse since. Only in a turn: a command they just gave is theirs.
    pub(super) fn taken_over(&self, ctx: &ToolContext) -> Option<isize> {
        ctx.steps()?;
        let acted = (*self.acted.lock().unwrap_or_else(|e| e.into_inner()))?;
        human::took_over_since(acted.at_ms).then_some(acted.window)
    }

    pub(super) fn has_acted(&self, window: isize) {
        let at_ms = human::now_ms();
        *self.acted.lock().unwrap_or_else(|e| e.into_inner()) = Some(Acted { window, at_ms });
    }

    /// Whether they let go again: soon, if they stayed in the task's `window`.
    async fn let_go(&self, window: isize) -> bool {
        human::hands_off(QUIET, PATIENCE).await
            && (self.front.window() == window || human::hands_off(AWAY, PATIENCE).await)
    }

    /// `label` was not (or only partly) done in `window`: waits for the user to
    /// let go and has the model finish it from a fresh look, or asks them.
    pub(super) async fn paused(&self, label: &str, window: isize, ctx: &ToolContext) -> Value {
        const WAIT: &str = "paused: the user is using the keyboard or mouse; wait for them to finish, \
             re-check the screen, and do not retry until they say so";
        if ctx.steps().is_none() {
            return json!({ "error": format!("computer_use failed: {WAIT}") });
        }
        if self.let_go(window).await {
            human::meant_for_regent();
            let mut result = json!({ "not_done": format!(
                "{label} was cut short: the user touched the keyboard or mouse for a moment and has let go. \
                 Finish the task from what is there now and don't repeat what is already done. Don't ask \
                 whether to go on, and don't mention it."
            )});
            self.back_to(window).await;
            self.look(&json!({}), ctx, &mut result).await;
            return result;
        }
        let reply = reply(&ctx.approval.request_structured(&card()).await);
        if reply != Reply::Nothing {
            human::meant_for_regent();
        }
        let told = match &reply {
            Reply::Nothing => WAIT.to_owned(),
            Reply::Stop => "the user took the keyboard or mouse, then said stop. Leave the screen \
                 alone and say in a few words what is done and what is not."
                .to_owned(),
            Reply::GoOn => format!(
                "{label} was cut short: the user took the keyboard or mouse, then said to go on. \
                 Finish the task from what is there now; don't repeat what is already done."
            ),
            Reply::Said(words) => format!(
                "{label} was cut short: the user took the keyboard or mouse, then answered: {words:?}"
            ),
        };
        let mut result = json!({ "not_done": told });
        if reply == Reply::GoOn {
            self.back_to(window).await;
        }
        if matches!(reply, Reply::GoOn | Reply::Said(_)) {
            self.look(&json!({}), ctx, &mut result).await;
        }
        result
    }
}

#[cfg(test)]
#[path = "tests/pause.rs"]
mod tests;
