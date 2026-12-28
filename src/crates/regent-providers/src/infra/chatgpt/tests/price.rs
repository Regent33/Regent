//! What a chat costs: OpenAI keeps what it has read ready at a twentieth of the
//! price, as long as nothing in front of it changes.

use super::*;
use crate::THIS_CHAT;
use regent_kernel::{ChatMessage, ToolDefinition};
use serde_json::json;

fn tool(name: &str) -> ToolDefinition {
    ToolDefinition {
        name: name.into(),
        description: String::new(),
        parameters: json!({"type": "object"}),
        toolset: "files".into(),
    }
}

/// A chat that loads `weather` in its second step.
fn steps() -> (ChatRequest, ChatRequest) {
    let system = format!("You are Regent.{THIS_CHAT}Monday");
    let first = ChatRequest::new(system, vec![ChatMessage::user("Will it rain?")])
        .with_tools(vec![tool("load_tools"), tool("read_file")]);
    let mut second = first.clone();
    let loaded = json!({"loaded": [{"name": "weather"}, {"name": "gone"}]}).to_string();
    second.messages.extend([
        ChatMessage::tool_result("c1", "load_tools", loaded),
        ChatMessage::tool_result("c2", "read_file", "x"),
        ChatMessage::user("And tomorrow?"),
    ]);
    second.tools.push(tool("weather"));
    (first, second)
}

#[test]
fn a_tool_that_comes_later_changes_nothing_before_it() {
    let (first, second) = steps();
    let (first, second) = (request::body("m", &first), request::body("m", &second));
    assert_eq!(first["tools"], second["tools"]);
    let (before, after) = (&first["input"], second["input"].as_array().unwrap());
    assert_eq!(before.as_array().unwrap()[..], after[..3]);
    // Behind both results, in front of what is said next.
    let kinds: Vec<_> = after[3..].iter().map(|item| &item["type"]).collect();
    assert_eq!(
        kinds,
        [
            &json!("function_call_output"),
            &json!("function_call_output"),
            &json!("additional_tools"),
            &Value::Null
        ]
    );
    let came = &after[5]["tools"][0]["tools"];
    assert_eq!(came.as_array().unwrap().len(), 1);
    assert_eq!(came[0]["name"], "weather");
}

#[test]
fn what_every_chat_has_stands_first_with_a_cut_behind_it() {
    let (request, _) = steps();
    let input = request::body("m", &request)["input"].clone();
    let always = json!([{"type": "input_text", "text": "You are Regent.",
                         "prompt_cache_breakpoint": {"mode": "explicit"}}]);
    assert_eq!(input[0]["content"], always);
    let now = input[1]["content"].as_str().unwrap();
    assert!(now.starts_with("This session started Monday"), "{now}");
}

#[test]
fn a_model_that_knows_neither_gets_it_the_old_way() {
    let (_, second) = steps();
    let mut body = request::body("m", &second);
    for setting in [request::CUT, request::LATER] {
        let why = json!({"error": {"message": format!("Unknown: '{setting}'"), "param": null}});
        let named = refusal::unknown_setting(400, &why.to_string());
        assert_eq!(named, Some(setting));
        assert!(leave_out(&mut body, setting));
        assert!(!leave_out(&mut body, setting), "once is enough");
    }
    let text = body.to_string();
    assert!(!text.contains(request::CUT) && !text.contains(request::LATER));
    let names: Vec<_> = (body["tools"][0]["tools"].as_array().unwrap().iter())
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["load_tools", "read_file", "weather"]);
}
