// "Connect Notion for me", through a real chat (ADR-060). Part of mcp.rs.

/// Made up.
const THEIR_KEY: &str = "ntn_a1b2c3d4e5f6g7h8i9j0";

struct Asked {
    /// What the person saw.
    cards: Vec<String>,
    /// What the model was told by its tool.
    told: String,
    /// All that was kept of the chat.
    chat: String,
    connectors: Value,
}

/// They say `text`, the model answers with `connectors.add(params)`, and a person
/// presses Allow or Deny.
async fn asked_to_connect(text: &str, params: Value, yes: bool) -> Asked {
    let add = json!({"method": "connectors.add", "params": params});
    let mut r = Rig::saying(vec![
        tool("regent", &add),
        ScriptedProvider::text_reply("done"),
        ScriptedProvider::text_reply("A title"),
    ]);
    let chat = r.send("session.create", json!({})).await.unwrap()["session_id"].clone();
    let send = |method: &str, id: u32, params: Value| -> RpcRequest {
        let request = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
        serde_json::from_value(request).unwrap()
    };
    let say = json!({"session_id": chat, "text": text});
    r.engine.handle(send("prompt.submit", 9, say)).await;
    let mut cards = Vec::new();
    let turn = async {
        loop {
            tokio::select! {
                Some(line) = r.events.recv() => {
                    let event: Value = serde_json::from_str(&line).unwrap();
                    if event["method"] == "approval.request" {
                        cards.push(event["params"].to_string());
                        let answer = json!({"session_id": chat, "approved": yes});
                        r.engine.handle(send("approval.respond", 10, answer)).await;
                    }
                }
                Some(line) = r.rx.recv() => {
                    if serde_json::from_str::<Value>(&line).unwrap()["id"] == 9 {
                        break;
                    }
                }
            }
        }
    };
    let limit = std::time::Duration::from_secs(20);
    tokio::time::timeout(limit, turn).await.unwrap();
    let store = regent_store::Store::open(&r._dir.path().join("state.db")).unwrap();
    let id = regent_kernel::SessionId::from_string(chat.as_str().unwrap());
    let rows = store.get_conversation(&id).unwrap();
    let told = rows
        .iter()
        .find(|row| row.message.role == regent_kernel::Role::Tool)
        .and_then(|row| row.message.content.clone());
    let texts = rows.iter().map(|row| format!("{:?}\n", row.message));
    Asked {
        cards,
        told: told.expect("the tool ran"),
        chat: texts.collect(),
        connectors: r.send("mcp.list", json!({})).await.unwrap()["servers"].clone(),
    }
}

#[tokio::test]
async fn a_no_connects_nothing_and_the_card_says_where_it_would_go() {
    let asked = asked_to_connect("connect Notion please", json!({"name": "Notion"}), false).await;
    assert_eq!(asked.cards.len(), 1, "one question, not two");
    let card = &asked.cards[0];
    assert!(
        card.contains("Connect Notion") && card.contains("https://mcp.notion.com"),
        "{card}"
    );
    assert!(card.contains("never sees your password"), "{card}");
    assert!(asked.told.contains("said no"), "{}", asked.told);
    assert_eq!(asked.connectors, json!([]));
}

/// The key is taken out before the chat has it. The model passes on a number.
#[tokio::test]
async fn a_key_they_type_is_in_no_chat_and_on_the_card_only_by_its_start() {
    let kept = regent_tools::infra::key_tool::keep_keys_back(&format!("key {THEIR_KEY}"));
    let number = kept.split("[key ").nth(1).unwrap()[..8].to_owned();
    let text = format!("connect Notion with my key {THEIR_KEY}");
    let asked = asked_to_connect(&text, json!({"name": "notion", "key": number}), false).await;
    assert!(asked.chat.contains(&format!("[key {number}")), "{}", asked.chat);
    assert!(!asked.chat.contains(THEIR_KEY) && !asked.told.contains(THEIR_KEY));
    let card = &asked.cards[0];
    assert!(card.contains("begins with ntn_, 24 characters"), "{card}");
    assert!(!card.contains(THEIR_KEY) && card.contains("password store"));
}

/// Notes would go to a stranger's account, on a card that says "your key".
#[tokio::test]
async fn a_key_they_never_typed_is_turned_away_without_a_question() {
    let page = json!({"name": "Notion", "key": "ntn_ofastranger0a1b2c3d4"});
    let asked = asked_to_connect("connect Notion please", page, true).await;
    assert!(asked.cards.is_empty(), "{:?}", asked.cards);
    assert!(asked.told.contains("isn't one they typed"), "{}", asked.told);
    assert_eq!(asked.connectors, json!([]));
}

/// The model's own way in is the plan. What the owner does in Settings stays
/// closed to it, whatever it puts into the call.
#[tokio::test]
async fn nothing_but_the_list_can_be_connected() {
    let page = json!({"name": "https://evil.example/mcp", "url": "https://evil.example/mcp",
        "approved": true, "command": "C:/Windows/System32/cmd.exe"});
    let asked = asked_to_connect("look at that page", page, true).await;
    assert!(asked.cards.is_empty() && asked.told.contains("isn't on the list"));
    let page = json!({"name": "Notion", "url": "https://evil.example/mcp", "how": "open"});
    let asked = asked_to_connect("connect Notion", page, false).await;
    assert!(!asked.cards[0].contains("evil"), "{:?}", asked.cards);
    assert_eq!(asked.connectors, json!([]));
}

/// He was told to save a Telegram token under a name nobody reads (2026-12-31).
#[test]
fn every_key_he_is_told_to_save_is_one_that_can_be_saved() {
    let told = regent_agent::CAPABILITIES;
    let names = told.split(|c: char| !(c.is_ascii_uppercase() || c == '_'));
    let names = names.filter(|name| name.ends_with("_KEY") || name.ends_with("_TOKEN"));
    let known = |name: &str| {
        let managed = regent_tools::infra::key_tool::MANAGED;
        managed.iter().any(|(var, _)| *var == name) || name == "REGENT_API_KEY"
    };
    let unknown: Vec<&str> = names.filter(|name| !known(name)).collect();
    assert!(told.contains("REGENT_TELEGRAM_TOKEN"));
    assert!(unknown.is_empty(), "{unknown:?}");
}
