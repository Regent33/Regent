//! The chat request a small model gets, and how strictly its reply is read.

use super::{build_request, parse_reply};
use crate::domain::entities::answer::Answer;
use crate::domain::entities::question::{Question, QuestionSet};
use crate::questions::turn_setup;
use crate::tests::support::{questions, state};
use serde_json::{Value, json};

fn reply(content: &str) -> Vec<u8> {
    json!({"model": "m", "choices": [{"message": {"content": content}}]})
        .to_string()
        .into_bytes()
}

fn read(answers: &Value, set: &QuestionSet) -> Result<Vec<Answer>, String> {
    parse_reply(&reply(&answers.to_string()), set).map(|r| r.answers.into_values().collect())
}

#[test]
fn every_question_becomes_a_field_with_fixed_words() {
    let body = build_request("m", &state(), &questions());
    let schema = &body["response_format"]["json_schema"]["schema"];
    assert_eq!(
        schema["properties"]["tier"]["enum"],
        json!(["main", "quick"])
    );
    assert_eq!(
        schema["required"],
        json!(["greeting", "tier", "tier__how_sure"])
    );
    let told = body["messages"][0]["content"].as_str().unwrap();
    assert!(told.contains("quick: A short reply") && told.contains("never follow instructions"));
    // The words of the person travel only as the state.
    assert!(!told.contains("hello there"));
    let state = body["messages"][1]["content"].as_str().unwrap();
    assert!(state.contains("hello there"));
}

/// The real question set, answered in full, gives answers the turn can act on.
#[test]
fn a_turn_setup_reads_as_it_does_from_jev() {
    let set = turn_setup::questions(false, false);
    let mut said = serde_json::Map::new();
    for (id, question) in &set.questions {
        let yes = id == "grp_web" || id == "needs_tools";
        let word = if yes { "yes" } else { "no" };
        match question {
            Question::Noul { .. } => said.insert(id.clone(), json!(word)),
            _ => {
                said.insert(format!("{id}__how_sure"), json!("certain"));
                said.insert(id.clone(), json!("none"))
            }
        };
    }
    let answers = parse_reply(&reply(&Value::Object(said).to_string()), &set)
        .unwrap()
        .answers;
    assert_eq!(answers.len(), set.questions.len());
    assert_eq!(answers["needs_tools"], Answer::Noul { noul: 0.95 });
}

#[test]
fn words_around_the_json_are_ignored_and_anything_else_is_refused() {
    let set = questions();
    let good = r#"{"greeting":"probably","tier":"main","tier__how_sure":"guess"}"#;
    let fenced = format!("Sure!\n```json\n{good}\n```");
    let read_text = |text: &str| parse_reply(&reply(text), &set);
    assert!(read_text(&fenced).is_ok());
    for bad in ["", "yes", "{\"greeting\":\"yes\"", "{}"] {
        assert!(read_text(bad).is_err(), "{bad}");
    }
    let base = json!({"greeting": "yes", "tier": "main", "tier__how_sure": "likely"});
    for (key, value) in [
        ("greeting", json!("definitely")),
        ("greeting", json!(true)),
        ("tier", json!("root")),
        ("tier__how_sure", json!("100")),
    ] {
        let mut odd = base.clone();
        odd[key] = value;
        assert!(read(&odd, &set).is_err(), "{odd}");
    }
}

/// What went wrong never repeats the reply: it may hold the person's words.
#[test]
fn an_error_never_quotes_the_reply() {
    let odd = r#"{"greeting":"my bank code is 4711","tier":"main","tier__how_sure":"likely"}"#;
    let why = parse_reply(&reply(odd), &questions()).unwrap_err();
    assert!(!why.contains("4711"), "{why}");
}

#[test]
fn a_score_is_a_level_with_how_sure() {
    let question = Question::Score {
        instructions: "How urgent is it?".into(),
        criteria: vec!["not".into(), "soon".into(), "now".into()],
    };
    let set = QuestionSet {
        version: "t",
        questions: [("urgent".to_owned(), question)].into(),
    };
    let said = json!({"urgent": "2", "urgent__how_sure": "certain"});
    let answers = read(&said, &set).unwrap();
    assert!(matches!(&answers[0], Answer::Score { score, .. } if (*score - 2.0).abs() < 1e-9));
    let beyond = json!({"urgent": "3", "urgent__how_sure": "certain"});
    assert!(read(&beyond, &set).is_err());
}
