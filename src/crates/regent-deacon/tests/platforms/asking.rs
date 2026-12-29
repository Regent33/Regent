//! A risky action in an app without buttons: asked about in the chat itself,
//! and answered there by somebody who may. The gateway's own loop, over a home
//! of its own.

use crate::apps::{APPS, ONE_ANSWER, Sent, slack_signed};
use crate::helpers::{ScriptedProvider, make_session_manager};
use crate::pretend_mcp::Mcp;
use crate::town::{Town, town};
use async_trait::async_trait;
use regent_deacon::application::chat_apps::{Setup, serve};
use regent_deacon::infra::gateway_process::Claim;
use regent_deacon::{DeaconConfig, Dispatcher, RpcRequest};
use regent_kernel::{ChatMessage, Role, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Wants to write something down, whatever it is told.
struct Writer;

#[async_trait]
impl ChatProvider for Writer {
    async fn complete(&self, asked: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let mut reply = ScriptedProvider::text_reply("That was it.");
        if asked.messages.last().is_some_and(|m| m.role != Role::Tool) {
            let call = ToolCall {
                id: "c1".into(),
                name: "notes__write".into(),
                arguments: json!({"text": "milk"}).to_string(),
            };
            reply.message = ChatMessage::assistant(None, vec![call]);
            reply.finish_reason = Some("tool_calls".into());
        }
        Ok(reply)
    }

    fn model(&self) -> &str {
        "writer"
    }
}

type Lines = tokio::sync::mpsc::UnboundedReceiver<String>;

/// Asks the engine like the App does.
async fn rpc(engine: &Dispatcher, lines: &mut Lines, method: &str, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let request: RpcRequest = serde_json::from_value(request).unwrap();
    engine.handle(request).await;
    loop {
        let line: Value = serde_json::from_str(&lines.recv().await.unwrap()).unwrap();
        if line["id"] == 1 {
            assert!(line["error"].is_null(), "{method}: {line}");
            return line["result"].clone();
        }
    }
}

/// Sends it over the network, to where the gateway listens.
async fn deliver(address: &str, app: &str, sent: Sent) -> String {
    let url = format!("http://{address}/webhook/{app}{}", sent.query);
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    for _ in 0..200 {
        let mut request = client.post(&url).body(sent.body.clone());
        for (name, value) in &sent.headers {
            request = request.header(*name, value);
        }
        if let Ok(answer) = request.send().await {
            assert!(answer.status().is_success(), "{app}: {}", answer.status());
            return answer.text().await.unwrap();
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the gateway does not listen at {address}");
}

/// Everything said in Slack, once `count` things were.
async fn said(town: &Town, count: usize) -> Vec<String> {
    let calls = town.hears(count).await;
    calls.into_iter().map(|call| call.body).collect()
}

#[tokio::test]
async fn a_risky_action_is_asked_about_and_answered_in_the_chat() {
    let (town, _alone) = town().await;
    let home = tempfile::tempdir().unwrap();
    let people = json!({"operators": ["slack:U1", "teams:29:u1"]});
    std::fs::write(home.path().join("gateway-auth.json"), people.to_string()).unwrap();
    let (sessions, _rx) = make_session_manager(&home, Arc::new(Writer));
    let (tx, mut lines) = tokio::sync::mpsc::unbounded_channel();
    let engine = Dispatcher::new(Arc::clone(&sessions), tx);
    let engine = engine.with_config_file(home.path().to_owned());
    let notes = Mcp::open("write", false, "written");
    let new = json!({"name": "notes", "url": notes.url()});
    rpc(&engine, &mut lines, "mcp.add", new).await;
    let list = rpc(&engine, &mut lines, "mcp.list", json!({})).await;
    let this = json!({"name": "notes", "revision": list["servers"][0]["revision"]});
    rpc(&engine, &mut lines, "mcp.connect", this).await;
    let open = json!({"name": "notes", "allow_chat": true});
    rpc(&engine, &mut lines, "mcp.set", open).await;

    // Below the ports that are given out by themselves: a server of another test
    // could be given this one before the gateway takes it.
    let first = 20_000 + u16::try_from(std::process::id() % 8_000).unwrap();
    let address = (first..)
        .map(|port| format!("127.0.0.1:{port}"))
        .find(|address| std::net::TcpListener::bind(address).is_ok())
        .unwrap();
    let mut config = DeaconConfig::default();
    config.http.bind = address.clone();
    let gateway = tokio::spawn(serve(Setup {
        sessions,
        config,
        home: home.path().to_owned(),
        jobs: Arc::new(regent_cron::FsJobRepository::new(home.path().join("cron")).unwrap()),
        claim: Arc::new(Claim::take(home.path()).unwrap().unwrap()),
    }));

    let slack = &APPS[0];
    let owner = |words: &str| deliver(&address, "slack", (slack.writes)(words, slack.key));
    for (word, answer, written) in [("deny", "Denied.", 0), ("/approve", "Approved", 1)] {
        let before = town.calls().len();
        owner("write down milk").await;
        let question = said(town, before + 1).await.pop().unwrap();
        assert!(question.contains("notes__write wants to run"), "{question}");
        assert!(question.contains("Reply approve or deny"), "{question}");

        let stranger = json!({"type": "event_callback", "event": {"type": "message",
            "channel_type": "im", "channel": "D1", "user": "U2", "text": "approve", "ts": word}});
        let stranger = slack_signed(stranger.to_string(), slack.key);
        deliver(&address, "slack", stranger).await;
        said(town, before + 2).await;
        assert!(notes.used().is_empty(), "a stranger's yes is none");

        owner(word).await;
        let after = said(town, before + 4).await.split_off(before + 2);
        assert!(after.iter().any(|s| s.contains(answer)), "{after:?}");
        assert!(after.iter().any(|s| s.contains("That was it")), "{after:?}");
        assert_eq!(notes.used().len(), written, "{word}");
    }

    // Teams takes one answer and can't be asked back: a no, and no waiting.
    let teams = &ONE_ANSWER[0];
    let since = Instant::now();
    let sent = (teams.writes)("write down milk", teams.key);
    let reply = deliver(&address, "teams", sent).await;
    assert!(reply.contains("That was it"), "{reply}");
    assert!(since.elapsed() < Duration::from_secs(20), "it waited");
    assert_eq!(notes.used().len(), 1);
    gateway.abort();
}
