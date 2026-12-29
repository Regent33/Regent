//! What the platforms want in the reply itself: the proof that an address is
//! ours, and the whole answer in Teams, Google Chat, a phone call and Discord's
//! commands. And what goes out besides words: files and reactions.

use crate::apps::{APPS, App, ONE_ANSWER, SEALED_NUMBER, Sent, slack_signed, wecom_query};
use crate::files::PNG;
use crate::messages::chat_of;
use crate::town::{Regent, ask, post, town, way_in};
use axum::http::{Request, StatusCode};
use ed25519_dalek::{Signer, SigningKey};
use regent_deacon::domain::contracts::PlatformDelivery;
use regent_deacon::infra::discord_interactions;
use regent_deacon::infra::webhook::WebhookPlatformDelivery;
use regent_gateway::{AuthPolicy, AuthSnapshot, QueueGate, RateLimiter, Seen};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

fn app(name: &str) -> &'static App {
    let all = APPS.iter().chain(ONE_ANSWER);
    all.into_iter().find(|a| a.name == name).unwrap()
}

/// Each asks its own way, before it sends a single message.
#[tokio::test]
async fn an_address_is_proven_the_way_each_app_asks() {
    let (_town, _alone) = town().await;
    let (routes, regent) = way_in();
    let slack = json!({"type": "url_verification", "challenge": "abc"}).to_string();
    let feishu = json!({"type": "url_verification", "challenge": "abc", "token": "made-up-feishu"});
    let asks = [
        ("slack", slack_signed(slack, app("slack").key)),
        (
            "feishu",
            Sent {
                body: feishu.to_string(),
                ..Sent::default()
            },
        ),
    ];
    for (name, sent) in asks {
        let (status, body) = post(&routes, name, &sent).await;
        assert_eq!(status, StatusCode::OK, "{name}");
        let said: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(said, json!({"challenge": "abc"}), "{name}");
    }

    let meta = "?hub.mode=subscribe&hub.verify_token=mine&hub.challenge=8891172600".to_owned();
    let plus = |extra: &str, query: String| format!("{query}&echostr={extra}");
    let sealed = SEALED_NUMBER.replace('+', "%2B").replace('/', "%2F");
    let wecom = plus(&sealed, wecom_query(SEALED_NUMBER, app("wecom").key));
    let wechat = plus(
        "8891172600",
        (app("wechat").writes)("", app("wechat").key).query,
    );
    for (name, query) in [
        ("whatsapp", meta.clone()),
        ("messenger", meta),
        ("wecom", wecom),
        ("wechat", wechat),
    ] {
        let request = Request::get(format!("/webhook/{name}{query}"));
        let said = ask(&routes, request, String::new()).await;
        assert_eq!(said, (StatusCode::OK, "8891172600".to_owned()), "{name}");
        let wrong = Request::get(format!("/webhook/{name}?hub.challenge=1&echostr=1"));
        let (status, _) = ask(&routes, wrong, String::new()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{name}");
    }
    // Trello only looks whether somebody is there.
    let looks = Request::head("/webhook/trello");
    assert_eq!(ask(&routes, looks, String::new()).await.0, StatusCode::OK);
    assert!(regent.heard().is_empty(), "none of it is a message");
}

#[tokio::test]
async fn the_answer_is_in_the_reply_where_there_is_no_other_way() {
    let (town, _alone) = town().await;
    let (routes, _regent) = way_in();
    for app in ONE_ANSWER {
        let words = format!("hello {}", app.name);
        let mut answer = (StatusCode::UNAUTHORIZED, String::new());
        // Google's keys are fetched in the background.
        for _ in 0..200 {
            answer = post(&routes, app.name, &(app.writes)(&words, app.key)).await;
            if answer.0 == StatusCode::OK {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert_eq!(answer.0, StatusCode::OK, "{}", app.name);
        assert!(
            answer.1.contains(&format!("heard {words}")),
            "{}: {}",
            app.name,
            answer.1
        );
        let key = format!("{}:{}", app.name, app.chat);
        let out = WebhookPlatformDelivery::from_env().sink_for(&key);
        assert!(out.is_none(), "{} can't be written to later", app.name);
    }
    assert!(town.calls().is_empty(), "nothing went out");

    // A call starts before anybody has spoken.
    let voice = app("twilio_voice");
    let (_, greeting) = post(&routes, voice.name, &(voice.writes)("", voice.key)).await;
    assert!(greeting.contains("<Say>Hello, this is Regent.</Say><Gather"));
}

/// `/ask` in Discord: said to be on its way at once, answered when it is done.
#[tokio::test]
async fn a_discord_command_is_answered_after_a_first_word() {
    let (town, _alone) = town().await;
    let key = SigningKey::from_bytes(&[7; 32]);
    let everybody = AuthPolicy::new(AuthSnapshot {
        allow_all: true,
        ..Default::default()
    });
    let routes = discord_interactions::router(
        hex::encode(key.verifying_key().to_bytes()),
        Arc::new(Regent::default()),
        Arc::new(everybody),
        Arc::new(RateLimiter::per_minute(0)),
        Arc::new(QueueGate::new(0)),
        Arc::new(Seen::in_memory()),
    );
    let body = json!({"type": 2, "application_id": "APP1", "token": "made-up", "channel_id": "C1",
        "member": {"user": {"id": "U1"}},
        "data": {"name": "ask", "options": [{"name": "question", "value": "how late is it"}]}})
    .to_string();
    let now = chrono::Utc::now().timestamp().to_string();
    let signed = key.sign(format!("{now}{body}").as_bytes());
    let request = Request::post("/discord/interactions")
        .header("x-signature-ed25519", hex::encode(signed.to_bytes()))
        .header("x-signature-timestamp", now);
    let (status, first) = ask(&routes, request, body).await;
    assert_eq!((status, first.as_str()), (StatusCode::OK, r#"{"type":5}"#));
    let call = town.hears(1).await.remove(0);
    assert_eq!(call.to, "discord.com/api/v10/webhooks/APP1/made-up");
    assert!(call.body.contains("heard how late is it"), "{}", call.body);
}

#[tokio::test]
async fn a_picture_goes_out_where_the_app_takes_one() {
    let folder = tempfile::tempdir().unwrap();
    let picture = folder.path().join("dot.png");
    std::fs::write(&picture, PNG).unwrap();
    #[rustfmt::skip]
    let take_files = ["slack", "whatsapp", "messenger", "mattermost", "feishu", "wechat", "wecom"];
    for app in APPS {
        let (town, _alone) = town().await;
        let chat = chat_of(app);
        let key = format!("{}:{}", app.name, app.chat);
        let can = WebhookPlatformDelivery::from_env().sends_files(&key);
        assert_eq!(can, take_files.contains(&app.name), "{}", app.name);
        let sent = chat.deliver_file("", &picture, "look at this").await;
        assert_eq!(sent.is_ok(), can, "{}: {sent:?}", app.name);
        if !can {
            assert!(town.calls().is_empty());
            continue;
        }
        let calls = town.calls();
        let one = |what: &str| calls.iter().any(|c| c.body.contains(what));
        assert!(one("IHDR") && one("dot.png"), "{}: the file", app.name);
        assert!(one("look at this") && one(app.chat), "{}", app.name);
        // Messenger takes the file and the message in one.
        assert!(one("MEDIA1") || app.name == "messenger", "{}", app.name);

        town.answers_next(401, json!({"message": "Unauthorized"}));
        let refused = chat.deliver_file("", &picture, "").await;
        assert!(refused.is_err(), "{} must say it failed", app.name);
    }
}

#[tokio::test]
async fn a_reaction_lands_on_the_message_that_was_just_written() {
    for app in APPS {
        let (town, _alone) = town().await;
        let (routes, _regent) = way_in();
        let key = format!("{}:{}", app.name, app.chat);
        let react = WebhookPlatformDelivery::from_env().reaction_sink_for(&key);
        let can = ["slack", "whatsapp", "messenger"].contains(&app.name);
        assert_eq!(react.is_some(), can, "{}", app.name);
        let Some(react) = react else { continue };
        let sent = (app.writes)("nice", app.key);
        post(&routes, app.name, &sent).await;
        town.hears(1).await;
        react.react(None, "👍").await.unwrap();
        let call = town.calls().pop().unwrap();
        let body: Value = serde_json::from_str(&call.body).unwrap();
        let target = ["/timestamp", "/reaction/message_id", "/payload/message_id"];
        let target = target
            .iter()
            .find_map(|at| body.pointer(at)?.as_str())
            .unwrap();
        assert!(sent.body.contains(target), "{}: {body}", app.name);
    }
}
