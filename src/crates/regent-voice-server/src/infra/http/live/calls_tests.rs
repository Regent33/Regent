use super::super::{output::Output, wire};
use super::*;
use regent_speech::live;

/// Talked over, or after a long silence: the line is new, the call is not.
#[test]
fn a_new_line_is_told_what_was_said_before() {
    let (calls, with) = (Calls::default(), (String::new(), None));
    let cut_off = Output::default().said;
    calls.resume("s", &with, &cut_off);
    *cut_off.lock().unwrap() = ("And Paris?".into(), "Paris is".into());
    let (_, before) = calls.resume("s", &with, &Output::default().said);
    for id in ["gemini-live-1|1|", "gpt-live-1.2|1|"] {
        let choice = live::parse(id).unwrap().unwrap();
        let setup = wire::setup(&choice, &before, true).to_string();
        assert!(
            setup.contains("And Paris?") && setup.contains("Paris is"),
            "{id}"
        );
    }
}

/// Opened once while they speak, there for the turn, and gone after a while.
#[tokio::test]
async fn a_line_opened_early_is_the_turns() {
    let calls = Calls::default();
    let with: With = ("gemini".into(), Some(SystemTime::now()));
    let line = |_| -> Line { async { Err("a line") }.boxed() };
    let when = calls.open_early("s", with.clone(), line).unwrap();
    assert!(calls.open_early("s", with.clone(), line).is_none(), "once");
    let now = Output::default().said;
    let other: With = ("openai".into(), with.1);
    let (kept, _) = calls.resume("s", &with, &now);
    assert_eq!(kept.unwrap().await.err(), Some("a line"));

    let again = calls.open_early("s", with.clone(), line).unwrap();
    calls.hang_up("s", when);
    assert!(calls.open_early("s", with.clone(), line).is_none(), "newer");
    calls.hang_up("s", again);
    assert!(calls.open_early("s", with, line).is_some());
    assert!(calls.resume("s", &other, &now).0.is_none(), "another model");
}
