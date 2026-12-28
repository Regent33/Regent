//! Telegram when it says no, says "not so fast", or isn't there.

use crate::rig::{Home, OWNER, config};
use crate::standins::{Model, Telegram, until};
use serde_json::json;

fn no(code: u16, why: &str) -> serde_json::Value {
    json!({"ok": false, "error_code": code, "description": why})
}

#[test]
fn a_refused_token_ends_the_start_with_the_reason() {
    let (model, telegram) = (Model::saying("hi"), Telegram::open());
    telegram.answers_next("getMe", 401, no(401, "Unauthorized"));
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let mut gateway = home.gateway_starting();
    let ended = until("the gateway to end", || gateway_ended(&mut gateway));
    assert!(!ended.success());
    let status = home.engine().status();
    assert_eq!(status["state"], "failed");
    assert_eq!(status["trouble"]["code"], "refused");
    assert_eq!(status["trouble"]["app"], "telegram");
    let said = status["trouble"]["detail"].to_string();
    assert!(
        said.contains("Unauthorized") && !said.contains("made-up"),
        "{said}"
    );
}

fn gateway_ended(gateway: &mut crate::rig::Running) -> Option<std::process::ExitStatus> {
    gateway.0.try_wait().unwrap()
}

/// The owner takes the token back at BotFather while the gateway runs.
#[test]
fn a_token_taken_back_later_is_said_too() {
    let (model, telegram) = (Model::saying("hi"), Telegram::open());
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let mut gateway = home.gateway();
    telegram.answers_next("getUpdates", 401, no(401, "Unauthorized"));
    until("the gateway to end", || gateway_ended(&mut gateway));
    assert_eq!(home.engine().status()["trouble"]["code"], "refused");
}

#[test]
fn a_rate_limit_is_waited_out_and_nothing_is_said_twice() {
    let (model, telegram) = (Model::saying("hi"), Telegram::open());
    let mut busy = no(429, "Too Many Requests: retry after 1");
    busy["parameters"] = json!({"retry_after": 1});
    telegram.answers_next("sendMessage", 429, busy);
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _gateway = home.gateway();
    let asked = std::time::Instant::now();
    telegram.writes(OWNER, "hello");
    telegram.hears(2);
    assert!(asked.elapsed().as_millis() >= 1000);
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert_eq!(
        telegram.said(),
        ["hi", "hi"],
        "the refused one, then the one that arrived"
    );
}

/// The network goes, as when a laptop is shut, and comes back.
#[test]
fn it_comes_back_after_the_connection_was_lost() {
    let (model, telegram) = (Model::saying("hi"), Telegram::open());
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _gateway = home.gateway();
    let mut app = home.engine();
    telegram.server.go_away();
    until("the trouble to be said", || {
        (app_trouble(&mut app) == "offline").then_some(())
    });
    assert_eq!(app.status()["state"], "running", "it keeps trying");
    telegram.server.come_back();
    telegram.writes(OWNER, "still there?");
    assert_eq!(telegram.hears(1), ["hi"]);
    assert_eq!(app_trouble(&mut app), "null", "over, and no longer said");
}

fn app_trouble(app: &mut crate::rig::Engine) -> String {
    let code = &app.status()["trouble"]["code"];
    code.as_str().map_or(code.to_string(), str::to_owned)
}

/// Another program asks for the same bot's messages.
#[test]
fn a_bot_used_elsewhere_is_said_in_those_words() {
    let (model, telegram) = (Model::saying("hi"), Telegram::open());
    let home = Home::with_bot(&config(&model, ""), &telegram);
    for _ in 0..50 {
        telegram.answers_next(
            "getUpdates",
            409,
            no(409, "Conflict: terminated by other getUpdates request"),
        );
    }
    let _gateway = home.gateway();
    let mut app = home.engine();
    until("the trouble to be said", || {
        (app_trouble(&mut app) == "busy").then_some(())
    });
}
