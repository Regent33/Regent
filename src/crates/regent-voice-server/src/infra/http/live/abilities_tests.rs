//! What each model is offered, and that nothing odd gets through.
use super::*;
use regent_speech::live::MODELS;

#[test]
fn a_model_is_offered_only_what_its_provider_takes() {
    for model in MODELS {
        let (tools, told) = (tools(model), instructions(model, false));
        let offered = tools.map(|t| t.to_string()).unwrap_or_default();
        let id = model.id;
        match model.wire {
            _ if model.is_legacy_qwen() => {
                assert!(offered.is_empty() && told == TALK_ONLY, "{id}");
            }
            // It passes work on by itself; its tools would be another service's.
            Live => assert!(offered.is_empty() && told.contains("delegate it"), "{id}"),
            _ => assert!(
                offered.contains(HAND_OVER) && told.contains(HAND_OVER),
                "{id}"
            ),
        }
        let draws = offered.contains(DRAW);
        assert_eq!(
            draws,
            told.contains("\nflow {nodes"),
            "{id}: with the kinds"
        );
        assert_eq!(draws, told.contains("Physics: forces"), "{id}");
    }
}

#[test]
fn with_a_womans_voice_it_is_ruth() {
    for model in MODELS {
        let told = instructions(model, true);
        assert!(told.starts_with("You are Ruth, Regent's"), "{}", model.id);
        assert!(instructions(model, false).starts_with("You are Regent"));
    }
}

#[test]
fn a_diagram_goes_to_the_app_only_when_it_is_one() {
    let asked = |arguments: &str| {
        let output = json!([{"type":"function_call","call_id":"c","name":DRAW,
            "arguments":arguments}]);
        let event = json!({"type":"response.done","response":{"output":output}});
        calls(Realtime, &event).pop().unwrap().ask
    };
    let good = json!({"spec":"{\"type\":\"pie\",\"slices\":[]}"}).to_string();
    let Ask::Draw(drawn) = asked(&good) else {
        panic!("not drawn")
    };
    assert!(drawn.starts_with("```json\n{") && drawn.contains("\"pie\""));
    let long = json!({"spec":{"type":"pie","title":"x".repeat(MOST_DRAWN)}}).to_string();
    for bad in ["", "{}", "{\"spec\":\"flow\"}", "{\"spec\":[1]}", &long] {
        assert!(matches!(asked(bad), Ask::Not(_)), "{bad:.40}");
    }
}

#[test]
fn only_what_is_meant_for_this_app_is_a_call() {
    let theirs = json!({"type":"session.delegation.created",
        "delegation":{"id":"d","target":"responses"}});
    assert!(calls(Live, &theirs).is_empty());
    let speech = json!({"type":"response.done","response":{"output":[{"type":"message"}]}});
    assert!(calls(Qwen, &speech).is_empty());
    let odd = json!({"toolCall":{"functionCalls":[{"id":"1","name":"terminal"}]}});
    assert!(matches!(calls(Gemini, &odd)[0].ask, Ask::Not(_)));
}
