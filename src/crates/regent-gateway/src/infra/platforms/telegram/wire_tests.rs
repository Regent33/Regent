use super::*;

#[test]
fn parses_text_updates_and_skips_non_text() {
    let body = json!({"ok": true, "result": [
        {"update_id": 7, "message": {
            "text": "hello", "chat": {"id": -100123}, "from": {"id": 42}}},
        {"update_id": 8, "message": {"photo": [], "chat": {"id": 1}, "from": {"id": 2}}},
        {"update_id": 9, "edited_message": {"text": "x"}}
    ]});
    let events = parse_updates(&body);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].chat_id, "-100123");
    assert_eq!(events[0].user_id, "42");
    assert_eq!(events[0].text, "hello");
    assert_eq!(events[0].user_key(), "telegram:42");
}

#[test]
fn a_question_is_a_message_with_two_buttons() {
    let message = OutboundMessage {
        chat_id: "5".into(),
        text: "hi".into(),
    };
    let payload = ask_payload(&message);
    assert_eq!(
        (&payload["chat_id"], &payload["text"]),
        (&json!("5"), &json!("hi"))
    );
    let buttons = &payload["reply_markup"]["inline_keyboard"][0];
    assert_eq!(buttons[0]["callback_data"], "/approve");
    assert_eq!(buttons[1]["callback_data"], "/deny");
    assert!(send_payload(&message).get("reply_markup").is_none());
}

#[test]
fn a_pressed_button_is_the_command_of_whoever_pressed_it() {
    let update = json!({"callback_query": {"id": "q1", "from": {"id": 42}, "data": "/approve",
        "message": {"message_id": 9, "chat": {"id": -100}, "from": {"id": 1}}}});
    let pressed = pressed(&update).unwrap();
    assert_eq!(pressed.event.text, "/approve");
    assert_eq!(pressed.event.user_key(), "telegram:42", "not the bot");
    assert_eq!(pressed.event.chat_id, "-100");
    assert_eq!((pressed.id.as_str(), pressed.message_id), ("q1", Some(9)));
}

#[test]
fn in_a_group_the_bot_answers_only_when_it_is_meant() {
    let me = Me {
        id: 7,
        name: "My_Regent_bot".into(),
    };
    let said = |kind: &str, text: &str| json!({"chat": {"id": 1, "type": kind}, "text": text});
    assert!(is_for(&said("private", "hello"), &me));
    for (text, meant) in [
        ("hello everyone", false),
        ("hey @my_regent_bot what's up", true),
        ("/stop", true),
        ("/stop@my_regent_bot", true),
        ("/stop@other_bot", false),
        ("write to a@b.example", false),
    ] {
        assert_eq!(is_for(&said("supergroup", text), &me), meant, "{text}");
    }
    let mut answer = said("group", "yes please");
    answer["reply_to_message"] = json!({"from": {"id": 7}});
    assert!(is_for(&answer, &me), "an answer to the bot");
    let picture = json!({"chat": {"id": 1, "type": "group"}, "caption": "@My_Regent_Bot look"});
    assert!(is_for(&picture, &me));

    assert_eq!(without_name("/stop@My_Regent_bot", &me), "/stop");
    assert_eq!(without_name("@my_regent_bot hi", &me), "hi");
    assert_eq!(without_name("hi", &me), "hi");
}
