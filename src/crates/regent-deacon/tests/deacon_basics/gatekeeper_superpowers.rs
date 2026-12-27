//! Part B: Jev decides when `using-superpowers` joins a turn. A yes under
//! `gatekeeper.decisions.superpowers.mode: on` puts the skill into the
//! session's next model request as a context note; shadow records only; the
//! turn never waits, and an answer after the turn ended injects nothing.

use crate::superpowers_rig::{BUILD, NOTE_HEAD, note_slot, rig, text, tool_call, turn};
use regent_gatekeeper::Mode;
use std::sync::atomic::Ordering;
use std::time::Duration;

fn build_script() -> Vec<regent_providers::ChatResponse> {
    vec![tool_call(), text("done"), text("t1"), text("t2")]
}

#[tokio::test]
async fn a_yes_after_round_one_goes_in_before_the_next_round_as_a_request_note() {
    // Round 1 is sent at once and then waits 700 ms; Jev answers at 250 ms.
    let mut r = rig(Mode::On, build_script(), 700);
    r.jev.yes.store(true, Ordering::SeqCst);
    r.jev.delay_ms.store(250, Ordering::SeqCst);
    let sid = r.sm.create_session().await.unwrap().to_string();

    turn(&mut r, &sid, BUILD).await;

    let seen = r.requests();
    assert_eq!(note_slot(&seen[0]), None, "Jev answers after round 1 left");
    assert!(note_slot(&seen[1]).is_some(), "round 2 carries the skill");
    let note = seen[1][note_slot(&seen[1]).unwrap()].content.clone();
    let note = note.unwrap();
    assert!(
        note.contains("Invoke relevant or requested skills"),
        "{note}"
    );
    assert_eq!(r.jev.inner.calls.load(Ordering::SeqCst), 1, "one request");
    // Request-local: the stored conversation never has it.
    let id = regent_kernel::SessionId::from_string(sid.clone());
    for row in r.store().get_conversation(&id).unwrap() {
        let c = row.message.content.unwrap_or_default();
        assert!(!c.contains(NOTE_HEAD), "persisted: {c}");
    }
}

#[tokio::test]
async fn a_yes_before_round_one_sits_before_the_request_and_stays_there() {
    let mut r = rig(Mode::On, build_script(), 0);
    r.jev.yes.store(true, Ordering::SeqCst);
    let sid = r.sm.create_session().await.unwrap().to_string();

    turn(&mut r, &sid, BUILD).await;

    // Whether Jev beat the first request is a race; the skill is in round 2
    // either way, and where round 1 had it, round 2 has it in the same slot.
    let seen = r.requests();
    assert!(note_slot(&seen[1]).is_some(), "round 2 carries the skill");
    if let Some(early) = note_slot(&seen[0]) {
        assert_eq!(early, 0, "ahead of the user's request");
        assert_eq!(note_slot(&seen[1]), Some(early));
    }
}

#[tokio::test]
async fn shadow_records_the_yes_and_delivers_nothing() {
    let mut r = rig(Mode::Shadow, build_script(), 400);
    r.jev.yes.store(true, Ordering::SeqCst);
    let sid = r.sm.create_session().await.unwrap().to_string();

    turn(&mut r, &sid, BUILD).await;

    assert!(r.requests().iter().all(|m| note_slot(m).is_none()));
    let action = r.rows(1).await[0].action.clone().unwrap_or_default();
    assert!(action.contains("superpowers"), "ledger keeps it: {action}");
}

#[tokio::test]
async fn a_no_delivers_nothing() {
    let mut r = rig(Mode::On, build_script(), 400);
    let sid = r.sm.create_session().await.unwrap().to_string();

    turn(&mut r, &sid, "hello there").await;

    assert!(r.requests().iter().all(|m| note_slot(m).is_none()));
}

#[tokio::test]
async fn the_turn_never_waits_and_an_answer_after_it_ended_injects_nothing() {
    let mut r = rig(Mode::On, vec![text("one"), text("two"), text("t1")], 0);
    r.jev.yes.store(true, Ordering::SeqCst);
    r.jev.delay_ms.store(900, Ordering::SeqCst);
    let sid = r.sm.create_session().await.unwrap().to_string();

    let took = turn(&mut r, &sid, BUILD).await;
    assert!(
        took < Duration::from_millis(800),
        "waited for Jev: {took:?}"
    );

    // Let the late yes land, then take another turn: still no skill.
    assert_eq!(r.rows(1).await.len(), 1);
    tokio::time::sleep(Duration::from_millis(300)).await;
    turn(&mut r, &sid, "and now add a test").await;
    assert!(r.requests().iter().all(|m| note_slot(m).is_none()));
}
