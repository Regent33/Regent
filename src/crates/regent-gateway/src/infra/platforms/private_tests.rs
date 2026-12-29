//! Which chats nobody else reads: only there Regent says an operator code.

use super::telegram::wire::parse_updates;
use crate::domain::contracts::WebhookAdapter;
use crate::*;
use serde_json::{Value, json};

fn is_private(app: &dyn WebhookAdapter, body: &Value) -> bool {
    let events = app.parse_webhook(body.to_string().as_bytes()).unwrap();
    assert_eq!(events.len(), 1, "{}", app.platform());
    events[0].private
}

/// Each app with a message in a chat of two, and the same in a room.
#[test]
fn a_room_is_told_from_a_private_chat() {
    let slack = |room: &str| {
        json!({"type": "event_callback", "authorizations": [{"user_id": "ME"}], "event":
            {"type": "message", "channel_type": room, "channel": "C", "user": "U", "text": "<@ME> hi"}})
    };
    let line = |source: Value| json!({"events": [{"type": "message", "source": source, "message": {"text": "hi"}}]});
    let feishu = |kind: &str| {
        json!({"header": {"event_type": "im.message.receive_v1"}, "event":
            {"message": {"chat_id": "oc", "chat_type": kind, "content": "{\"text\":\"hi\"}"}}})
    };
    let google = |kind: &str| {
        json!({"type": "MESSAGE", "message":
            {"text": "hi", "sender": {"name": "users/1"}, "space": {"name": "spaces/1", "type": kind}}})
    };
    let teams = |kind: &str| {
        json!({"type": "message", "text": "hi", "from": {"id": "u"},
            "conversation": {"id": "c", "conversationType": kind}})
    };
    let apps: [(&dyn WebhookAdapter, Value, Value); 5] = [
        (&SlackAdapter::new("s", "t"), slack("im"), slack("channel")),
        (
            &LineAdapter::new("s", "t"),
            line(json!({"userId": "U"})),
            // Somebody who hasn't agreed to show who they are has no userId.
            line(json!({"groupId": "G"})),
        ),
        (
            &FeishuAdapter::new("t", None, None),
            feishu("p2p"),
            feishu("group"),
        ),
        (&GoogleChatAdapter::new("1"), google("DM"), google("ROOM")),
        (&TeamsAdapter::new("t"), teams("personal"), teams("channel")),
    ];
    for (app, alone, room) in apps {
        assert!(is_private(app, &alone), "{}", app.platform());
        assert!(!is_private(app, &room), "{}", app.platform());
    }
    // These have nothing but rooms: a public channel, a card, an issue.
    let mattermost = json!({"channel_id": "c", "user_id": "u", "text": "hi"});
    assert!(!is_private(
        &MattermostAdapter::new("u", "v", "b"),
        &mattermost
    ));
    let trello = json!({"action": {"type": "commentCard", "data": {"text": "hi"}}});
    assert!(!is_private(&TrelloAdapter::new("s", "k", "t"), &trello));

    let telegram = |chat: i64| {
        let message = json!({"text": "hi", "chat": {"id": chat}, "from": {"id": 7}});
        parse_updates(&json!({"result": [{"message": message}]}))[0].private
    };
    assert!(telegram(7) && !telegram(-100));
}
