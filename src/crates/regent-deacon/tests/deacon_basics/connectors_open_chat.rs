// A chat that is open while the owner changes a connector. Part of mcp.rs.
use crate::worker_rig::tool;

/// The fixture as a connector named `local`, offering `more`. False without Node.
async fn add_local(r: &mut Rig, tools: Value, more: &[&str]) -> bool {
    let path = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|p| p.join(if cfg!(windows) { "node.exe" } else { "node" }))
        .find(|p| p.is_file());
    let Some(node) = path else {
        eprintln!("Skipping stdio test without Node");
        return false;
    };
    let script = r._dir.path().join("peer.cjs");
    let peer = include_str!("../../../regent-tools/tests/fixtures/connector.cjs");
    std::fs::write(&script, peer).unwrap();
    let mut args = vec![script.to_string_lossy().into_owned()];
    args.extend(more.iter().map(|&name| name.to_owned()));
    let add = json!({"name":"local","command":node,"args":args,"allow_tools":tools});
    r.send("mcp.add", add).await.unwrap();
    true
}
/// Connects it as it was reviewed.
async fn connect_local(r: &mut Rig) -> Value {
    let now = r.send("mcp.list", json!({})).await.unwrap();
    let revision = now["servers"][0]["revision"].clone();
    let params = json!({"name":"local","revision":revision});
    r.send("mcp.connect", params).await.unwrap()
}

/// Says it in the chat and waits for the whole answer.
async fn say(r: &mut Rig, chat: &Value, text: &str) {
    let said = json!({"jsonrpc":"2.0","id":9,"method":"prompt.submit",
        "params":{"session_id": chat, "text": text}});
    let request: RpcRequest = serde_json::from_value(said).unwrap();
    r.engine.handle(request).await;
    let answered = async {
        while let Some(line) = r.rx.recv().await {
            if serde_json::from_str::<Value>(&line).unwrap()["id"] == 9 {
                return;
            }
        }
    };
    let limit = std::time::Duration::from_secs(20);
    tokio::time::timeout(limit, answered).await.unwrap();
}

/// Connected during a call, and he said twice that he doesn't know its tools
/// (owner, 2026-12-29).
#[tokio::test]
async fn an_open_chat_gets_the_tools_of_what_was_just_connected() {
    let mut r = Rig::saying(vec![
        ScriptedProvider::text_reply("hello"),
        ScriptedProvider::text_reply("A greeting"), // the chat's title
        tool("load_tools", &json!({"names": ["local__read"]})),
        ScriptedProvider::text_reply("I have it"),
    ]);
    if !add_local(&mut r, json!(["read"]), &[]).await {
        return;
    }
    let chat = r.send("session.create", json!({})).await.unwrap()["session_id"].clone();
    say(&mut r, &chat, "hi").await;
    connect_local(&mut r).await;
    say(&mut r, &chat, "use it").await;
    let loaded = std::iter::from_fn(|| r.events.try_recv().ok())
        .find(|line| line.contains("tool.complete") && line.contains("load_tools"))
        .expect("he loads it");
    assert!(loaded.contains("Fixture tool"), "{loaded}");
}

#[tokio::test]
async fn the_agent_is_told_which_tools_are_switched_off() {
    let mut r = Rig::new();
    if !add_local(&mut r, json!(["read"]), &[]).await {
        return;
    }
    connect_local(&mut r).await;
    let known = r.send("connectors.list", json!({"name":"local"})).await;
    let local = known.unwrap()["connected"][0].clone();
    assert_eq!(local["works"], true);
    assert_eq!(local["tools"], json!(["read"]));
    assert_eq!(local["switched_off"], json!(["delete", "echo"]));
    // What the owner chooses from in Settings.
    let list = r.send("mcp.list", json!({})).await.unwrap();
    let tools = &list["servers"][0]["tool_list"];
    assert_eq!(tools.as_array().unwrap().len(), 3);
    assert_eq!(tools[2], json!({"name":"read","about":"Fixture tool","reads":true,"paid":false}));
    assert_eq!(list["servers"][0]["without_asking"], false);
    let trust = json!({"name":"local","without_asking":true});
    r.send("mcp.set", trust).await.unwrap();
    let list = r.send("mcp.list", json!({})).await.unwrap();
    assert_eq!(list["servers"][0]["without_asking"], true);
    assert_eq!(list["servers"][0]["status"], "connected", "it stays connected");
}

/// One odd tool kept a whole connector from connecting, and one that had gone
/// kept it from ever connecting again.
#[tokio::test]
async fn a_tool_that_cannot_be_used_does_not_cost_the_whole_connector() {
    let mut r = Rig::new();
    let long = "x".repeat(101);
    let more = ["make.cube", "echo", &long];
    if !add_local(&mut r, json!(["read", "gone"]), &more).await {
        return;
    }
    let reply = connect_local(&mut r).await;
    assert_eq!(reply["tools"], json!(["delete", "echo", "read"]));
    let notes = reply["notes"].as_array().unwrap();
    let said = |i: usize| notes[i].as_str().unwrap();
    assert_eq!(notes.len(), 4, "{notes:?}");
    assert!(said(0).starts_with("\"make.cube\" was left out: "), "{notes:?}");
    assert!(said(1).starts_with("\"echo\" was left out: "), "{notes:?}");
    assert!(said(2).starts_with("One tool was left out: "), "{notes:?}");
    assert!(said(3).contains("no longer offers \"gone\""), "{notes:?}");
    let list = r.send("mcp.list", json!({})).await.unwrap();
    assert_eq!(list["servers"][0]["status"], "connected");
}
