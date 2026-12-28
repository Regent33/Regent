//! A chat in a messaging app gets what a chat in the App gets: the same
//! provider, model, key, fallbacks, settings, rules and tools. The gateway was a
//! second engine once, and fell behind the first again and again. These run both
//! programs over one home and compare what the model hosts are asked.

use crate::rig::{Home, OWNER, config};
use crate::standins::{Asked, Model, Reply, Telegram, until};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The request without what a chat's own words, place and tools make different.
fn settings(asked: &Asked) -> Value {
    let mut body = asked.body.clone();
    let fields = body.as_object_mut().unwrap();
    fields.remove("messages");
    fields.remove("tools");
    body
}

fn system(asked: &Asked) -> String {
    let messages = asked.body["messages"].as_array().unwrap();
    let first = messages.iter().find(|m| m["role"] == "system").unwrap();
    first["content"]
        .as_str()
        .map_or(first["content"].to_string(), str::to_owned)
}

/// The first request for `words`.
fn first(model: &Model, words: &str) -> Asked {
    until("the model to be asked", || {
        model
            .asked()
            .into_iter()
            .find(|a| a.words().contains(words))
    })
}

#[test]
fn the_app_and_a_messaging_app_ask_the_same_model_the_same_way() {
    // The main model's second key, a main model that fails, and a fallback.
    let alpha = Model::open(|_| Reply::Fail(500));
    let beta = Model::saying("here");
    let yaml = format!(
        "providers:
  alpha: {{ kind: openai, base_url: '{}', api_key_env: ALPHA_KEY }}
  beta: {{ kind: openai, base_url: '{}', api_key_env: BETA_KEY }}
agents_defaults:
  primary: {{ provider: alpha, model: small, key_slot: 2 }}
  fallbacks: [{{ provider: beta, model: other }}]
model: {{ effort: ultra }}
limits: {{ max_turn_tokens: 200000 }}
memory: {{ embeddings: false }}
",
        alpha.server.url(),
        beta.server.url()
    );
    let telegram = Telegram::open();
    let home = Home::with_bot(&yaml, &telegram);
    let file = home.path().join(".env");
    let more =
        std::fs::read_to_string(&file).unwrap() + "ALPHA_KEY_2=second\nBETA_KEY=made-up-beta\n";
    std::fs::write(&file, more).unwrap();

    let _gateway = home.gateway();
    telegram.writes(OWNER, "plan it in the chat");
    assert_eq!(telegram.hears(1), ["here"]);
    home.engine().says("plan it in the app");

    for (host, key, name) in [
        (&alpha, "second", "small"),
        (&beta, "made-up-beta", "other"),
    ] {
        let chat = first(host, "plan it in the chat");
        let app = first(host, "plan it in the app");
        assert_eq!((chat.key.as_str(), app.key.as_str()), (key, key));
        assert_eq!(chat.body["model"], name);
        assert_eq!(settings(&chat), settings(&app));
        for asked in [&chat, &app] {
            assert!(
                asked
                    .body
                    .to_string()
                    .contains("Ultra is on for this request")
            );
        }
    }

    let (chat, app) = (first(&beta, "in the chat"), first(&beta, "in the app"));
    let rules = regent_kernel::constitution::constitution_block();
    assert!(system(&chat).contains(rules) && system(&app).contains(rules));
    // What each has that the other hasn't. A tool added to the engine reaches
    // both, or this list says why not.
    let (chat, app): (BTreeSet<_>, BTreeSet<_>) = (
        chat.tools().into_iter().collect(),
        app.tools().into_iter().collect(),
    );
    let only =
        |a: &BTreeSet<String>, b: &BTreeSet<String>| a.difference(b).cloned().collect::<Vec<_>>();
    assert_eq!(only(&chat, &app), ["send_file"], "the chat's own");
    assert_eq!(
        only(&app, &chat),
        ["ask_user"],
        "the App's own: it has cards"
    );
}

#[test]
fn a_model_picked_while_the_gateway_runs_is_the_chats_next_one() {
    let alpha = Model::open(|asked| Reply::Say(asked.body["model"].as_str().unwrap().to_owned()));
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&alpha, ""), &telegram);
    let _gateway = home.gateway();
    let mut app = home.engine();
    let mut answers = 0;
    let mut chat = |words: &str| {
        telegram.writes(OWNER, words);
        answers += 1;
        telegram.hears(answers).pop().unwrap()
    };

    assert_eq!(chat("one"), "small");
    assert_eq!(app.status()["answers_with"], "alpha/small");
    app.ask("model.set", json!({"model": "alpha/large"}))
        .unwrap();
    assert_eq!(chat("two"), "large", "the App's model, picked there");

    // A model of their own: the App keeps its one.
    let own = |model: Value| json!({"path": "gateway.model", "value": model});
    app.ask("config.set", own(json!("alpha/small"))).unwrap();
    assert_eq!(chat("three"), "small");
    let status = app.status();
    assert_eq!(
        (&status["model"], &status["answers_with"]),
        (&json!("alpha/small"), &json!("alpha/small"))
    );
    app.says("in the app");
    assert_eq!(first(&alpha, "in the app").body["model"], "large");

    // Checked when it is set, and nothing is changed by one that can't work.
    for wrong in ["small", "nobody/small", "alpha/"] {
        let refused = app.ask("config.set", own(json!(wrong))).unwrap_err();
        assert!(refused.contains("provider you have set up"), "{refused}");
    }
    app.ask("config.set", own(Value::Null)).unwrap();
    assert_eq!(chat("four"), "large", "the same as in the App again");
}

/// What a person saves in the App while the gateway runs holds for the chats.
#[test]
fn a_new_key_reaches_the_chats_without_a_restart() {
    let alpha = Model::open(|asked| match asked.key.as_str() {
        "new" => Reply::Say("works".to_owned()),
        _ => Reply::Fail(401),
    });
    let telegram = Telegram::open();
    let home = Home::with_bot(&config(&alpha, ""), &telegram);
    let _gateway = home.gateway();
    telegram.writes(OWNER, "one");
    assert!(telegram.hears(1)[0].contains("turn failed"));
    let file = home.path().join(".env");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        text.replace("ALPHA_KEY=made-up-alpha", "ALPHA_KEY=new"),
    )
    .unwrap();
    telegram.writes(OWNER, "two");
    assert_eq!(telegram.hears(2)[1], "works");
}
