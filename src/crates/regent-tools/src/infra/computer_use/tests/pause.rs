//! The user takes the computer back in the middle of a task (fake backend,
//! eyes and front window; the keyboard and mouse are the real watcher's).
use super::*;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler};
use crate::domain::steps::Steps;
use crate::infra::computer_use::Action;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::rig::Rig;
use async_trait::async_trait;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const CLICK: &str = r#"{"action": "click", "x": 5, "y": 5}"#;
const TYPE: &str = r#"{"action": "type", "text": "Ana"}"#;

/// Allows everything, and gives `says` to the card, whose prompt it keeps.
struct Person {
    says: Option<Answer>,
    asked: AtomicU64,
}

#[async_trait]
impl ApprovalHandler for Person {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        ApprovalDecision::Approve
    }
    async fn request_structured(&self, card: &Questionnaire) -> QuestionnaireAnswer {
        regent_kernel::contracts::questionnaire::validate(card).unwrap();
        self.asked.fetch_add(1, Ordering::SeqCst);
        human::note_human_input();
        let answer = |a: &Answer| (card.questions[0].id.clone(), a.clone());
        QuestionnaireAnswer {
            questionnaire_id: card.id.clone(),
            answers: self.says.iter().map(answer).collect(),
            cancelled: self.says.is_none(),
        }
    }
}

fn picked(id: &str) -> Option<Answer> {
    Some(Answer::Selected {
        option_ids: vec![id.into()],
    })
}

fn said(words: &str) -> Option<Answer> {
    Some(Answer::Text { text: words.into() })
}

/// Hands on the keyboard until dropped.
struct Busy(tokio::task::JoinHandle<()>);
impl Drop for Busy {
    fn drop(&mut self) {
        self.0.abort();
    }
}
fn busy() -> Busy {
    Busy(tokio::spawn(async {
        loop {
            human::note_human_input();
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
    }))
}

/// A turn that has clicked once, then the user reaches for the keyboard and
/// opens their mail.
async fn taken_over(says: Option<Answer>) -> (Rig, Arc<Person>) {
    human::rearm();
    let mut rig = Rig::new(FakeEyes::new());
    let person = Arc::new(Person {
        says,
        asked: AtomicU64::new(0),
    });
    rig.user = person.clone();
    assert_eq!(rig.act(CLICK, &Steps::default()).await["ok"], true);
    rig.sent();
    tokio::time::sleep(Duration::from_millis(5)).await;
    human::note_human_input();
    rig.desk.window.store(2, Ordering::SeqCst);
    (rig, person)
}

// Owner, 2026-12-26: "it loops in that 'you want me to continue', it's too
// sensitive". A touch, or a look at another window, asks nothing at all.
#[tokio::test]
async fn once_they_let_go_he_carries_on_by_himself() {
    let _guard = human::TEST_INPUT.lock().await;
    for (window, back) in [(1, None), (2, Some(Action::FocusWindow { window_id: 1 }))] {
        let (rig, person) = taken_over(picked("stop")).await;
        rig.desk.window.store(window, Ordering::SeqCst);
        let reads = rig.reads();
        let out = rig.act(TYPE, &Steps::default()).await;
        assert_eq!(person.asked.load(Ordering::SeqCst), 0);
        assert_eq!(rig.sent(), back);
        assert!(
            out["not_done"].as_str().unwrap().contains("let go"),
            "{out}"
        );
        assert_eq!(out["vision"]["analysis"], "the Next page");
        assert_eq!(rig.reads(), reads + 1);
        rig.desk.window.store(1, Ordering::SeqCst);
        assert_eq!(rig.act(TYPE, &Steps::default()).await["ok"], true);
        assert_eq!(person.asked.load(Ordering::SeqCst), 0);
    }
}

// Ctrl + Alt is how one talks to Regent.
#[tokio::test]
async fn a_held_modifier_is_no_takeover() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    let rig = Rig::new(FakeEyes::new());
    assert_eq!(rig.act(CLICK, &Steps::default()).await["ok"], true);
    tokio::time::sleep(Duration::from_millis(5)).await;
    human::note_held_key();
    assert_eq!(rig.act(TYPE, &Steps::default()).await["ok"], true);
}

#[tokio::test]
async fn someone_who_keeps_using_the_computer_is_asked_whether_to_go_on() {
    let _guard = human::TEST_INPUT.lock().await;
    for says in [picked("go"), said("Yes, go on."), said("continue please")] {
        let (rig, person) = taken_over(says).await;
        let reads = rig.reads();
        let hands = busy();
        let out = rig.act(TYPE, &Steps::default()).await;
        assert_eq!(person.asked.load(Ordering::SeqCst), 1);
        // Not typed into their mail: back to the window of the task, a fresh
        // look, and the model plans the rest from that.
        assert_eq!(rig.sent(), Some(Action::FocusWindow { window_id: 1 }));
        assert!(out["not_done"].as_str().unwrap().contains("go on"), "{out}");
        assert_eq!(out["vision"]["analysis"], "the Next page");
        assert_eq!(rig.reads(), reads + 1);
        // It carries on without asking again.
        drop(hands);
        human::meant_for_regent();
        rig.desk.window.store(1, Ordering::SeqCst);
        assert_eq!(rig.act(TYPE, &Steps::default()).await["ok"], true);
        assert_eq!(person.asked.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn stop_and_silence_leave_the_computer_alone() {
    let _guard = human::TEST_INPUT.lock().await;
    for (says, told) in [
        (picked("stop"), "said stop"),
        (said("no, stop"), "said stop"),
        (None, "do not retry until they say so"),
    ] {
        let (rig, _) = taken_over(says).await;
        let reads = rig.reads();
        let _hands = busy();
        let out = rig.act(TYPE, &Steps::default()).await;
        assert!(out["not_done"].as_str().unwrap().contains(told), "{out}");
        assert_eq!(rig.sent(), None);
        assert_eq!(rig.reads(), reads);
    }
}

#[tokio::test]
async fn anything_else_they_answer_reaches_the_model_word_for_word() {
    let _guard = human::TEST_INPUT.lock().await;
    let (rig, _) = taken_over(said("use the other form instead")).await;
    let _hands = busy();
    let out = rig.act(TYPE, &Steps::default()).await;
    let why = out["not_done"].as_str().unwrap();
    assert!(why.contains("use the other form instead"), "{out}");
    assert_eq!(rig.sent(), None, "their window stays in front");
    assert_eq!(out["vision"]["analysis"], "the Next page");
}

#[tokio::test]
async fn what_they_did_before_asking_or_to_answer_a_card_is_no_takeover() {
    let _guard = human::TEST_INPUT.lock().await;
    // An earlier turn's click, then they typed the next question.
    let (rig, person) = taken_over(picked("go")).await;
    human::rearm();
    assert_eq!(rig.act(TYPE, &Steps::default()).await["ok"], true);
    tokio::time::sleep(Duration::from_millis(5)).await;
    human::note_human_input();
    human::meant_for_regent();
    assert_eq!(rig.act(TYPE, &Steps::default()).await["ok"], true);
    assert_eq!(person.asked.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_action_cut_short_is_finished_later_but_an_instant_command_never_is() {
    let _guard = human::TEST_INPUT.lock().await;
    for turn in [true, false] {
        human::rearm();
        let mut rig = Rig::new(FakeEyes::new());
        let person = Arc::new(Person {
            says: picked("stop"),
            asked: AtomicU64::new(0),
        });
        rig.user = person.clone();
        rig.backend.slow.store(true, Ordering::SeqCst);
        let ctx = rig.ctx();
        let ctx = if turn {
            ctx.with_steps(Steps::default())
        } else {
            ctx
        };
        let (out, ()) = tokio::join!(rig.run(TYPE, &ctx), async {
            tokio::time::sleep(Duration::from_millis(120)).await;
            human::note_human_input();
        });
        assert_eq!(person.asked.load(Ordering::SeqCst), 0);
        // Without a turn there is no model to tell: a plain failure.
        let key = if turn { "not_done" } else { "error" };
        assert!(out[key].is_string(), "{out}");
    }
}
