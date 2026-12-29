//! `/steer`, `/branch` and `/rollback`: words into a running turn, a copy of
//! a chat, and the files its last turn changed put back.

use crate::chat_rig::{Rig, rig};
use crate::helpers::ScriptedProvider;
use crate::worker_rig::{a_step, tool};
use regent_kernel::SessionId;
use regent_providers::ChatResponse;
use serde_json::{Value, json};
use std::sync::Arc;

fn say(text: &str) -> ChatResponse {
    ScriptedProvider::text_reply(text)
}

/// Starts a turn and waits until its model is asked for the first step.
async fn running(rig: &Rig, chat: &SessionId) -> tokio::task::JoinHandle<Result<String, String>> {
    let (sm, chat) = (Arc::clone(&rig.sm), chat.clone());
    let turn = async move { sm.run_turn(&chat, "tidy up").await };
    let turn = tokio::spawn(async { turn.await.map_err(|e| e.to_string()) });
    rig.asked().await;
    turn
}

#[tokio::test]
async fn a_steer_reaches_the_turn_that_is_running() {
    let rig = rig(vec![a_step(), say("tidied, tests too")], &[]);
    let chat = rig.chat().await;
    let steer = json!({ "session_id": chat.to_string(), "text": "the tests too" });
    let idle = rig.rpc("session.steer", steer.clone()).await;
    assert_eq!(idle["result"]["heard"], false, "nobody to tell: {idle}");

    let turn = running(&rig, &chat).await;
    let sent = rig.rpc("session.steer", steer).await;
    assert_eq!(sent["result"]["heard"], true, "{sent}");
    rig.go(2);
    assert_eq!(turn.await.unwrap().unwrap(), "tidied, tests too");
    assert!(rig.heard(1).ends_with("the tests too"), "{}", rig.heard(1));
}

/// Words for a turn that was stopped must not start the next one.
#[tokio::test]
async fn a_steer_dies_with_a_stopped_turn() {
    let rig = rig(vec![say("hello")], &[]);
    let chat = rig.chat().await;
    let turn = running(&rig, &chat).await;
    assert!(rig.sm.steer(&chat, "delete the drafts").await.unwrap());
    assert!(rig.sm.interrupt(&chat).await);
    turn.await.unwrap().unwrap_err();
    rig.go(1);
    rig.sm.run_turn(&chat, "hi").await.unwrap();
    let seen = rig.model.seen.lock().unwrap();
    let said = format!("{:?}", seen.last().unwrap().messages);
    assert!(!said.contains("delete the drafts"), "{said}");
}

#[tokio::test]
async fn a_branch_is_a_copy_that_goes_its_own_way() {
    let rig = rig(vec![say("Paris"), say("Rome")], &[]);
    rig.go(2);
    let chat = rig.chat().await;
    rig.sm.run_turn(&chat, "where to?").await.unwrap();
    let id = json!({ "session_id": chat.to_string() });
    let copy = rig.rpc("session.branch", id).await;
    let copy = copy["result"]["session_id"].as_str().unwrap().to_owned();
    let copy = SessionId::from_string(copy);
    assert_ne!(copy, chat);
    rig.sm.resume_session(copy.clone()).await.unwrap();
    rig.sm.run_turn(&copy, "somewhere else").await.unwrap();
    // The copy knew the earlier talk; the first chat knows nothing of the new.
    let count = |chat| {
        let store = rig.sm.store_handle();
        store.get_conversation(chat).unwrap().len()
    };
    assert_eq!((count(&chat), count(&copy)), (2, 4));
}

/// An outside chat's copy would forget who it was talking to.
#[tokio::test]
async fn only_the_owners_chats_can_be_branched() {
    let rig = rig(vec![], &[]);
    let outside = SessionId::generate();
    let store = rig.sm.store_handle();
    store
        .create_session(&outside, "webhook", Some("stepped"), None, None)
        .unwrap();
    let refused = rig.sm.branch(&outside).unwrap_err().to_string();
    assert!(refused.contains("your own chats"), "{refused}");
    let missing = SessionId::generate();
    assert!(rig.sm.branch(&missing).is_err());
}

fn write(path: &str, content: &str) -> ChatResponse {
    tool("write_file", &json!({ "path": path, "content": content }))
}

fn paths(answer: &Value) -> Vec<String> {
    let rows = answer["result"]["changes"].as_array();
    let rows = rows.unwrap_or_else(|| panic!("{answer}"));
    let name = |row: &Value| {
        let path = std::path::Path::new(row["path"].as_str().unwrap()).to_owned();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        format!("{} {name}", row["change"].as_str().unwrap())
    };
    rows.iter().map(name).collect()
}

#[tokio::test]
async fn a_rollback_puts_one_turns_files_back_at_a_time() {
    let script = vec![
        write("notes.txt", "first"),
        say("done"),
        write("notes.txt", "second"),
        write("new.txt", "made up"),
        say("done"),
        say("just talk"),
    ];
    let rig = rig(script, &[]);
    rig.go(6);
    let notes = rig.project.join("notes.txt");
    std::fs::write(&notes, "mine").unwrap();
    let chat = rig.chat().await;
    let id = json!({ "session_id": chat.to_string() });
    let nothing = rig.rpc("session.files", id.clone()).await;
    assert!(paths(&nothing).is_empty());
    for text in ["one", "two", "three"] {
        let ask = json!({ "session_id": chat.to_string(), "text": text });
        let answer = rig.rpc("prompt.submit", ask).await;
        assert!(answer["result"]["reply"].is_string(), "{answer}");
    }
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "second");

    // The last turn only talked; the one before it is the one put back.
    let list = rig.rpc("session.files", id.clone()).await;
    assert_eq!(paths(&list), ["created new.txt", "modified notes.txt"]);
    let back = rig.rpc("session.rollback", id.clone()).await;
    assert_eq!(paths(&back), ["created new.txt", "modified notes.txt"]);
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "first");
    assert!(!rig.project.join("new.txt").exists());

    rig.rpc("session.rollback", id.clone()).await;
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "mine");
    let done = rig.rpc("session.rollback", id.clone()).await;
    let why = done["error"]["message"].as_str().unwrap_or_default();
    assert!(why.contains("no file changes"), "{done}");

    let copies = rig.dir.path().join("jobs/chat").join(chat.as_str());
    assert!(copies.exists());
    rig.rpc("session.delete", id).await;
    assert!(!copies.exists(), "deleted with the chat");
    assert_eq!(rig.sm.active_sessions().await, 0, "nor learned from later");
}

#[tokio::test]
async fn nothing_is_put_back_under_a_running_turn() {
    let rig = rig(vec![say("done")], &[]);
    let chat = rig.chat().await;
    let turn = running(&rig, &chat).await;
    let id = json!({ "session_id": chat.to_string() });
    let refused = rig.rpc("session.rollback", id).await;
    let why = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(why.contains("stop it first"), "{refused}");
    rig.go(1);
    turn.await.unwrap().unwrap();
}

/// An agent talked into it must not talk to a turn or undo work by itself.
#[tokio::test]
async fn the_agent_has_none_of_these() {
    let rig = rig(vec![], &[]);
    rig.sm.install_admin(regent_deacon::AdminDeps::default());
    for method in ["steer", "branch", "files", "rollback"] {
        let method = format!("session.{method}");
        let refused = rig.sm.run_admin_command(&method, json!({}), false).await;
        assert!(refused.is_err(), "{method}");
    }
}
