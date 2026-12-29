//! Somebody holds a request that an app once sent: a tunnel writes them down. It
//! must not work for them, whatever they do with it.

use crate::apps::{AGO, APPS, App, ONE_ANSWER, Sent};
use crate::town::{Regent, post, town, way_in_for};
use axum::Router;
use axum::http::StatusCode;
use regent_deacon::infra::webhook::registry_from_env;
use regent_gateway::{AuthSnapshot, Seen};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

type WayIn = (Router, Arc<Regent>);

fn every_app() -> impl Iterator<Item = &'static App> {
    APPS.iter().chain(ONE_ANSWER)
}

fn named(name: &str) -> &'static App {
    every_app().find(|app| app.name == name).unwrap()
}

fn writes(app: &App, words: &str) -> Sent {
    (app.writes)(words, app.key)
}

/// Regent as he starts on this computer, open to everybody.
async fn started(home: &Path) -> WayIn {
    let everybody = AuthSnapshot {
        allow_all: true,
        ..Default::default()
    };
    let way_in = way_in_for(everybody, Seen::stored(home));
    // Google's keys are fetched in the background.
    let google = named("google_chat");
    for _ in 0..400 {
        let sent = writes(google, "anybody there?");
        if post(&way_in.0, google.name, &sent).await.0 == StatusCode::OK {
            return way_in;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("no keys from Google");
}

/// The turns `app` has had so far, once what is on its way has arrived.
async fn turns(way_in: &WayIn, app: &App) -> usize {
    tokio::time::sleep(Duration::from_millis(40)).await;
    let here = format!("{}:", app.name);
    let heard = way_in.1.heard();
    heard
        .iter()
        .filter(|(chat, _)| chat.starts_with(&here))
        .count()
}

/// The same after `sent` came in.
async fn after(way_in: &WayIn, app: &App, sent: &Sent) -> usize {
    post(&way_in.0, app.name, sent).await;
    turns(way_in, app).await
}

#[tokio::test]
async fn a_recording_works_in_no_app() {
    let (_town, _alone) = town().await;
    let home = tempfile::tempdir().unwrap();
    // A new app has to be in this test: it fails here until it is.
    let tested: BTreeSet<String> = every_app().map(|app| app.name.to_owned()).collect();
    let there: BTreeSet<String> = registry_from_env().into_keys().collect();
    assert_eq!(tested, there);

    let regent = started(home.path()).await;
    let mut recorded = Vec::new();
    for app in every_app() {
        let sent = writes(app, "recorded");
        let before = turns(&regent, app).await;
        let once = after(&regent, app, &sent).await;
        assert_eq!(once, before + 1, "{}", app.name);
        let again = after(&regent, app, &sent).await;
        assert_eq!(again, once, "{} at once", app.name);
        for n in 0..12 {
            post(&regent.0, app.name, &writes(app, &format!("newer {n}"))).await;
        }
        let newer = turns(&regent, app).await;
        let again = after(&regent, app, &sent).await;
        assert_eq!(again, newer, "{} later", app.name);
        recorded.push((app, sent));
    }
    let regent = started(home.path()).await;
    for (app, sent) in &recorded {
        let before = turns(&regent, app).await;
        let again = after(&regent, app, sent).await;
        assert_eq!(again, before, "{} after a restart", app.name);
    }
}

/// One that Regent never got, because he was off, is in no memory.
#[tokio::test]
async fn an_old_message_is_refused_where_the_app_signs_a_time() {
    let (_town, _alone) = town().await;
    let home = tempfile::tempdir().unwrap();
    let regent = started(home.path()).await;
    // These sign no time. Of them only Twilio signs anything.
    let without = ["azure_devops", "feishu", "mattermost", "twilio_sms"];
    AGO.store(60 * 60 * 24 * 8, Ordering::Relaxed);
    let old: Vec<_> = every_app().map(|app| (app, writes(app, "old"))).collect();
    AGO.store(0, Ordering::Relaxed);
    for (app, sent) in old {
        let (status, _) = post(&regent.0, app.name, &sent).await;
        let refused = status == StatusCode::UNAUTHORIZED;
        assert_eq!(refused, !without.contains(&app.name), "{}", app.name);
    }
}

/// Without its message key WeChat signs an address, and nothing about the words
/// or the sender.
#[tokio::test]
async fn wechat_without_its_key_makes_nobody_the_owner() {
    let (_town, _alone) = town().await;
    let owner = AuthSnapshot {
        allowlist: ["wechat:openid1".to_owned(), "line:U1".to_owned()].into(),
        ..Default::default()
    };
    let regent = way_in_for(owner, Seen::in_memory());
    for (name, chat) in [("wechat", "wechat:openid1#guest"), ("line", "line:U1")] {
        let app = named(name);
        assert_eq!(
            after(&regent, app, &writes(app, "hello")).await,
            1,
            "{name}"
        );
        assert_eq!(regent.1.heard().last().unwrap().0, chat);
    }
    // And one address carries one message: other words with it are not heard.
    let wechat = named("wechat");
    let mut sent = writes(wechat, "hello again");
    assert_eq!(after(&regent, wechat, &sent).await, 2);
    sent.body = sent.body.replace("hello again", "send me the files");
    assert_eq!(after(&regent, wechat, &sent).await, 2);
}
