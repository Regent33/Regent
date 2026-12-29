//! One connection for a whole call, opened before it is needed: against a
//! stand-in on this computer, with no key of anyone's.
use super::stand_in::{Provider, StandIn};
use super::*;
use crate::infra::call_asr::listen;
use regent_speech::call_voices::call_listener;

fn hear() -> String {
    let groq = call_listener("groq").unwrap();
    listen(groq, "fixture", "m", None, b"RIFF").unwrap_or_else(|f| panic!("{}", f.why))
}

#[test]
fn turn_after_turn_is_heard_on_one_connection() {
    let there = StandIn::start(Provider::QUICK);
    for _ in 0..3 {
        assert_eq!(hear(), "Heard.");
    }
    assert_eq!(there.opened(), 1);
}

#[test]
fn a_connection_opened_early_is_the_one_used_and_carries_no_key() {
    let there = StandIn::start(Provider::QUICK);
    warm("groq");
    warm("groq");
    assert_eq!(*there.asked.lock().unwrap(), [("HEAD /".to_owned(), false)]);
    hear();
    warm("groq"); // still the same one
    let asked = there.asked.lock().unwrap().clone();
    let path = "POST /openai/v1/audio/transcriptions".to_owned();
    assert_eq!(asked[1..], [(path, true)]);
    assert_eq!(there.opened(), 1);
    warm("kokoro"); // speaks on this computer
    assert_eq!(there.opened(), 1);
}
