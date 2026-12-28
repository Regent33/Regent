//! A card's whole way through a real engine (ADR-054): started by hand while
//! the switch is off, several agents at once, stopped, sent back, remembered.

use crate::helpers::ScriptedProvider;
use crate::routing::make_manager_with_factory;
use async_trait::async_trait;
use regent_deacon::{
    DeaconConfig, Dispatcher, RpcRequest, SessionManager, Takes, spawn_board_dispatcher,
};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::sync::{Semaphore, watch};

/// Answers "done" once it is let through, and keeps what it was asked.
struct Gate {
    open: Semaphore,
    asked: Mutex<Vec<String>>,
}

#[async_trait]
impl ChatProvider for Gate {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let last = serde_json::to_string(&req.messages.last()).unwrap();
        let asked = format!("{}\n{last}", req.system);
        self.asked.lock().unwrap().push(asked);
        self.open.acquire().await.unwrap().forget();
        Ok(ScriptedProvider::text_reply("Nine dishes, all translated"))
    }
    fn model(&self) -> &str {
        "gate"
    }
}

struct Rig {
    _dir: TempDir,
    gate: Arc<Gate>,
    sessions: Arc<SessionManager>,
    _config: watch::Sender<Arc<DeaconConfig>>,
}

impl Rig {
    fn new() -> Self {
        Self::that(Takes::Due)
    }

    fn that(takes: Takes) -> Self {
        let dir = TempDir::new().unwrap();
        let gate = Arc::new(Gate {
            open: Semaphore::new(0),
            asked: Mutex::default(),
        });
        let provider = Arc::clone(&gate);
        let factory: regent_deacon::ProviderFactory =
            Arc::new(move |_: &str| Arc::clone(&provider) as Arc<dyn ChatProvider>);
        let sessions = make_manager_with_factory(&dir, "gate", factory);
        let store = regent_store::Store::open(&dir.path().join("state.db")).unwrap();
        let config = watch::Sender::new(Arc::new(DeaconConfig::default()));
        spawn_board_dispatcher(
            Arc::new(store),
            Arc::clone(&sessions),
            dir.path().to_path_buf(),
            config.subscribe(),
            takes,
        );
        Self {
            _dir: dir,
            gate,
            sessions,
            _config: config,
        }
    }

    /// Asks as the owner's App would.
    async fn ask(&self, method: &str, params: Value) -> Value {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let request = RpcRequest {
            jsonrpc: "2.0".into(),
            method: method.into(),
            params,
            id: Some(json!(1)),
        };
        Dispatcher::new(Arc::clone(&self.sessions), tx)
            .handle(request)
            .await;
        let answer: Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
        assert!(answer["error"].is_null(), "{method}: {answer}");
        answer["result"].clone()
    }

    async fn card(&self, id: &Value) -> Value {
        self.ask("kanban.show", json!({ "id": id })).await
    }

    /// A card for `agent`, started.
    async fn started(&self, agent: &str) -> Value {
        self.ask("agents.set", json!({ "name": agent })).await;
        let card = json!({ "title": "Translate the menu", "agent": agent });
        let id = self.ask("kanban.create", card).await["id"].clone();
        assert_eq!(
            self.ask("kanban.start", json!({ "id": id })).await["ok"],
            true
        );
        id
    }

    async fn until(&self, id: &Value, what: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..100 {
            let card = self.card(id).await;
            if what(&card) {
                return card;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("it never came to that: {}", self.card(id).await);
    }
}

#[tokio::test]
async fn two_agents_work_at_once_while_the_switch_is_off() {
    let rig = Rig::new();
    let (one, two) = (rig.started("cook").await, rig.started("clerk").await);
    let left = json!({ "title": "Not started", "agent": "cook" });
    let left = rig.ask("kanban.create", left).await["id"].clone();
    for id in [&one, &two] {
        let card = rig.until(id, |card| card["running"] == true).await;
        assert_eq!(card["status"], "in_progress");
        let moved = json!({ "id": id, "status": "done" });
        assert_eq!(rig.ask("kanban.set_status", moved).await["ok"], false);
    }
    rig.gate.open.add_permits(2);
    for id in [&one, &two] {
        let card = rig.until(id, |card| card["status"] == "in_review").await;
        assert_eq!(card["result"], "Nine dishes, all translated");
        assert_eq!(card["running"], false);
    }
    assert_eq!(rig.card(&left).await["status"], "todo", "nobody started it");
    assert_eq!(
        rig.ask("kanban.accept", json!({ "id": one })).await["ok"],
        true
    );
    assert_eq!(rig.card(&one).await["status"], "done");
    let (news, _) = rig.sessions.jobs().pending_updates();
    assert!(
        news.contains("clerk") && !news.contains("cook"),
        "accepted is read: {news}"
    );
}

/// `regent ask` and other one-command engines end with their command: a card
/// somebody else started would end half done.
#[tokio::test]
async fn an_engine_for_one_command_takes_only_the_card_started_through_it() {
    let rig = Rig::that(Takes::ItsOwn);
    let store = regent_store::Store::open(&rig._dir.path().join("state.db")).unwrap();
    store.ensure_board("default").unwrap();
    store
        .create_card(("theirs", "default"), ("x", ""), Some("clerk"), true)
        .unwrap();
    store.want_card("theirs").unwrap();
    let id = rig.started("cook").await;
    rig.until(&id, |card| card["running"] == true).await;
    assert_eq!(rig.card(&json!("theirs")).await["status"], "todo");
}

#[tokio::test]
async fn a_running_card_can_be_stopped() {
    let rig = Rig::new();
    let id = rig.started("cook").await;
    rig.until(&id, |card| card["running"] == true).await;
    assert_eq!(
        rig.ask("kanban.remove", json!({ "id": id })).await["ok"],
        false
    );
    assert_eq!(
        rig.ask("kanban.stop", json!({ "id": id })).await["ok"],
        true
    );
    let card = rig.until(&id, |card| card["status"] == "blocked").await;
    assert_eq!(card["error"], "stopped before it was finished");
    assert_eq!(
        rig.ask("kanban.remove", json!({ "id": id })).await["ok"],
        true
    );
}

/// The emergency stop reached every chat, and not the agents on the board.
#[tokio::test]
async fn the_emergency_stop_stops_every_agent_too() {
    let rig = Rig::new();
    let (cook, clerk) = (rig.started("cook").await, rig.started("clerk").await);
    for id in [&cook, &clerk] {
        rig.until(id, |card| card["running"] == true).await;
    }
    assert_eq!(rig.sessions.stop_cards(), 2);
    for id in [&cook, &clerk] {
        let card = rig.until(id, |card| card["running"] == false).await;
        assert_eq!(card["error"], "stopped before it was finished");
    }
    assert_eq!(rig.sessions.stop_cards(), 0, "nothing is left to stop");
}

/// Owner, 2026-12-26: "Does Regent support messaging an agent as well? Like
/// for changes and stuff?"
#[tokio::test]
async fn an_agent_can_be_told_something_while_it_works() {
    let rig = Rig::new();
    let id = rig.started("cook").await;
    let words = json!({ "id": id, "text": "Use grams, not ounces" });
    rig.until(&id, |card| card["running"] == true).await;
    let told = rig.ask("kanban.tell", words.clone()).await;
    assert_eq!(told["ok"], true, "{told}");
    // It is about to answer: it reads the words first, and goes on with them.
    rig.gate.open.add_permits(2);
    let card = rig.until(&id, |card| card["status"] == "in_review").await;
    let asked = rig.gate.asked.lock().unwrap().join("\n");
    let result = card["result"].as_str().unwrap();
    assert!(
        asked.contains("Use grams, not ounces") || result.contains("Use grams, not ounces"),
        "neither read nor said to be unread: {result}"
    );
    assert!(
        asked.contains("the user sent this while you work"),
        "{asked}"
    );
    // Nobody works on it now.
    assert_eq!(rig.ask("kanban.tell", words).await["ok"], false);
}

#[tokio::test]
async fn a_waiting_card_can_be_corrected_and_one_at_work_cannot() {
    let rig = Rig::new();
    let made = rig
        .ask("kanban.create", json!({ "title": "Buy milk" }))
        .await;
    let id = made["id"].as_str().unwrap().to_owned();
    let words = json!({ "id": id, "title": " Buy oat milk ", "body": "Two bottles" });
    assert_eq!(rig.ask("kanban.edit", words).await["ok"], true);
    let card = rig.ask("kanban.show", json!({ "id": id })).await;
    assert_eq!(card["title"], "Buy oat milk");
    assert_eq!(card["description"], "Two bottles");

    let id = rig.started("cook").await;
    rig.until(&id, |card| card["running"] == true).await;
    let late = json!({ "id": id, "title": "Something else" });
    assert_eq!(rig.ask("kanban.edit", late).await["ok"], false);
    rig.gate.open.add_permits(1);
}

#[tokio::test]
async fn sent_back_it_is_done_again_and_the_words_stay_with_the_agent() {
    let rig = Rig::new();
    let id = rig.started("cook").await;
    rig.gate.open.add_permits(1);
    rig.until(&id, |card| card["status"] == "in_review").await;
    let words = "Keep the French names";
    let back = json!({ "id": id, "words": words });
    assert_eq!(
        rig.ask("kanban.send_back", back).await,
        json!({ "ok": true, "remembered": true })
    );
    rig.gate.open.add_permits(1);
    rig.until(&id, |card| {
        card["status"] == "in_review" && card["feedback"] == words
    })
    .await;
    let asked = rig.gate.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 2);
    assert!(!asked[0].contains("What you remember"));
    assert!(asked[1].contains("It came back with these words"));
    assert!(asked[1].contains(r#"the person said: "Keep the French names""#));
    let notes = rig.ask("agents.notes", json!({ "name": "cook" })).await;
    assert_eq!(notes["notes"][0]["source"], "sent_back");
    assert_eq!(notes["used"], words.len());
    let agents = rig.ask("agents.list", json!({})).await;
    assert_eq!(agents[0]["notes"], json!({ "kept": 1, "waiting": 0 }));
}

#[tokio::test]
async fn only_the_owner_decides_what_an_agent_believes_and_may_read() {
    let rig = Rig::new();
    rig.ask("agents.set", json!({ "name": "cook" })).await;
    rig.sessions
        .install_admin(regent_deacon::AdminDeps::default());
    let admin = |method: &'static str, params: Value| {
        let sessions = Arc::clone(&rig.sessions);
        async move { sessions.run_admin_command(method, params, false).await }
    };
    let note = json!({ "name": "cook", "note": "The kitchen closes at nine" });
    admin("agents.remember", note).await.unwrap();
    let reads = json!({ "name": "cook", "reads_owner": true });
    assert!(admin("agents.set", reads.clone()).await.is_err());
    let notes = rig.ask("agents.notes", json!({ "name": "cook" })).await;
    assert_eq!(notes["notes"][0]["waits"], true, "it asks first");
    let id = notes["notes"][0]["id"].clone();
    let yes = json!({ "name": "cook", "id": id });
    assert!(admin("agents.keep_note", yes.clone()).await.is_err());
    assert_eq!(rig.ask("agents.keep_note", yes).await["ok"], true);
    rig.ask("agents.set", reads).await;
    let cook = rig.ask("agents.show", json!({ "name": "cook" })).await;
    assert_eq!(
        (&cook["learns"], &cook["reads_owner"]),
        (&json!(true), &json!(true))
    );
}
