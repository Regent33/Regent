//! Unit tests for the Discord connection's payloads and parsing.

use super::*;

const ME: &str = "B1";

fn heard(message: Value) -> Option<Heard> {
    message_of(&json!({"op": 0, "t": "MESSAGE_CREATE", "d": message}), ME)
}

#[test]
fn identify_carries_token_and_message_content_intent() {
    let p = identify_payload("bot-tok");
    assert_eq!(p["op"], 2);
    assert_eq!(p["d"]["token"], "bot-tok");
    // MESSAGE_CONTENT (1<<15) must be set or content is empty.
    assert_eq!(p["d"]["intents"].as_u64().unwrap() & (1 << 15), 1 << 15);
}

#[test]
fn heartbeat_uses_null_then_the_last_sequence() {
    assert!(heartbeat_payload(None)["d"].is_null());
    assert_eq!(heartbeat_payload(Some(7))["d"], 7);
}

#[test]
fn a_direct_message_is_heard_and_a_bots_is_not() {
    let said = heard(json!({
        "id": "M1", "channel_id": "C1", "content": "hi there", "author": {"id": "U1", "bot": false}
    }));
    let said = said.unwrap();
    assert_eq!(said.event.chat_id, "C1");
    assert_eq!(said.event.user_id, "U1");
    assert_eq!(said.event.text, "hi there");
    assert_eq!(said.message_id, "M1");

    let person = json!({"id": "U1"});
    for nothing in [
        json!({"id": "M2", "channel_id": "C1", "content": "x", "author": {"id": "B2", "bot": true}}),
        json!({"id": "M3", "channel_id": "C1", "content": "", "author": person}),
        // With no id it can't be reacted to, so it is no usable event.
        json!({"channel_id": "C1", "content": "hi", "author": person}),
    ] {
        assert!(heard(nothing.clone()).is_none(), "{nothing}");
    }
    let typing = json!({"op": 0, "t": "TYPING_START", "d": {}});
    assert!(message_of(&typing, ME).is_none());
}

/// People on a server talk to each other. Regent used to answer all of them.
#[test]
fn on_a_server_the_bot_answers_only_when_it_is_meant() {
    let said = |content: &str, more: Value| {
        let mut message = json!({"id": "M1", "channel_id": "C1", "guild_id": "G1",
            "content": content, "author": {"id": "U1"}});
        for (key, value) in more.as_object().unwrap() {
            message[key] = value.clone();
        }
        let event = heard(message)?.event;
        assert!(!event.private, "others read along");
        Some(event.text)
    };
    assert_eq!(said("hello all", json!({})), None);
    assert_eq!(
        said("<@B2> hello", json!({"mentions": [{"id": "B2"}]})),
        None
    );
    let named = said("<@B1> hello", json!({"mentions": [{"id": "B1"}]}));
    assert_eq!(named.as_deref(), Some("hello"));
    let answer = json!({"referenced_message": {"author": {"id": "B1"}}});
    assert_eq!(said("yes", answer).as_deref(), Some("yes"));
}

#[test]
fn a_picture_without_words_is_a_message_too() {
    let file = json!({"id": "A1", "filename": "cat.png", "url": "https://cdn/cat.png", "size": 9});
    let said = heard(json!({"id": "M1", "channel_id": "C1", "content": "",
        "author": {"id": "U1"}, "attachments": [file]}));
    let said = said.unwrap();
    assert!(said.event.private, "a direct chat has no server");
    let files = said.files;
    assert_eq!((files[0].name.as_str(), files[0].size), ("cat.png", 9));
}

#[test]
fn only_a_refusal_ends_the_connection_for_good() {
    assert!(closed(None).is_ok() && closed(Some(1001)).is_ok());
    for code in [4004, 4014] {
        assert!(matches!(closed(Some(code)), Err(GatewayError::Refused(_))));
    }
    let hello = json!({"op": 0, "t": "READY", "d": {"user": {"id": "B1"}}});
    assert_eq!(ready(&hello).as_deref(), Some("B1"));
}
