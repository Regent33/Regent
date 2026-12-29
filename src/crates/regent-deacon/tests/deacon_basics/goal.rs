//! `/goal`: turns follow each other until the check says the goal is met, the
//! user is needed, the turns are used up, or the user presses stop.

use crate::chat_rig::{Rig, rig};
use crate::helpers::ScriptedProvider;
use crate::worker_rig::a_step;
use regent_deacon::application::session_manager::GOAL_TURNS;
use regent_providers::ChatResponse;
use serde_json::json;
use std::sync::Arc;

fn replies(count: usize) -> Vec<ChatResponse> {
    let reply = |n| ScriptedProvider::text_reply(&format!("try {n}"));
    (1..=count).map(reply).collect()
}

async fn reach(rig: &Rig) -> String {
    let chat = rig.chat().await;
    let turn = rig.sm.run_to_goal(&chat, "do it", None, Some("tests pass"));
    turn.await.unwrap()
}

fn states(rig: &mut Rig) -> Vec<String> {
    let events = rig.events("goal.progress");
    let text = |event: &serde_json::Value| format!("{}: {}", event["state"], event["note"]);
    events.iter().map(|e| text(e).replace('"', "")).collect()
}

#[tokio::test]
async fn the_work_goes_on_until_the_check_says_met() {
    let mut rig = rig(replies(2), &["NOT MET: two fail", "MET: all pass"]);
    rig.go(4);
    let chat = rig.chat().await;
    let goal = json!({ "session_id": chat.to_string(), "text": "/goal tests pass" });
    let answer = rig.rpc("prompt.submit", goal).await;
    assert_eq!(answer["result"]["reply"], "try 2", "{answer}");
    let progress = states(&mut rig);
    assert_eq!(progress, ["going_on: two fail", "met: all pass"]);

    // The check sees the work and can't act; the next turn hears what it said
    // as Regent's note, never as the user's words.
    let first = rig.heard(0);
    assert!(first.contains("The goal: tests pass"), "{first}");
    let seen = rig.model.seen.lock().unwrap().clone();
    assert!(seen[1].tools.is_empty());
    assert!(rig.heard(1).contains("try 1"));
    assert!(rig.heard(1).ends_with("The goal: tests pass"));
    let next = rig.heard(2);
    assert!(next.starts_with("[Goal check"), "{next}");
    assert!(next.contains("Still missing: two fail"), "{next}");
}

#[tokio::test]
async fn it_stops_when_only_the_user_can_go_on() {
    for check in ["STUCK: needs your password", "hmm, hard to say"] {
        let mut rig = rig(replies(2), &[check]);
        rig.go(2);
        assert_eq!(reach(&rig).await, "try 1");
        assert!(states(&mut rig)[0].starts_with("needs_you"), "{check}");
    }
}

#[tokio::test]
async fn it_never_works_for_ever() {
    let mut rig = rig(replies(20), &["NOT MET: no"; 20]);
    rig.go(40);
    assert_eq!(reach(&rig).await, format!("try {GOAL_TURNS}"));
    let progress = states(&mut rig);
    assert_eq!(progress.len(), GOAL_TURNS);
    assert_eq!(progress.last().unwrap(), "out_of_turns: no");
}

/// `/subgoal`: what the owner adds counts for the work and for the check, even
/// when the check was already looking at the goal without it.
#[tokio::test]
async fn what_the_user_adds_to_a_running_goal_counts() {
    let checks = ["MET: all pass", "MET: all pass, and the notes are there"];
    let mut rig = rig(replies(2), &checks);
    let chat = rig.chat().await;
    let add = json!({ "session_id": chat.to_string(), "text": "write the notes", "goal": true });
    let idle = rig.rpc("session.steer", add.clone()).await;
    assert_eq!(idle["result"]["heard"], false, "no goal yet: {idle}");

    let (sm, id) = (Arc::clone(&rig.sm), chat.clone());
    let goal = Some("tests pass");
    let work = tokio::spawn(async move { sm.run_to_goal(&id, "do it", None, goal).await });
    rig.asked().await;
    rig.go(1);
    rig.asked().await; // the check, which knows only the first goal
    let sent = rig.rpc("session.steer", add.clone()).await;
    assert_eq!(sent["result"]["heard"], true, "{sent}");
    rig.go(3);
    assert_eq!(work.await.unwrap().unwrap(), "try 2");

    let progress = states(&mut rig);
    assert!(progress[0].starts_with("going_on"), "{progress:?}");
    assert!(progress[1].starts_with("met"), "{progress:?}");
    for heard in [rig.heard(2), rig.heard(3)] {
        assert!(
            heard.contains("tests pass\nAlso: write the notes"),
            "{heard}"
        );
    }
    let over = rig.rpc("session.steer", add).await;
    assert_eq!(over["result"]["heard"], false, "the goal is over: {over}");
}

/// Added while a turn works: that turn hears it before its next step.
#[tokio::test]
async fn the_running_turn_hears_an_added_goal() {
    let rig = rig(vec![a_step(), replies(1).remove(0)], &["MET: done"]);
    let chat = rig.chat().await;
    let (sm, id) = (Arc::clone(&rig.sm), chat.clone());
    let work = tokio::spawn(async move { sm.run_to_goal(&id, "do it", None, Some("g")).await });
    rig.asked().await;
    assert!(rig.sm.add_to_goal(&chat, "write the notes").await.unwrap());
    rig.go(3);
    work.await.unwrap().unwrap();
    let heard = rig.heard(1);
    assert!(
        heard.ends_with("Added to the goal: write the notes"),
        "{heard}"
    );
    assert!(
        rig.heard(2).ends_with("g\nAlso: write the notes"),
        "{}",
        rig.heard(2)
    );
}

/// Stop pressed while the check is thinking ends the work there.
#[tokio::test]
async fn stop_works_during_the_check_too() {
    let rig = rig(replies(2), &["NOT MET: no"]);
    rig.go(1);
    let chat = rig.chat().await;
    let (sm, id) = (Arc::clone(&rig.sm), chat.clone());
    let work = tokio::spawn(async move { sm.run_to_goal(&id, "do it", None, Some("g")).await });
    rig.asked().await;
    rig.asked().await;
    assert!(rig.sm.interrupt(&chat).await);
    let stopped = work.await.unwrap().unwrap_err().to_string();
    assert!(stopped.to_lowercase().contains("interrupt"), "{stopped}");
    assert_eq!(rig.model.seen.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn a_goal_with_no_words_is_a_mistake() {
    let rig = rig(vec![], &[]);
    let chat = rig.chat().await;
    let empty = json!({ "session_id": chat.to_string(), "text": "/goal  " });
    let refused = rig.rpc("prompt.submit", empty).await;
    let why = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(why.starts_with("usage: /goal"), "{refused}");
}
