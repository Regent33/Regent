//! A chat in Telegram, end to end.

use crate::files::PNG;
use crate::pretend_mcp::Mcp;
use crate::rig::{Home, OWNER, config};
use crate::standins::{BOT, BOT_NAME, Model, Reply, Telegram, until};
use serde_json::json;

const STRANGER: i64 = 99;

#[test]
fn a_message_is_answered_and_a_strangers_costs_nothing() {
    let model = Model::saying("**Hello** back");
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _gateway = home.gateway();

    telegram.writes(STRANGER, "hello");
    assert!(telegram.hears(1)[0].contains("Not authorized"));
    assert!(model.asked().is_empty(), "nobody pays for a stranger");

    telegram.writes(OWNER, "hello");
    // Telegram would show the stars.
    assert_eq!(telegram.hears(2)[1], "Hello back");
    let typing = telegram.calls("sendChatAction");
    assert_eq!(typing[0].body["chat_id"], OWNER.to_string());
    let asked = model.asked()[0].body.to_string();
    assert!(asked.contains("reached over a messaging app"), "{asked}");
    // It is one of the engine's chats, under its app, so the App can show it.
    let chats = home
        .engine()
        .ask("session.list", json!({"user_facing": true}))
        .unwrap();
    assert_eq!(chats[0]["source"], "telegram");
}

#[test]
fn a_long_answer_comes_in_parts_telegram_takes() {
    let model = Model::open(|_| Reply::Say("A line of an answer.\n".repeat(500)));
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _gateway = home.gateway();
    telegram.writes(OWNER, "tell me everything");
    let said = telegram.hears(3);
    assert!(said.iter().all(|part| part.chars().count() <= 4096));
    assert_eq!(said.concat().matches("A line of an answer.").count(), 500);
}

#[test]
fn a_file_comes_in_and_one_goes_out() {
    let model = Model::open(|asked| {
        if asked.after_a_tool() {
            return Reply::Say("Sent.".to_owned());
        }
        // Whatever came in, it sends back.
        let words = asked.words();
        let path = words
            .split("[attachment saved to: ")
            .nth(1)
            .and_then(|rest| rest.split(']').next());
        match path {
            Some(path) => Reply::Use("send_file", json!({"path": path, "caption": "yours"})),
            None => Reply::Say("no file".to_owned()),
        }
    });
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _gateway = home.gateway();
    let sends = |kind: &str, file: serde_json::Value| {
        telegram.arrives(
            "message",
            json!({"message_id": 6, kind: file, "caption": "look",
            "chat": {"id": OWNER, "type": "private"}, "from": {"id": OWNER}}),
        );
    };

    telegram.has_file("doc1", b"made-up report");
    sends(
        "document",
        json!({"file_id": "doc1", "file_name": "report.txt"}),
    );
    telegram.hears(1);
    let upload = &telegram.calls("sendDocument")[0].raw;
    assert!(
        upload.contains("made-up report") && upload.contains("yours"),
        "{upload}"
    );

    // A picture is shown as one, not as a file to download.
    telegram.has_file("pic1", PNG);
    sends("photo", json!([{"file_id": "small"}, {"file_id": "pic1"}]));
    telegram.hears(2);
    assert_eq!(telegram.calls("sendPhoto").len(), 1);
}

/// A connector that changes something asks in the chat, with two buttons, and
/// only the operator's yes counts.
#[test]
fn a_risky_action_waits_for_the_button() {
    let model = Model::open(|asked| match asked.after_a_tool() {
        true => Reply::Say("That was it.".into()),
        false => Reply::Use("notes__write", json!({"text": "milk"})),
    });
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let notes = Mcp::open("write", false, "written");
    let mut app = home.engine();
    let added = json!({"name": "notes", "url": notes.url()});
    app.ask("mcp.add", added).unwrap();
    let listed = app.ask("mcp.list", json!({})).unwrap();
    let revision = &listed["servers"][0]["revision"];
    app.ask(
        "mcp.connect",
        json!({"name": "notes", "revision": revision}),
    )
    .unwrap();
    app.ask("mcp.set", json!({"name": "notes", "allow_chat": true}))
        .unwrap();
    let _gateway = home.gateway();
    let presses = |who: i64, what: &str| {
        telegram.arrives(
            "callback_query",
            json!({"id": "q1", "from": {"id": who}, "data": what,
            "message": {"message_id": 1, "chat": {"id": OWNER}, "from": {"id": BOT}}}),
        );
    };

    for (what, answer, written) in [("/deny", "Denied.", 0), ("/approve", "Approved", 1)] {
        let before = telegram.said().len();
        telegram.writes(OWNER, "write down milk");
        let question = telegram.hears(before + 1).pop().unwrap();
        assert!(
            question.contains("notes__write wants to run a dangerous action"),
            "{question}"
        );
        let sent = telegram.calls("sendMessage").pop().unwrap();
        let buttons = &sent.body["reply_markup"]["inline_keyboard"][0];
        assert_eq!(
            (&buttons[0]["text"], &buttons[1]["text"]),
            (&json!("Yes"), &json!("No"))
        );

        presses(STRANGER, "/approve");
        telegram.hears(before + 2);
        assert!(notes.used().is_empty(), "a stranger's yes is none");
        presses(OWNER, what);
        let said = telegram.hears(before + 4);
        assert!(
            said[before + 2..].iter().any(|s| s.starts_with(answer)),
            "{said:?}"
        );
        assert_eq!(notes.used().len(), written, "{what}");
    }
    let put_away = telegram.calls("editMessageReplyMarkup");
    assert_eq!(put_away.len(), 2, "the buttons go once the operator chose");
}

#[test]
fn in_a_group_it_answers_only_when_it_is_meant() {
    let model = Model::open(|asked| Reply::Say(format!("heard: {}", asked.words())));
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _gateway = home.gateway();
    let says = |text: &str| {
        telegram.arrives(
            "message",
            json!({"message_id": 7, "text": text,
            "chat": {"id": -500, "type": "supergroup"}, "from": {"id": OWNER}}),
        );
    };
    says("lunch anyone?");
    says(&format!("@{BOT_NAME} where to?"));
    let said = telegram.hears(1);
    assert!(
        said[0].contains("where to?") && !said[0].contains(BOT_NAME),
        "{said:?}"
    );
    assert!(!model.asked().iter().any(|a| a.words().contains("lunch")));
}

/// A second message while the first is worked on, and `/stop`.
#[test]
fn stop_ends_the_answer_being_made() {
    let model = Model::open(|asked| {
        if asked.words().contains("slow") {
            std::thread::sleep(std::time::Duration::from_secs(8));
        }
        Reply::Say("too late".to_owned())
    });
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _gateway = home.gateway();
    telegram.writes(OWNER, "slow one");
    until("the model to be asked", || {
        (!model.asked().is_empty()).then_some(())
    });
    telegram.writes(OWNER, "and another");
    assert!(telegram.hears(1)[0].contains("Still working"));
    telegram.writes(OWNER, "/stop");
    let said = telegram.hears(3);
    assert!(
        said.iter().any(|s| s.contains("Stopping")) && said.iter().any(|s| s == "Stopped."),
        "{said:?}"
    );
    telegram.writes(OWNER, "/new");
    assert!(telegram.hears(4)[3].contains("Fresh session"));
}
