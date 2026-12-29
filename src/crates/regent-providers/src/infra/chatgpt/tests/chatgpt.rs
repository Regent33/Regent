//! A conversation with a made-up OpenAI: what is sent, and what is made of the
//! answer. The events are the documented ones.

use super::*;
use crate::credit::Credit;
use crate::{Effort, ThinkingSink};
use regent_kernel::{ChatMessage, ToolCall, ToolDefinition};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub(super) type Seen = Arc<Mutex<Vec<(String, Value)>>>;

/// Answers one request after the other: a status and its body. Gives back what
/// it was sent, with the token.
pub(super) async fn openai(replies: Vec<(u16, String)>) -> (String, Seen) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Seen::default();
    let kept = Arc::clone(&seen);
    tokio::spawn(async move {
        for (status, reply) in replies {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            let (head, body) = loop {
                let mut chunk = [0; 4096];
                let n = stream.read(&mut chunk).await.unwrap();
                bytes.extend_from_slice(&chunk[..n]);
                let text = String::from_utf8_lossy(&bytes).into_owned();
                if let Some((head, body)) = text.split_once("\r\n\r\n")
                    && let Ok(body) = serde_json::from_str::<Value>(body)
                {
                    break (head.to_lowercase(), body);
                }
            };
            assert!(head.starts_with("post /v1/responses "), "{head}");
            let token = head.split("authorization: bearer ").nth(1).unwrap();
            let token = token.lines().next().unwrap().to_owned();
            kept.lock().unwrap().push((token, body));
            let head = format!("HTTP/1.1 {status} X\r\nConnection: close\r\n\r\n");
            stream.write_all(head.as_bytes()).await.unwrap();
            stream.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    (url, seen)
}

fn events(events: &[Value]) -> (u16, String) {
    let lines = events.iter().map(|event| format!("data: {event}\n\n"));
    (200, lines.collect())
}

fn done() -> Value {
    json!({"type": "response.completed", "response": {"usage": {
        "input_tokens": 90, "output_tokens": 7, "total_tokens": 97,
        "input_tokens_details": {"cached_tokens": 64}}}})
}

/// The first token is `old`; asked for a newer one, `new`.
struct Tokens;

#[async_trait]
impl AccessTokens for Tokens {
    async fn token(&self, refused: Option<&str>) -> Result<String, ProviderError> {
        Ok(refused.map_or("old", |_| "new").to_owned())
    }
}

pub(super) fn chat(url: &str) -> ChatGptChat {
    ChatGptChat::new(url, "gpt-6-luna", Arc::new(Tokens))
}

fn asked() -> ChatRequest {
    let tool = ToolDefinition {
        name: "read_file".into(),
        description: "Reads a file".into(),
        parameters: json!({"type": "object"}),
        toolset: "files".into(),
    };
    let mut request = ChatRequest::new("Be brief.", vec![ChatMessage::user("What is in a.txt?")]);
    request.max_tokens = Some(900);
    request.temperature = Some(0.2);
    request.with_tools(vec![tool])
}

#[tokio::test]
async fn a_tool_call_and_its_result_go_back_with_the_thinking() {
    let sealed =
        json!({"type": "reasoning", "id": "rs_1", "summary": [], "encrypted_content": "x"});
    let call = json!({"type": "response.output_item.done", "item": {"type": "function_call",
        "id": "fc_1", "name": "read_file", "namespace": "regent", "call_id": "call_1",
        "arguments": "{\"path\":\"a.txt\"}"}});
    let think = json!({"type": "response.reasoning_summary_text.delta", "delta": "A file."});
    let first = events(&[
        think,
        json!({"type": "response.output_item.done", "item": sealed}),
        call,
        done(),
    ]);
    let words = |text| json!({"type": "response.output_text.delta", "delta": text});
    let second = events(&[words("Two "), words("lines."), done()]);
    let (url, seen) = openai(vec![first, second]).await;
    let chat = chat(&url);

    let mut request = asked();
    request.effort = Effort::High;
    let thoughts = Arc::new(Mutex::new(String::new()));
    let heard = Arc::clone(&thoughts);
    request.on_thinking = Some(ThinkingSink::new(move |thought, _| {
        heard.lock().unwrap().push_str(thought);
    }));
    let reply = chat.complete_streaming(&request, &|_| {}).await.unwrap();
    assert_eq!(*thoughts.lock().unwrap(), "A file.");
    assert_eq!(reply.message.content, None);
    assert_eq!(reply.message.reasoning.as_deref(), Some("A file."));
    assert_eq!(reply.finish_reason.as_deref(), Some("tool_calls"));
    let asked_for = ToolCall {
        id: "call_1".into(),
        name: "read_file".into(),
        arguments: "{\"path\":\"a.txt\"}".into(),
    };
    assert_eq!(reply.message.tool_calls, [asked_for]);
    assert_eq!(reply.usage.prompt_tokens, 90);
    assert_eq!(reply.usage.cache_read_tokens, Some(64));

    request.messages.push(reply.message);
    let result = ChatMessage::tool_result("call_1", "read_file", "one\ntwo");
    request.messages.push(result);
    let said = Mutex::new(Vec::new());
    let on_delta = |words: &str| said.lock().unwrap().push(words.to_owned());
    let reply = chat.complete_streaming(&request, &on_delta).await.unwrap();
    assert_eq!(*said.lock().unwrap(), ["Two ", "lines."]);
    assert_eq!(reply.message.content.as_deref(), Some("Two lines."));
    assert_eq!(reply.finish_reason.as_deref(), Some("stop"));

    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].0, "old");
    // Nothing more than this: a setting the plan doesn't take is refused.
    let tools = json!([{"type": "namespace", "name": "regent",
        "description": "What Regent can do on this computer and online.",
        "tools": [{"type": "function", "name": "read_file", "description": "Reads a file",
                   "parameters": {"type": "object"}, "strict": false}]}]);
    let question = [
        json!({"role": "developer", "content": "Be brief."}),
        json!({"role": "user", "content": "What is in a.txt?"}),
    ];
    assert_eq!(
        seen[0].1,
        json!({"model": "gpt-6-luna", "store": false, "stream": true, "tools": tools,
               "reasoning": {"effort": "high", "summary": "auto"}, "input": question})
    );
    assert_eq!(
        seen[1].1["input"],
        json!([question[0], question[1], sealed,
            {"type": "function_call", "name": "read_file", "namespace": "regent",
             "call_id": "call_1", "arguments": "{\"path\":\"a.txt\"}"},
            {"type": "function_call_output", "call_id": "call_1", "output": "one\ntwo"}])
    );
}

#[tokio::test]
async fn sealed_thinking_goes_back_whole_to_its_own_model_and_no_other() {
    let mut message = ChatMessage::assistant(Some("hm".into()), Vec::new());
    message.reasoning = Some("hm".into());
    message.thinking_signature = thoughts::pack("gpt-6-luna", &[json!({"type": "reasoning"})]);
    let history = vec![ChatMessage::user("a"), message, ChatMessage::user("b")];
    let this_turn = ChatRequest::new("", history[..2].to_vec());
    let sent = |model: &str, request: &ChatRequest| {
        let body = request::body(model, request);
        body["input"].as_array().unwrap().len()
    };
    assert_eq!(sent("gpt-6-luna", &this_turn), 3);
    assert_eq!(sent("gpt-6-sol", &this_turn), 2);
    // Of an earlier question too: without it, the last turn was read anew.
    assert_eq!(sent("gpt-6-luna", &ChatRequest::new("", history)), 4);
    // Claude refuses a thought it didn't sign.
    let claude = crate::infra::anthropic::build_payload("claude-opus-5", &this_turn);
    assert!(!claude.to_string().contains("thinking"), "{claude}");
}

#[tokio::test]
async fn an_old_token_is_renewed_once() {
    let ok = events(&[done()]);
    let (url, seen) = openai(vec![(401, "{}".into()), ok, (401, "{}".into())]).await;
    chat(&url).complete(&asked()).await.unwrap();
    let tokens: Vec<_> = seen.lock().unwrap().iter().map(|s| s.0.clone()).collect();
    assert_eq!(tokens, ["old", "new"]);

    let (url, _) = openai(vec![(401, "{}".into()), (401, "{}".into())]).await;
    let refused = chat(&url).complete(&asked()).await.unwrap_err();
    assert_eq!(refused.to_string(), format!("{PLAN}{SIGN_IN_AGAIN}"));
    assert!(!refused.should_failover());
}

#[tokio::test]
async fn a_setting_a_model_does_not_know_is_left_out_from_then_on() {
    let why = json!({"error": {"code": "subscription_sharing_unsupported_capability",
                               "param": "reasoning.effort"}});
    let (ok, again) = (events(&[done()]), events(&[done()]));
    let (url, seen) = openai(vec![(400, why.to_string()), ok, again]).await;
    let mut request = asked();
    request.effort = Effort::Low;
    let chat = chat(&url);
    chat.complete(&request).await.unwrap();
    chat.complete(&request).await.unwrap();
    let settings: Vec<_> = (seen.lock().unwrap().iter())
        .map(|(_, body)| body["reasoning"].clone())
        .collect();
    assert_eq!(settings, [json!({"effort": "low"}), json!({}), json!({})]);

    // Anything else is said, not worked around.
    let tools = json!({"error": {"code": "x", "param": "tools"}}).to_string();
    let (url, _) = openai(vec![(400, tools)]).await;
    assert!(chat_refused(&url).await.contains("HTTP 400"));
}

#[tokio::test]
async fn fast_mode_is_asked_for_and_never_stands_in_the_way() {
    let ok = || events(&[done()]);
    let tiers = |seen: &Seen| -> Vec<bool> {
        let seen = seen.lock().unwrap();
        seen.iter()
            .map(|(_, body)| body["service_tier"] == "priority")
            .collect()
    };
    let mut request = asked();
    request.fast = true;
    // A full queue: this one goes at the normal speed, the next one tries again.
    let busy = (
        429,
        json!({"error": {"code": "rate_limit_exceeded"}}).to_string(),
    );
    let (url, seen) = openai(vec![ok(), busy, ok(), ok()]).await;
    let plan = chat(&url);
    assert_eq!(plan.fast_mode(), FastMode::Yes);
    for _ in 0..3 {
        plan.complete_streaming(&request, &|_| {}).await.unwrap();
    }
    assert_eq!(tiers(&seen), [true, true, false, true]);

    // A plan without it is asked once.
    let why = json!({"error": {"code": "x", "param": "service_tier"}}).to_string();
    let (url, seen) = openai(vec![(400, why), ok(), ok()]).await;
    let plan = chat(&url);
    plan.complete(&request).await.unwrap();
    assert_eq!(plan.fast_mode(), FastMode::No);
    plan.complete(&request).await.unwrap();
    assert_eq!(tiers(&seen), [true, false, false]);

    // A used-up plan is said at once.
    let used = json!({"error": {"code": "subscription_sharing_usage_limit_exceeded"}});
    let (url, seen) = openai(vec![(429, used.to_string())]).await;
    chat(&url)
        .complete_streaming(&request, &|_| {})
        .await
        .unwrap_err();
    assert_eq!(tiers(&seen), [true]);
}

async fn chat_refused(url: &str) -> String {
    let refused = chat(url).complete_streaming(&asked(), &|_| {}).await;
    refused.unwrap_err().to_string()
}

#[tokio::test]
async fn a_used_up_plan_is_not_a_rush_or_an_empty_account() {
    let code = "subscription_sharing_usage_limit_exceeded";
    let body = json!({"error": {"code": code, "message": "x"}});
    let failed = events(&[json!({"type": "response.failed", "response": body})]);
    for reply in [(429, body.to_string()), failed] {
        let (url, _) = openai(vec![reply]).await;
        let refused = chat(&url).complete(&asked()).await.unwrap_err();
        let ProviderError::Api { status: 402, body } = &refused else {
            panic!("{refused}");
        };
        assert_eq!(Credit::of(body), Credit::PlanLimit);
        assert!(refused.should_failover());
    }
    let no_plan = json!({"error": {"code": "subscription_sharing_user_not_eligible"}});
    let elsewhere = json!({"detail": "region"});
    for (body, why) in [(no_plan, "needs a paid plan"), (elsewhere, "where you are")] {
        let (url, _) = openai(vec![(403, body.to_string())]).await;
        assert!(chat_refused(&url).await.contains(why), "{why}");
    }
}

#[tokio::test]
async fn it_reads_a_picture_without_a_chat() {
    let words = json!({"type": "response.output_text.delta", "delta": "A cat."});
    let (url, seen) = openai(vec![events(&[words, done()]), events(&[done()])]).await;
    let chat = chat(&url);
    let picture = "data:image/png;base64,AA==";
    let said = chat.look("What is this?", picture, false).await.unwrap();
    assert_eq!(said, "A cat.");
    assert!(
        chat.look("And this?", picture, true).await.is_err(),
        "no word"
    );
    let seen = seen.lock().unwrap();
    let content = json!([{"type": "input_text", "text": "What is this?"},
        {"type": "input_image", "image_url": picture}]);
    assert_eq!(
        seen[0].1,
        json!({"model": "gpt-6-luna", "store": false, "stream": true,
               "reasoning": {"effort": "none"}, "input": [{"role": "user", "content": content}]})
    );
    assert_eq!(seen[1].1["reasoning"], json!({"effort": "low"}));
}

#[tokio::test]
async fn an_answer_that_was_cut_has_no_end() {
    let words = json!({"type": "response.output_text.delta", "delta": "Two"});
    let (url, _) = openai(vec![events(std::slice::from_ref(&words))]).await;
    let reply = chat(&url).complete(&asked()).await.unwrap();
    assert_eq!(reply.finish_reason, None);

    let long = json!({"type": "response.incomplete", "response":
        {"incomplete_details": {"reason": "max_output_tokens"}}});
    let (url, _) = openai(vec![events(&[words, long])]).await;
    let reply = chat(&url).complete(&asked()).await.unwrap();
    assert_eq!(reply.finish_reason.as_deref(), Some("length"));
}
