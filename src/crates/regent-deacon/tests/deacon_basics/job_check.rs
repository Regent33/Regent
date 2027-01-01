//! A job is compared with what was asked before it counts as done: nine dragons in
//! a row changed Blender last and said "done" without another look, and nine
//! drawings that never began ended like the ones that worked (owner, 2026-12-31).

use crate::helpers::ScriptedProvider;
use crate::worker_rig::{Rig, tool, working};
use regent_providers::ChatResponse;
use serde_json::json;

fn says(text: &str) -> ChatResponse {
    ScriptedProvider::text_reply(text)
}

fn writes() -> ChatResponse {
    tool(
        "write_file",
        &json!({ "path": "tower.py", "content": "print('tower')" }),
    )
}

/// How the job ended: what the App is told, its row's state, and its report.
async fn ended(rig: &mut Rig) -> (String, String, String) {
    let news = rig.event("job.finished").await;
    let job = rig.sm.jobs().find(&rig.job).unwrap();
    let state = news["params"]["state"].as_str().unwrap().to_owned();
    (state, job.state, job.result.unwrap_or_default())
}

#[tokio::test]
async fn who_changed_something_last_is_sent_to_look_at_it() {
    let looks = tool("read_file", &json!({ "path": "tower.py" }));
    let steps = vec![writes(), says("done"), looks, says("the tower stands")];
    let mut rig = working(steps).await;
    rig.will_be_checked(&["MET: the file prints a tower"]);
    rig.go(4);
    let (told, state, report) = ended(&mut rig).await;
    let sent_back = rig.last_heard(2).1;
    assert!(sent_back.starts_with("[Goal check"), "{sent_back}");
    assert!(sent_back.contains("`write_file`"), "{sent_back}");
    assert_eq!((&*told, &*state), ("finished", "succeeded"));
    assert_eq!(report, "the tower stands");
}

/// Once: who still doesn't look is believed no more than before.
#[tokio::test]
async fn who_does_not_look_has_no_verified_result() {
    let mut rig = working(vec![writes(), says("done"), says("really done")]).await;
    rig.will_be_checked(&["MET: he says so"]);
    rig.go(3);
    let (told, state, _) = ended(&mut rig).await;
    assert_eq!((&*told, &*state), ("finished", "inconclusive"));
}

#[tokio::test]
async fn what_is_missing_is_done_before_it_counts_as_done() {
    let mut rig = working(vec![says("walls are up"), says("walls and roof")]).await;
    rig.will_be_checked(&["NOT MET: the roof", "MET: both are there"]);
    rig.go(2);
    let (told, state, report) = ended(&mut rig).await;
    let sent_back = rig.last_heard(1).1;
    assert!(sent_back.contains("Still missing: the roof"), "{sent_back}");
    assert!(sent_back.contains("whole job"), "{sent_back}");
    assert_eq!((&*told, &*state), ("finished", "succeeded"));
    assert_eq!(report, "walls and roof");
}

#[tokio::test]
async fn it_is_sent_back_twice_and_then_says_what_is_open() {
    let mut rig = working(vec![says("one"), says("two"), says("three")]).await;
    rig.will_be_checked(&["NOT MET: the roof"; 9]);
    rig.go(9);
    let (told, state, report) = ended(&mut rig).await;
    assert_eq!((&*told, &*state), ("stuck", "failed"));
    assert!(report.starts_with("three"), "{report}");
    assert!(report.ends_with("the roof"), "{report}");
}

/// "I couldn't draw it, screen sharing is off" counted like a drawing.
#[tokio::test]
async fn one_that_could_not_do_it_is_not_finished() {
    let mut rig = working(vec![says("I couldn't draw it")]).await;
    rig.will_be_checked(&["STUCK: screen sharing is off"]);
    rig.go(1);
    let (told, state, report) = ended(&mut rig).await;
    assert_eq!((&*told, &*state), ("stuck", "failed"));
    assert!(report.contains("screen sharing is off"), "{report}");
    let card = &rig.sm.kanban_list(None).unwrap()[0];
    assert_eq!(card.status, "blocked");
    assert_eq!(card.error.as_deref(), Some("screen sharing is off"));
}

/// A check that fails or can't be read is no reason to lose the work.
#[tokio::test]
async fn without_a_check_it_ends_as_before() {
    let mut rig = working(vec![says("the tower stands")]).await;
    rig.will_be_checked(&["hard to say"]);
    rig.go(1);
    let (told, state, report) = ended(&mut rig).await;
    assert_eq!((&*told, &*state), ("finished", "inconclusive"));
    assert_eq!(report, "the tower stands");
}

/// A turn with all its steps used up, each another one, and what it says then.
fn all_steps(name: &str, args: impl Fn(u32) -> serde_json::Value, says: &str) -> Vec<ChatResponse> {
    let steps = regent_agent::AgentConfig::default().max_iterations;
    let mut turn: Vec<_> = (0..steps).map(|n| tool(name, &args(n))).collect();
    turn.push(ScriptedProvider::text_reply(says));
    turn
}

/// A big job ended after 90 steps with "what remains" (found 2027-01-01).
#[tokio::test]
async fn one_that_ran_out_of_steps_goes_on_by_itself() {
    let note = |n| json!({ "path": format!("note{n}.md"), "content": "x" });
    let mut steps = all_steps("write_file", note, "half of it");
    let first = steps.len();
    steps.push(says("all of it"));
    let mut rig = working(steps).await;
    rig.will_be_checked(&["MET: every note is there"]);
    rig.go(first + 1);
    let (told, state, report) = ended(&mut rig).await;
    let went_on = rig.last_heard(first).1;
    assert!(went_on.contains("Go on exactly where"), "{went_on}");
    assert_eq!((&*told, &*state), ("finished", "succeeded"));
    assert_eq!(report, "all of it");
}

/// Three turns of nothing but looking: more of it would only cost.
#[tokio::test]
async fn one_that_gets_nowhere_is_not_kept_going() {
    let mut steps = Vec::new();
    for turn in 0..3 {
        let look = |n| json!({ "path": format!("{turn}-{n}.txt") });
        steps.extend(all_steps("read_file", look, &format!("turn {turn}")));
    }
    let calls = steps.len();
    let mut rig = working(steps).await;
    rig.will_be_checked(&["NOT MET: the roof"; 9]);
    rig.go(calls + 1);
    let (told, _, report) = ended(&mut rig).await;
    assert_eq!(told, "stuck");
    assert!(report.starts_with("turn 2"), "{report}");
    assert_eq!(rig.model.seen.lock().unwrap().len(), calls);
}
