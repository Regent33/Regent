//! A connector belongs to the selected profile, never another engine's home.
use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::mpsc::UnboundedReceiver;

struct Rig {
    _dir: TempDir,
    engine: Dispatcher,
    rx: UnboundedReceiver<String>,
}
impl Rig {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let (sessions, _) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let engine = Dispatcher::new(sessions, tx).with_config_file(dir.path().to_owned());
        Self {
            _dir: dir,
            engine,
            rx,
        }
    }
    async fn send(&mut self, method: &str, params: Value) -> Result<Value, Value> {
        let req: RpcRequest =
            serde_json::from_value(json!({"jsonrpc":"2.0","id":8,"method":method,"params":params}))
                .unwrap();
        self.engine.handle(req).await;
        while let Ok(line) = self.rx.try_recv() {
            let reply: Value = serde_json::from_str(&line).unwrap();
            if reply["id"] == 8 {
                return reply.get("result").cloned().ok_or(reply["error"].clone());
            }
        }
        panic!("missing {method} response")
    }
}

#[tokio::test]
async fn owner_controls_only_the_selected_profile() {
    let mut r = Rig::new();
    let params = json!({"name":"docs","url":"https://example.com/mcp"});
    assert!(
        r.send(
            "mcp.add",
            json!({"name":"docs","url":"https://example.com/mcp?token=secret"})
        )
        .await
        .is_err()
    );
    assert!(
        r.send(
            "mcp.add",
            json!({"name":"docs","url":"https://example.com/mcp","enabled":true})
        )
        .await
        .is_err()
    );
    assert!(r.send("mcp.add", params.clone()).await.is_ok());
    assert!(r.send("mcp.add", params).await.is_err());
    let s = r.send("mcp.list", json!({})).await.unwrap();
    assert_eq!(s["servers"][0]["enabled"], false);
    assert_eq!(s["servers"][0]["allow_chat"], false);
    assert!(s["presets"].as_array().unwrap().len() >= 19);
    assert!(
        r.send("mcp.set", json!({"name":"docs","allow_chat":true}))
            .await
            .is_ok()
    );
    assert_eq!(
        r.send("mcp.list", json!({})).await.unwrap()["servers"][0]["allow_chat"],
        true
    );
    r.send("mcp.remove", json!({"name":"docs"})).await.unwrap();
    assert_eq!(
        r.send("mcp.list", json!({})).await.unwrap()["servers"],
        json!([])
    );
}

#[tokio::test]
async fn local_connect_populates_and_disconnect_removes_session_tools() {
    let mut r = Rig::new();
    let path = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|p| p.join(if cfg!(windows) { "node.exe" } else { "node" }))
        .find(|p| p.is_file());
    let Some(node) = path else {
        eprintln!("Skipping stdio test without Node");
        return;
    };
    let script = r._dir.path().join("peer.cjs");
    std::fs::write(
        &script,
        include_str!("../../../regent-tools/tests/fixtures/connector.cjs"),
    )
    .unwrap();
    r.send(
        "mcp.add",
        json!({"name":"local","command":node,"args":[script],"allow_tools":["read"]}),
    )
    .await
    .unwrap();
    let id = json!({"name":"local"});
    let before = r.send("mcp.list", json!({})).await.unwrap();
    let stale = r
        .send("mcp.connect", json!({"name":"local","revision":"stale"}))
        .await
        .unwrap_err();
    assert!(stale["message"].as_str().unwrap().contains("changed"));
    r.send(
        "mcp.connect",
        json!({"name":"local","revision":before["servers"][0]["revision"]}),
    )
    .await
    .unwrap();
    let s = r.send("mcp.list", json!({})).await.unwrap();
    assert_eq!(s["servers"][0]["status"], "connected");
    let defs = r.send("tools.list", json!({})).await.unwrap();
    let present =
        |defs: &Value, tool: &str| defs.as_array().unwrap().iter().any(|v| v["name"] == tool);
    assert!(present(&defs, "local__read"));
    assert!(!present(&defs, "local__delete"));
    r.send("mcp.disconnect", id).await.unwrap();
    assert!(!present(
        &r.send("tools.list", json!({})).await.unwrap(),
        "local__read"
    ));
}

#[tokio::test]
async fn complete_presets_have_reviewable_setup_and_unique_names() {
    let mut rig = Rig::new();
    let list = rig.send("mcp.list", json!({})).await.unwrap();
    let catalog = list["presets"].as_array().unwrap();
    assert!(catalog.len() >= 52);
    let mut ids = std::collections::HashSet::new();
    for p in catalog {
        let id = p["id"].as_str().unwrap();
        assert!(ids.insert(id));
        assert!(p["docs"].as_str().unwrap().starts_with("https://"));
        assert!(p["category"].is_string());
        assert!(!p["label"].as_str().unwrap().is_empty(), "{id}");
        // `target`: where a program on this computer usually listens.
        let address = p["url"].as_str().or(p["target"].as_str());
        if let Some(url) = address {
            let s = regent_tools::infra::connectors::Server {
                url: Some(url.into()),
                ..Default::default()
            };
            s.validate(id).unwrap_or_else(|why| panic!("{id}: {why}"));
            assert!(!url.contains(":8000"), "{id}: Regent's voice is there");
        }
        // A program is chosen by its owner; its arguments are ours.
        if let Some(args) = p["args"].as_array() {
            assert_eq!(p["transport"], "stdio", "{id}");
            let program = std::env::current_exe().unwrap();
            let s = regent_tools::infra::connectors::Server {
                command: Some(program.with_extension("exe").display().to_string()),
                args: args.iter().map(|a| a.as_str().unwrap().into()).collect(),
                ..Default::default()
            };
            s.validate(id).unwrap_or_else(|why| panic!("{id}: {why}"));
        }
        if p["registeredClient"] == true {
            assert_eq!(p["status"], "authorization_required", "{id}");
        }
        if p["url"].is_string() {
            assert!(matches!(
                p["status"].as_str(),
                Some("available" | "authorization_required")
            ));
        } else {
            assert!(p["hint"].is_string());
            assert!(matches!(p["transport"].as_str(), Some("stdio" | "http")));
        }
    }
    for id in [
        "playwright",
        "gmail",
        "after-effects",
        "premiere-pro",
        "photoshop",
        "davinci-resolve",
        "paypal",
    ] {
        assert!(ids.contains(id));
    }
}

#[tokio::test]
async fn login_requires_a_reviewed_https_target_and_current_revision() {
    let mut rig = Rig::new();
    rig.send(
        "mcp.add",
        json!({"name":"local","url":"http://localhost:5111/mcp"}),
    )
    .await
    .unwrap();
    let list = rig.send("mcp.list", json!({})).await.unwrap();
    for rev in [json!("expired"), list["servers"][0]["revision"].clone()] {
        let reply = rig
            .send("mcp.authorize", json!({"name":"local","revision":rev}))
            .await
            .unwrap_err();
        assert_eq!(reply["code"], -32602);
    }
}

include!("mcp_edit.rs");
include!("connectors_known.rs");

/// A server that takes the call and never says a word.
#[tokio::test]
async fn a_connector_that_never_answers_holds_up_nothing_else() {
    let mut r = Rig::new();
    let silent = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/mcp", silent.local_addr().unwrap());
    r.send("mcp.add", json!({"name":"docs","url":url}))
        .await
        .unwrap();
    let seen = r.send("mcp.list", json!({})).await.unwrap();
    let docs = json!({"name":"docs","revision":seen["servers"][0]["revision"]});
    let engine = std::sync::Arc::new(r.engine);
    let ask = |id: i64, method: &str, params: Value| -> RpcRequest {
        serde_json::from_value(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
            .unwrap()
    };
    let both = async {
        engine.accept(ask(1, "mcp.connect", docs)).await;
        silent.accept().await.unwrap(); // it is really waiting for that server
        engine.accept(ask(2, "health", json!({}))).await;
        r.rx.recv().await.unwrap()
    };
    let first = tokio::time::timeout(std::time::Duration::from_secs(10), both)
        .await
        .expect("health is answered while the connector waits");
    let first: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(first["id"], 2, "{first}");
}
