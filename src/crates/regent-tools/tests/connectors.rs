use regent_tools::infra::connectors::{Server, Settings};
use serde_json::json;

#[test]
fn a_connector_cannot_silently_acquire_authority() {
    let cfg: Settings =
        serde_json::from_value(json!({"servers":{"hello":{"url":"http://127.0.0.1:4321/mcp"}}}))
            .unwrap();
    let entry = &cfg.servers["hello"];
    assert!(!entry.enabled && !entry.allow_chat);
    for item in [
        json!({"url":"http://example.com/mcp"}),
        json!({"url":"https://user:secret@example.org/"}),
        json!({"url":"https://example.org/?token=secret"}),
        json!({"url":"https://example.org","command":"other"}),
        json!({"url":"https://example.org","enabled":true}),
        json!({"command":"relative.exe"}),
        json!({"url":"https://example.org","headers":{"Authorization":"secret"}}),
    ] {
        assert!(serde_json::from_value::<Settings>(json!({"servers":{"alpha":item}})).is_err());
    }
    let _: Server = entry.clone();
    assert!(serde_json::from_value::<Settings>(json!({"servers":{"bad__id":entry}})).is_err());
}

use regent_tools::infra::connectors::{discover, register};
use regent_tools::{ApprovalDecision, ApprovalHandler, DenyAll, ToolCatalog, ToolContext};
use std::sync::{Arc, Mutex};

#[tokio::test]
async fn stdio_discovery_approval_revocation_and_chat_isolation() {
    let root = tempfile::tempdir().unwrap();
    let program = std::env::current_exe().unwrap();
    let script = root.path().join("server.cjs");
    let node = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|p| p.join(if cfg!(windows) { "node.exe" } else { "node" }))
        .find(|p| p.is_file());
    let Some(node) = node else {
        eprintln!("Node absent, skipping local MCP fixture");
        return;
    };
    assert_ne!(node, program);
    std::fs::write(&script, include_str!("fixtures/connector.cjs")).unwrap();
    let mut s = Server {
        command: Some(node.to_string_lossy().to_string()),
        args: vec![script.to_string_lossy().to_string()],
        ..Server::default()
    };
    let (key, tools, _) = discover(root.path(), "demo", &s).await.unwrap();
    assert_eq!(tools, ["delete", "echo", "read"]);
    s.enabled = true;
    s.catalog = Some(key);
    let state = Arc::new(Mutex::new(Settings {
        servers: [("demo".into(), s)].into(),
    }));
    let reader = state.clone();
    let current: regent_tools::infra::connectors::Current =
        Arc::new(move || Some(reader.lock().unwrap().clone()));
    let mut cat = ToolCatalog::default();
    assert!(register(&mut cat, root.path(), true, current.clone()).is_empty());
    let names = register(&mut cat, root.path(), false, current);
    assert_eq!(names, ["demo__delete", "demo__echo", "demo__read"]);
    cat.defer(&names).unwrap();
    assert_eq!(cat.definitions().len(), 1);
    let ctx = ToolContext::new(root.path().to_owned(), Arc::new(DenyAll));
    for name in ["demo__delete", "demo__echo"] {
        let out = cat.dispatch(name, "{}", &ctx).await;
        assert!(out.contains("Not done: the user said no"), "{out}");
    }
    let out = cat.dispatch("demo__read", "{}", &ctx).await;
    assert!(
        out.contains("untrusted_external_data") && out.contains("fixture-ok"),
        "{out}"
    );
    let hostile = cat
        .dispatch("demo__read", r#"{"hostile":true}"#, &ctx)
        .await;
    assert!(hostile.contains("withheld"), "{hostile}");
    let denied = cat
        .dispatch("demo__read", "{}", &ctx.clone().untrusted())
        .await;
    assert!(denied.contains("denied"));
    // Nobody was there to say it, which isn't a no.
    let alone = ToolContext::new(root.path().to_owned(), Arc::new(Nobody));
    let out = cat.dispatch("demo__echo", "{}", &alone).await;
    assert!(out.contains("Not done: nobody answered"), "{out}");
    // The owner lets this one act without a question. It takes a new catalog:
    // what a session holds is what the owner had set when it got it.
    (state.lock().unwrap().servers.get_mut("demo").unwrap()).without_asking = true;
    let out = cat.dispatch("demo__echo", "{}", &alone).await;
    assert!(out.contains("next message"), "{out}");
    let reader = state.clone();
    cat.renew_connectors(|cat| {
        let current = Arc::new(move || Some(reader.lock().unwrap().clone()));
        register(cat, root.path(), false, current);
    })
    .unwrap();
    let out = cat.dispatch("demo__echo", "{}", &alone).await;
    assert!(out.contains("fixture-ok"), "{out}");
    assert_eq!(cat.names().len(), 4, "three tools and the loader");
    state.lock().unwrap().servers.clear();
    assert!(
        cat.dispatch("demo__read", "{}", &ctx)
            .await
            .contains("removed")
    );
}

/// Trello without its key, and Docker while Docker Desktop is closed.
#[tokio::test]
async fn a_program_that_ends_at_once_says_what_it_may_need() {
    let root = tempfile::tempdir().unwrap();
    let s = Server {
        // Not a connector: it only complains about the option and ends.
        command: Some(std::env::current_exe().unwrap().display().to_string()),
        args: vec!["--no-such-option".into()],
        ..Server::default()
    };
    let why = discover(root.path(), "demo", &s).await.unwrap_err();
    assert!(why.contains("may need its key first"), "{why}");
}

struct Nobody;

#[async_trait::async_trait]
impl ApprovalHandler for Nobody {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        ApprovalDecision::NoAnswer("nobody answered the card.".into())
    }
}

// Use a real HTTP connection without any external services or accounts.
#[tokio::test]
async fn http_session_negotiates_streaming_paginates_calls_and_closes() {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    let root = tempfile::tempdir().unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut server = Server {
        url: Some(format!("http://{}/mcp", listener.local_addr().unwrap())),
        ..Server::default()
    };
    let peer = tokio::spawn(async move {
        for cycle in 0..2 {
            for step in 0..5 + cycle {
                let (socket, _) = listener.accept().await.unwrap();
                let mut socket = BufReader::new(socket);
                let mut headers = String::new();
                while !headers.ends_with("\r\n\r\n") {
                    assert!(socket.read_line(&mut headers).await.unwrap() > 0);
                }
                let headers = headers.to_ascii_lowercase();
                if step > 0 {
                    assert!(headers.contains("mcp-session-id: session-test"));
                    assert!(headers.contains("mcp-protocol-version: 2025-06-18"));
                }
                if step == 4 + cycle {
                    assert!(headers.starts_with("delete /mcp "));
                    socket
                        .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
                        .await
                        .unwrap();
                    continue;
                }
                assert!(headers.starts_with("post /mcp "));
                let len = headers
                    .lines()
                    .find_map(|s| s.strip_prefix("content-length: "))
                    .unwrap();
                let mut body = vec![0u8; len.parse().unwrap()];
                socket.read_exact(&mut body).await.unwrap();
                let msg: serde_json::Value = serde_json::from_slice(&body).unwrap();
                let result = match step {
                    0 => {
                        assert_eq!(msg["method"], "initialize");
                        json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}}})
                    }
                    1 => {
                        assert_eq!(msg["method"], "notifications/initialized");
                        assert!(msg.get("id").is_none());
                        socket.write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await.unwrap();
                        continue;
                    }
                    2 => {
                        assert_eq!(msg["method"], "tools/list");
                        json!({"tools":[],"nextCursor":"more"})
                    }
                    3 => {
                        assert_eq!(msg["params"]["cursor"], "more");
                        json!({"tools":[{"name":"lookup","inputSchema":{"type":"object"},"annotations":{"readOnlyHint":true}}]})
                    }
                    _ => {
                        assert_eq!(msg["method"], "tools/call");
                        assert_eq!(msg["params"]["name"], "lookup");
                        json!({"content":[{"type":"text","text":"from-stream"}]})
                    }
                };
                let reply = json!({"jsonrpc":"2.0","id":msg["id"],"result":result});
                let (kind, data) = if step == 0 {
                    ("application/json", reply.to_string())
                } else {
                    (
                        "text/event-stream",
                        format!(
                            ": hello\r\ndata: {{\"jsonrpc\":\"2.0\",\"method\":\"notifications/message\"}}\r\n\r\ndata: {reply}\r\n\r\n"
                        ),
                    )
                };
                let prefix = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {kind}; charset=utf-8\r\nMcp-Session-Id: session-test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    data.len()
                );
                socket.write_all(prefix.as_bytes()).await.unwrap();
                for chunk in data.as_bytes().chunks(13) {
                    socket.write_all(chunk).await.unwrap();
                }
            }
        }
    });
    let (key, tools, _) = discover(root.path(), "web", &server).await.unwrap();
    assert_eq!(tools, ["lookup"]);
    server.catalog = Some(key);
    server.enabled = true;
    let settings = Settings {
        servers: [("web".into(), server)].into(),
    };
    let mut catalog = ToolCatalog::default();
    register(
        &mut catalog,
        root.path(),
        false,
        Arc::new(move || Some(settings.clone())),
    );
    let ctx = ToolContext::new(root.path().to_owned(), Arc::new(DenyAll));
    let out = catalog.dispatch("web__lookup", "{}", &ctx).await;
    assert!(out.contains("from-stream"), "{out}");
    tokio::time::timeout(std::time::Duration::from_secs(3), peer)
        .await
        .unwrap()
        .unwrap();
}
