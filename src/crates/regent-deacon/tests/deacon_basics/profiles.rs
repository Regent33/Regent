//! `profile.rename`, `profile.delete` and `picture.*`, the way the App and the
//! terminal call them.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{AdminDeps, Dispatcher, RpcRequest};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

struct Desk {
    dispatcher: Dispatcher,
    replies: UnboundedReceiver<String>,
    notices: UnboundedReceiver<String>,
    _dir: TempDir,
}

impl Desk {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let (manager, notices) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
        let (tx, replies) = unbounded_channel();
        Self {
            dispatcher: Dispatcher::new(Arc::clone(&manager), tx),
            replies,
            notices,
            _dir: dir,
        }
    }

    async fn ask(&mut self, method: &str, params: Value) -> Value {
        self.dispatcher
            .handle(RpcRequest {
                jsonrpc: "2.0".into(),
                method: method.into(),
                params,
                id: Some(json!(1)),
            })
            .await;
        serde_json::from_str(&self.replies.try_recv().unwrap()).unwrap()
    }

    /// What was announced since the last look.
    fn announced(&mut self) -> Vec<String> {
        let mut seen = Vec::new();
        while let Ok(line) = self.notices.try_recv() {
            let event: Value = serde_json::from_str(&line).unwrap();
            seen.push(event["method"].as_str().unwrap().to_owned());
        }
        seen
    }
}

const TEAPOT: &str = r#"{"shape":"teapot","color":"sky","face":"wink"}"#;

#[tokio::test]
async fn a_profile_is_made_changed_renamed_and_deleted() {
    let mut desk = Desk::new();
    desk.ask("profile.create", json!({"name": "work"})).await;
    desk.ask("profile.switch", json!({"name": "work"})).await;
    desk.ask("persona.set", json!({"key": "soul", "content": "calm"}))
        .await;
    let look: Value = serde_json::from_str(TEAPOT).unwrap();
    let set = json!({"owner": "profile", "name": "work", "look": look});
    let reply = desk.ask("picture.set", set).await;
    assert_eq!(reply["result"]["picture"], look);
    assert_eq!(desk.announced(), ["pictures.changed"]);

    let reply = desk
        .ask("profile.rename", json!({"name": "work", "to": "office"}))
        .await;
    assert_eq!(reply["result"], json!({"ok": true, "name": "office"}));
    let list = desk.ask("profile.list", json!({})).await;
    assert_eq!(
        list["result"],
        json!({"profiles": ["default", "office"], "active": "office"})
    );
    let soul = desk.ask("persona.get", json!({"key": "soul"})).await;
    assert_eq!(soul["result"]["content"], "calm");
    let pictures = desk.ask("picture.list", json!({})).await;
    assert_eq!(
        pictures["result"],
        json!([{"owner": "profile", "name": "office", "picture": look}])
    );

    let reply = desk.ask("profile.delete", json!({"name": "office"})).await;
    assert_eq!(reply["result"], json!({"ok": true, "active": "default"}));
    let pictures = desk.ask("picture.list", json!({})).await;
    assert_eq!(pictures["result"], json!([]));
    assert_eq!(desk.announced(), ["pictures.changed"; 2]);
}

#[tokio::test]
async fn what_cannot_be_done_is_said_in_plain_words_and_changes_nothing() {
    let mut desk = Desk::new();
    desk.ask("profile.create", json!({"name": "work"})).await;
    let look: Value = serde_json::from_str(TEAPOT).unwrap();
    for (method, params, why) in [
        ("profile.delete", json!({"name": "default"}), "main profile"),
        (
            "profile.delete",
            json!({"name": "nope"}),
            "no profile named",
        ),
        ("profile.delete", json!({}), "needs 'name'"),
        (
            "profile.rename",
            json!({"name": "default", "to": "x"}),
            "keeps its name",
        ),
        (
            "profile.rename",
            json!({"name": "work", "to": "A b"}),
            "without capitals",
        ),
        ("profile.rename", json!({"name": "work"}), "'to'"),
        ("profile.create", json!({"name": "work"}), "already"),
        (
            "picture.set",
            json!({"owner": "agent", "name": "work", "look": look}),
            "no agent named",
        ),
        (
            "picture.set",
            json!({"owner": "profile", "name": "work"}),
            "one of",
        ),
        (
            "picture.set",
            json!({"owner": "profile", "name": "work", "look": look, "photo": "AAAA"}),
            "one of",
        ),
    ] {
        let reply = desk.ask(method, params.clone()).await;
        assert_eq!(reply["error"]["code"], -32602, "{method} {params}");
        let said = reply["error"]["message"].as_str().unwrap();
        assert!(said.contains(why), "{method} {params}: {said}");
        assert!(!said.starts_with("store:"), "{said}");
    }
    let list = desk.ask("profile.list", json!({})).await;
    assert_eq!(list["result"]["profiles"], json!(["default", "work"]));
    assert!(desk.announced().is_empty());
}

/// Regent himself may rename a profile, but erasing what one knows is the
/// owner's to do.
#[tokio::test]
async fn regent_cannot_delete_a_profile_by_himself() {
    let dir = TempDir::new().unwrap();
    let (manager, _notices) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    manager.install_admin(AdminDeps::default());
    manager.profile_create("work").unwrap();
    let name = json!({"name": "work"});
    let refused = manager.run_admin_command("profile.delete", name, false);
    assert!(refused.await.unwrap_err().contains("owner-only"));
    let to = json!({"name": "work", "to": "office"});
    let renamed = manager.run_admin_command("profile.rename", to, false);
    assert_eq!(renamed.await.unwrap()["name"], "office");
}
