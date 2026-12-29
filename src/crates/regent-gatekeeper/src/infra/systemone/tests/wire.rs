//! Golden wire tests — shapes from TypeSafe's API reference (2026-09-25).

use super::{MAX_RESPONSE_BYTES, build_request, parse_response};
use crate::domain::entities::answer::Answer;
use crate::domain::entities::question::{Question, QuestionSet};
use crate::domain::entities::safe_state::StateBuilder;
use serde_json::json;
use std::collections::BTreeMap;

fn questions() -> QuestionSet {
    let mut q = BTreeMap::new();
    q.insert(
        "tier".to_owned(),
        Question::Choice {
            instructions: "How much work does `user_message` ask for?".into(),
            criteria: [("quick", "A short reply"), ("main", "Needs tools")]
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .into(),
        },
    );
    q.insert(
        "risk".to_owned(),
        Question::Score {
            instructions: "How risky is `user_message`?".into(),
            criteria: vec!["harmless".into(), "needs care".into(), "risky".into()],
        },
    );
    q.insert(
        "greeting".to_owned(),
        Question::Noul {
            instructions: "`user_message` is a greeting".into(),
            criteria: None,
        },
    );
    QuestionSet {
        version: "wire_test@1",
        questions: q,
    }
}

const TYPESAFE_REPLY: &str = r#"{
  "model": "jev-1.13.0",
  "answers": {
    "tier": {"type": "choice", "choice": "quick",
             "probabilities": {"quick": 0.93, "main": 0.07}, "confidence": 0.86},
    "risk": {"type": "score", "score": 0, "legend": {"0": "harmless", "1": "needs care", "2": "risky"},
             "probabilities": {"0": 0.9, "1": 0.08, "2": 0.02}, "confidence": 0.85},
    "greeting": {"type": "noul", "noul": 0.97}
  },
  "usage": {"input_tokens": 392, "output_tokens": 0}
}"#;

#[test]
fn the_request_is_the_documented_shape() {
    let state = StateBuilder::new(512)
        .text("user_message", "hi there", 100)
        .build()
        .unwrap();
    let body = build_request("typesafe/jev-1.13", &state, &questions());
    assert_eq!(body["model"], "typesafe/jev-1.13");
    assert_eq!(body["state"], json!({"user_message": "hi there"}));
    assert_eq!(
        body["questions"]["greeting"],
        json!({"type": "noul", "instructions": "`user_message` is a greeting"})
    );
    assert_eq!(body["questions"]["risk"]["type"], "score");
    assert_eq!(
        body["questions"]["risk"]["criteria"],
        json!(["harmless", "needs care", "risky"])
    );
    assert_eq!(
        body["questions"]["tier"]["criteria"]["quick"],
        "A short reply"
    );
    assert_eq!(
        body.as_object().unwrap().len(),
        3,
        "nothing else rides along"
    );
}

#[test]
fn all_three_answer_types_parse() {
    let wire = parse_response(TYPESAFE_REPLY.as_bytes(), &questions()).unwrap();
    assert_eq!(wire.model, "jev-1.13.0");
    assert_eq!(wire.input_tokens, 392);
    assert_eq!(wire.cost_usd, None);
    assert!(
        matches!(&wire.answers["tier"], Answer::Choice { choice, confidence, .. } if choice == "quick" && *confidence == 0.86)
    );
    assert!(matches!(wire.answers["risk"], Answer::Score { score, .. } if score == 0.0));
    assert_eq!(wire.answers["greeting"], Answer::Noul { noul: 0.97 });
}

#[test]
fn openrouter_extras_are_read_when_present() {
    let mut reply: serde_json::Value = serde_json::from_str(TYPESAFE_REPLY).unwrap();
    reply["id"] = json!("gen-123");
    reply["provider"] = json!("TypeSafe");
    reply["model"] = json!("typesafe/jev-1.13");
    reply["usage"]["cost"] = json!(0.0000165);
    let wire = parse_response(reply.to_string().as_bytes(), &questions()).unwrap();
    assert_eq!(wire.model, "typesafe/jev-1.13");
    assert_eq!(wire.cost_usd, Some(0.0000165));
}

fn rejects(mutate: impl Fn(&mut serde_json::Value)) -> String {
    let mut reply: serde_json::Value = serde_json::from_str(TYPESAFE_REPLY).unwrap();
    mutate(&mut reply);
    parse_response(reply.to_string().as_bytes(), &questions()).unwrap_err()
}

#[test]
fn a_type_mismatch_rejects_the_whole_response() {
    let err = rejects(|r| {
        r["answers"]["greeting"] =
            json!({"type": "choice", "choice": "quick", "probabilities": {}, "confidence": 1.0})
    });
    assert!(err.contains("wrong type"), "{err}");
}

#[test]
fn a_missing_answer_rejects() {
    let err = rejects(|r| {
        r["answers"].as_object_mut().unwrap().remove("tier");
    });
    assert!(err.contains("no answer"), "{err}");
}

#[test]
fn an_option_that_was_not_offered_rejects() {
    // A hostile or confused endpoint can't name an action code never allowed.
    let err = rejects(|r| r["answers"]["tier"]["choice"] = json!("approve_everything"));
    assert!(err.contains("not offered"), "{err}");
    let err = rejects(|r| r["answers"]["tier"]["probabilities"]["delete_all"] = json!(0.5));
    assert!(err.contains("unknown option"), "{err}");
}

#[test]
fn out_of_range_numbers_reject() {
    for mutate in [
        (|r: &mut serde_json::Value| r["answers"]["greeting"]["noul"] = json!(1.2)) as fn(&mut _),
        |r| r["answers"]["tier"]["confidence"] = json!(-0.1),
        |r| r["answers"]["risk"]["score"] = json!(3),
        |r| r["answers"]["risk"]["probabilities"]["7"] = json!(0.1),
        |r| r["usage"]["cost"] = json!(-1.0),
    ] {
        rejects(mutate);
    }
}

#[test]
fn garbage_and_oversized_bodies_reject() {
    assert!(parse_response(b"<html>502 Bad Gateway</html>", &questions()).is_err());
    assert!(parse_response(b"", &questions()).is_err());
    let huge = vec![b' '; MAX_RESPONSE_BYTES + 1];
    assert!(
        parse_response(&huge, &questions())
            .unwrap_err()
            .contains("bytes")
    );
}

#[test]
fn unknown_fields_and_extra_answers_are_ignored() {
    let mut reply: serde_json::Value = serde_json::from_str(TYPESAFE_REPLY).unwrap();
    reply["answers"]["extra"] = json!({"type": "noul", "noul": 0.5});
    reply["surprise"] = json!(true);
    let wire = parse_response(reply.to_string().as_bytes(), &questions()).unwrap();
    assert_eq!(wire.answers.len(), 3);
}

#[test]
fn question_sets_are_checked_before_sending() {
    assert!(questions().validate().is_ok());
    let mut one_option = questions();
    one_option.questions.insert(
        "bad".into(),
        Question::Choice {
            instructions: "x".into(),
            criteria: [("only".to_owned(), "x".to_owned())].into(),
        },
    );
    assert!(one_option.validate().is_err());
    let empty = QuestionSet {
        version: "v",
        questions: BTreeMap::new(),
    };
    assert!(empty.validate().is_err());
}

/// Critic round 2 #12: serde's message quotes the offending value, and a 200
/// whose body echoes the request would put state text into the ledger's
/// `error` column and the warn log. Only the kind and position are kept.
#[test]
fn an_unreadable_reply_never_quotes_its_own_text() {
    let echo = r#"{"model":"jev-1.13.0","answers":"user_message: my password is SWORDFISH"}"#;
    let error = parse_response(echo.as_bytes(), &questions()).unwrap_err();
    assert!(!error.contains("SWORDFISH"), "{error}");
    assert!(error.starts_with("unreadable response"), "{error}");
}
