//! The card of work that a chat gave to a background job: all four cards of one
//! evening said "done" while every job behind them had got stuck (owner,
//! 2026-12-29).

use crate::helpers::ScriptedProvider;
use crate::worker_rig::{Rig, tool, working_after};
use regent_providers::ChatResponse;
use regent_store::KanbanTaskRow;
use serde_json::json;

/// As it was live: the card and the job in one answer.
fn card_and_job() -> ChatResponse {
    let card = json!({ "action": "create", "title": "The tower", "now": true });
    let job = json!({ "task": "build the tower", "label": "The tower" });
    let mut both = tool("kanban", &card);
    both.message
        .tool_calls
        .extend(tool("background_task", &job).message.tool_calls);
    both
}

fn cards(rig: &Rig) -> Vec<KanbanTaskRow> {
    rig.sm.kanban_list(None).unwrap()
}

#[tokio::test]
async fn the_card_waits_for_the_job_and_then_for_a_look() {
    let done = ScriptedProvider::text_reply("the tower stands");
    let mut rig = working_after(card_and_job(), vec![done]).await;
    let card = &cards(&rig)[0];
    assert_eq!(card.status, "in_progress", "the chat has only spoken");
    assert_eq!(card.job_id.as_deref(), Some(rig.job.as_str()));
    assert!(rig.last_heard(0).1.contains(&card.id), "it knows its card");
    rig.go(1);
    let news = rig.event("job.finished").await;
    assert_eq!(news["params"]["state"], "finished");
    let card = &cards(&rig)[0];
    assert_eq!(card.status, "in_review");
    assert_eq!(card.result.as_deref(), Some("the tower stands"));
}

#[tokio::test]
async fn a_job_that_got_stuck_leaves_a_blocked_card_that_says_why() {
    let again = json!({ "action": "create", "title": "The tower", "now": true });
    let mut rig = working_after(card_and_job(), vec![tool("kanban", &again)]).await;
    rig.go(1);
    rig.at_a_step().await;
    assert_eq!(cards(&rig).len(), 1, "no second card for the same work");
    let id = cards(&rig)[0].id.clone();
    let block = json!({ "action": "block", "id": id, "description": "Blender is closed" });
    let report = ScriptedProvider::text_reply("I couldn't build it");
    rig.then(vec![tool("kanban", &block), report]);
    rig.go(2);
    let news = rig.event("job.finished").await;
    assert_eq!(news["params"]["state"], "stuck");
    let card = &cards(&rig)[0];
    assert_eq!(card.status, "blocked");
    assert_eq!(card.error.as_deref(), Some("Blender is closed"));
    let job = rig.sm.jobs().find(&rig.job).unwrap();
    assert_eq!(
        job.state, "failed",
        "the chat isn't told that it may be done"
    );
}

/// The model filed no card for it, and the board showed nothing at all.
#[tokio::test]
async fn a_job_without_a_card_gets_one_and_is_no_stranger() {
    let task = json!({ "task": "build the tower", "label": "The tower" });
    let done = ScriptedProvider::text_reply("the tower stands");
    let mut rig = working_after(tool("background_task", &task), vec![done]).await;
    let card = &cards(&rig)[0];
    assert_eq!((&*card.title, &*card.status), ("The tower", "in_progress"));
    assert_eq!(card.job_id.as_deref(), Some(rig.job.as_str()));
    let job = [rig.job.clone()];
    assert!(rig.sm.jobs().may_be_from_outside(&job), "nobody knows yet");
    rig.go(1);
    rig.event("job.finished").await;
    assert_eq!(cards(&rig)[0].status, "in_review");
    assert!(!rig.sm.jobs().may_be_from_outside(&job), "it read nothing");
}

/// The next answer of the chat closed the card, whatever the job had said.
#[tokio::test]
async fn the_chats_next_turn_leaves_the_card_alone() {
    let rig = working_after(card_and_job(), vec![]).await;
    rig.sm
        .run_turn(&rig.chat, "how is it going?")
        .await
        .unwrap();
    assert_eq!(cards(&rig)[0].status, "in_progress");
}
