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

/// The steps of a chat go to the computer that has it ready.
#[tokio::test]
async fn every_step_says_which_lane_it_goes_on() {
    let ok = || {
        (
            200,
            "data: {\"type\":\"response.completed\",\"response\":{}}\n\n".to_owned(),
        )
    };
    let (url, seen) = tests::openai(vec![ok(), ok(), ok()]).await;
    let plan = tests::chat(&url);
    let (mut request, mut second) = steps();
    plan.complete(&request).await.unwrap();
    for request in [&mut request, &mut second] {
        request.chat = Some("sess_1".into());
        plan.complete(request).await.unwrap();
    }
    let bodies: Vec<Value> = (seen.lock().unwrap().iter())
        .map(|(_, body)| body.clone())
        .collect();
    assert_eq!(bodies[0].get(request::CHAT), None);
    let lane = bodies[1][request::CHAT].as_str().unwrap();
    assert_eq!(bodies[2][request::CHAT], lane, "a tool came later");
    // The header is what a plan's requests follow.
    let header = |body: &Value| {
        let sent = plan.post("t", body).build().unwrap();
        let name = sent.headers().get(request::SAME_COMPUTER);
        name.map(|name| name.to_str().unwrap().to_owned())
    };
    assert_eq!(header(&bodies[1]).as_deref(), Some(lane));
    assert_eq!(header(&bodies[0]), None);

    // Somebody who doesn't know the name gets it without.
    let why = json!({"error": {"message": "Unknown parameter: 'prompt_cache_key'."}});
    let named = refusal::unknown_setting(400, &why.to_string());
    assert_eq!(named, Some(request::CHAT));
    let mut body = bodies[1].clone();
    assert!(leave_out(&mut body, request::CHAT));
    assert_eq!(body.get(request::CHAT), None);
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

/// A chat that is read anew costs twenty times as much. OpenAI says why, if it
/// is told which answer came before.
#[tokio::test]
async fn each_step_is_compared_with_the_one_before_it() {
    let answer = |id: &str| {
        let done = json!({"type": "response.completed", "response": {"id": id}});
        (200, format!("data: {done}\n\n"))
    };
    let replies = ["resp_1", "resp_2", "resp_3"].map(answer).to_vec();
    let (url, seen) = tests::openai(replies).await;
    let plan = tests::chat(&url);
    let (mut request, _) = steps();
    for chat in ["a", "a", "b"] {
        request.chat = Some(chat.into());
        plan.complete(&request).await.unwrap();
    }
    let compared: Vec<_> = (seen.lock().unwrap().iter())
        .map(|(_, body)| body[request::COMPARE]["comparison_response_id"].clone())
        .collect();
    assert_eq!(compared, [Value::Null, json!("resp_1"), Value::Null]);
}

#[test]
fn only_what_is_said_about_limits_is_written_down() {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("x-ratelimit-remaining-tokens", "120".parse().unwrap());
    headers.insert("set-cookie", "mine".parse().unwrap());
    let said = super::refusal::limits(&headers);
    assert_eq!(said, "x-ratelimit-remaining-tokens=120");
}
