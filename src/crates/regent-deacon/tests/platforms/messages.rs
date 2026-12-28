//! A message comes in from every app and is answered there, and what happens
//! when the platform says no, wait, or nothing at all.

use crate::apps::{APPS, App, ONE_ANSWER, slack_signed};
use crate::town::{Call, post, town, way_in};
use axum::http::StatusCode;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use regent_deacon::domain::contracts::PlatformDelivery;
use regent_deacon::infra::webhook::WebhookPlatformDelivery;
use regent_tools::DeliverySink;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

fn hello(app: &App) -> String {
    format!("hello {}", app.name)
}

/// Whether `call` went to `app`'s own address, showing who Regent is there.
fn arrived(app: &App, call: &Call) {
    assert_eq!(call.to, app.to, "{}", app.name);
    let auth = match app.auth.strip_prefix("Basic ") {
        Some(pair) => format!("Basic {}", STANDARD.encode(pair)),
        None => app.auth.to_owned(),
    };
    assert_eq!(call.auth, auth, "{}", app.name);
}

/// What the agent's own `send_message` uses in `app`'s chat.
pub fn chat_of(app: &App) -> Arc<dyn DeliverySink> {
    let key = format!("{}:{}", app.name, app.chat);
    WebhookPlatformDelivery::from_env().sink_for(&key).unwrap()
}

#[tokio::test]
async fn every_app_is_answered_where_the_person_wrote() {
    for app in APPS {
        let (town, _alone) = town().await;
        let (routes, regent) = way_in();
        let sent = (app.writes)(&hello(app), app.key);
        let (status, _) = post(&routes, app.name, &sent).await;
        assert_eq!(status, StatusCode::OK, "{}", app.name);

        let answer = town.hears(1).await.remove(0);
        arrived(app, &answer);
        let words = answer.body.contains("heard") && answer.body.contains(&hello(app));
        assert!(words, "{}: {}", app.name, answer.body);
        let to_whom = answer.body.contains(app.chat) || answer.to.contains(app.chat);
        assert!(to_whom, "{}: {answer:?}", app.name);
        if app.name == "trello" {
            assert!(answer.body.contains("token=made-up-trello-bot"));
        }
        let (key, _) = regent.heard().remove(0);
        assert_eq!(key, format!("{}:{}#guest", app.name, app.chat));

        // Sent again, as they do when an answer took long.
        if ["slack", "whatsapp", "messenger"].contains(&app.name) {
            let (status, _) = post(&routes, app.name, &sent).await;
            assert_eq!(status, StatusCode::OK, "{}", app.name);
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert_eq!(regent.heard().len(), 1, "{} answered twice", app.name);
        }
    }
}

#[tokio::test]
async fn nobody_else_can_write_in_an_apps_name() {
    let (town, _alone) = town().await;
    let (routes, regent) = way_in();
    for app in APPS.iter().chain(ONE_ANSWER) {
        let forged = (app.writes)(&hello(app), "somebody-elses");
        let (status, _) = post(&routes, app.name, &forged).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{}", app.name);
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(regent.heard().is_empty() && town.calls().is_empty());
}

#[tokio::test]
async fn a_platform_that_wants_patience_gets_it() {
    for app in APPS {
        let (town, _alone) = town().await;
        town.answers_next(429, json!({}));
        chat_of(app).deliver("", "patience").await.unwrap();
        let calls = town.calls();
        assert_eq!(calls.len(), 2, "{}", app.name);
        assert_eq!(calls[0].body, calls[1].body, "{}", app.name);
    }
}

/// The agent must learn that nobody read it, and never read the key.
#[tokio::test]
async fn a_no_is_told_and_not_tried_again() {
    let polite = [
        ("slack", json!({"ok": false, "error": "invalid_auth"})),
        (
            "wechat",
            json!({"errcode": 40001, "errmsg": "invalid credential"}),
        ),
        (
            "wecom",
            json!({"errcode": 42001, "errmsg": "access_token expired"}),
        ),
        (
            "feishu",
            json!({"code": 99_991_663, "msg": "token expired"}),
        ),
    ];
    for app in APPS {
        // Four of them say no with a friendly 200.
        let mut noes = vec![(401, json!({"message": "Unauthorized"}))];
        let said = polite.iter().find(|(name, _)| *name == app.name);
        noes.extend(said.map(|(_, body)| (200, body.clone())));
        for (status, body) in noes {
            let (town, _alone) = town().await;
            town.answers_next(status, body);
            let error = chat_of(app).deliver("", "hello").await.unwrap_err();
            assert_eq!(town.calls().len(), 1, "{}", app.name);
            assert!(!error.to_string().contains("made-up"), "{error}");
        }
    }
}

#[tokio::test]
async fn a_long_answer_comes_in_parts_every_app_takes() {
    let long = "word ".repeat(1800);
    for app in APPS {
        let (town, _alone) = town().await;
        chat_of(app).deliver("", &long).await.unwrap();
        let calls = town.calls();
        // Around the words is the rest of the request.
        let fits = |c: &&Call| c.body.len() <= app.longest + 300;
        assert!(calls.iter().all(|c| fits(&c)), "{}", app.name);
        assert_eq!(calls.len() > 1, long.len() > app.longest, "{}", app.name);
        let words: usize = calls.iter().map(|c| c.body.matches("word").count()).sum();
        assert_eq!(words, 1800, "{}: nothing is lost", app.name);
    }
}

#[tokio::test]
async fn an_answer_waits_for_a_lost_connection() {
    let (town, _alone) = town().await;
    let (routes, _regent) = way_in();
    let slack = &APPS[0];
    town.server.go_away();
    post(
        &routes,
        slack.name,
        &(slack.writes)("are you there", slack.key),
    )
    .await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    town.server.come_back();
    let calls = town.hears(1).await;
    assert!(calls[0].body.contains("heard are you there"));
}

/// These three report every comment, Regent's own too. Answering it would
/// never end.
#[tokio::test]
async fn regent_does_not_answer_himself() {
    for name in ["jira", "azure_devops", "trello"] {
        let (town, _alone) = town().await;
        let (routes, regent) = way_in();
        let app = APPS.iter().find(|a| a.name == name).unwrap();
        post(&routes, name, &(app.writes)("how is it going", app.key)).await;
        town.hears(1).await;
        let (_, asked) = regent.heard().remove(0);
        let own = (app.writes)(&format!("heard {asked}"), app.key);
        let (status, _) = post(&routes, name, &own).await;
        assert_eq!(status, StatusCode::OK);
        tokio::time::sleep(Duration::from_millis(80)).await;
        assert_eq!(regent.heard().len(), 1, "{name}: {:?}", regent.heard());
        // A person's next one is still answered.
        post(&routes, name, &(app.writes)("thanks", app.key)).await;
        town.hears(2).await;
    }
}

#[tokio::test]
async fn in_a_slack_channel_only_what_names_regent_counts() {
    let (town, _alone) = town().await;
    let (routes, regent) = way_in();
    let said = |text: &str, ts: &str| {
        let event = json!({"type": "message", "channel_type": "channel", "channel": "C9",
            "user": "U1", "text": text, "ts": ts});
        let body = json!({"type": "event_callback", "event": event,
            "authorizations": [{"user_id": "UREGENT"}]});
        slack_signed(body.to_string(), APPS[0].key)
    };
    post(&routes, "slack", &said("lunch anyone?", "c1")).await;
    post(&routes, "slack", &said("<@UREGENT> what time is it", "c2")).await;
    town.hears(1).await;
    assert_eq!(
        regent.heard(),
        [("slack:C9#guest".into(), "what time is it".into())]
    );
}
