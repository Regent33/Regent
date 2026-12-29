//! Only the owner changes what proves an app's messages: whoever chooses it can
//! write in anybody's name. Found out here by trying, not from a list.

use crate::apps::{APPS, KEYS, ONE_ANSWER};
use crate::town::{post, town, way_in};
use axum::http::StatusCode;
use regent_gateway::PLATFORM_CREDENTIALS;
use std::collections::BTreeMap;
use std::time::Duration;

/// Sets the key for this program, or takes it away. Only while a test has the
/// town to itself.
fn put(name: &str, value: Option<&str>) {
    // SAFETY: the tests that read these wait for their turn.
    unsafe {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }
}

/// How many apps still believe a message signed the way `KEYS` says.
async fn believing() -> usize {
    let (routes, _regent) = way_in();
    let mut left: Vec<_> = APPS.iter().chain(ONE_ANSWER).collect();
    let all = left.len();
    // Google's keys come in the background, so only that app gets time.
    for _ in 0..200 {
        let mut no = Vec::new();
        for app in left {
            let sent = (app.writes)("hello", app.key);
            if post(&routes, app.name, &sent).await.0 != StatusCode::OK {
                no.push(app);
            }
        }
        left = no;
        if left.iter().all(|app| app.name != "google_chat") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    all - left.len()
}

#[tokio::test]
async fn every_key_that_proves_a_message_is_the_owners_to_change() {
    let (_town, _alone) = town().await;
    let given: BTreeMap<&str, &str> = KEYS.iter().copied().collect();
    let everyone = believing().await;
    assert_eq!(everyone, APPS.len() + ONE_ANSWER.len());

    let (mut proving, mut faults) = (0, Vec::new());
    for &name in PLATFORM_CREDENTIALS.iter().flat_map(|(_, names)| *names) {
        put(name, Some("bWFkZS11cC1vdGhlcg=="));
        let left = believing().await;
        put(name, given.get(name).copied());
        if left == everyone {
            continue;
        }
        proving += 1;
        if !regent_tools::is_owner_only_key(name) {
            faults.push(name);
        }
    }
    assert!(
        faults.is_empty(),
        "the model may change what proves a message: {faults:?}"
    );
    assert!(
        proving >= everyone,
        "{proving}: the trying itself is broken"
    );
    // Not webhooks: a server of its own, and a list of people.
    for name in ["DISCORD_PUBLIC_KEY", "REGENT_TELEGRAM_ALLOWED_USERS"] {
        assert!(regent_tools::is_owner_only_key(name), "{name}");
    }
}
