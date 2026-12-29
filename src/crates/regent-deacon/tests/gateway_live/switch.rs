//! The switch: on, off and "how is it doing", through the engine, as the App
//! and the terminal both do it.

use crate::rig::{Home, OWNER, config};
use crate::standins::{Model, Telegram, until};
use serde_json::{Value, json};
use std::process::Command;

fn pid(status: &Value) -> u32 {
    u32::try_from(status["pid"].as_u64().unwrap_or_else(|| panic!("{status}"))).unwrap()
}

/// Ends a gateway of ours the hard way, as a crash or a power cut would.
fn kill(pid: u32) {
    let pid = pid.to_string();
    let done = if cfg!(windows) {
        Command::new("taskkill").args(["/PID", &pid, "/F"]).output()
    } else {
        Command::new("kill").args(["-9", &pid]).output()
    };
    assert!(done.unwrap().status.success());
}

/// Whatever a test does, its gateway goes with it.
struct Off<'a>(&'a Home);

impl Drop for Off<'_> {
    fn drop(&mut self) {
        let _ = self.0.engine().ask("gateway.set", json!({"on": false}));
    }
}

#[test]
fn on_and_off_and_everybody_agrees() {
    let (model, telegram) = (Model::saying("hi"), Telegram::open());
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _off = Off(&home);
    let (mut app, mut terminal) = (home.engine(), home.engine());
    assert_eq!(app.status()["state"], "stopped");

    let on = app.gateway(json!({"on": true}));
    assert_eq!(on["state"], "running", "{on}");
    assert_eq!(on["apps"], json!(["telegram"]));
    assert_eq!(terminal.status(), on, "the terminal sees the same");
    assert_eq!(terminal.gateway(json!({"on": true})), on, "one is enough");
    telegram.writes(OWNER, "hello");
    telegram.hears(1);

    // It goes on when the App closes, and doesn't hold on to the App's pipes.
    assert!(app.hang_up(), "the engine's output ended with the engine");
    assert_eq!(pid(&terminal.status()), pid(&on));

    // Another Regent's gateway, on the same computer, isn't touched.
    let elsewhere = Telegram::open();
    let other = Home::with_bot(&config(&model, ""), &elsewhere);
    let _running = other.gateway();
    let off = terminal.gateway(json!({"on": false}));
    assert_eq!(
        (&off["state"], &off["pid"]),
        (&json!("stopped"), &Value::Null)
    );
    elsewhere.writes(OWNER, "hello");
    elsewhere.hears(1);
    let asked = telegram.calls("getUpdates").len();
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert_eq!(telegram.calls("getUpdates").len(), asked, "it is gone");
    assert_eq!(
        terminal.gateway(json!({"on": false}))["state"],
        "stopped",
        "twice is fine"
    );
}

#[test]
fn a_start_that_cannot_work_says_why() {
    let model = Model::saying("hi");
    let bare = Home::new(&config(&model, ""), "ALPHA_KEY=made-up-alpha\n");
    let status = bare.engine().gateway(json!({"on": true}));
    assert_eq!(
        (&status["state"], &status["trouble"]["code"]),
        (&json!("failed"), &json!("nothing_set_up"))
    );
    // Still said when somebody looks later, until it is switched off.
    let mut later = bare.engine();
    assert_eq!(later.status()["trouble"]["code"], "nothing_set_up");
    assert_eq!(later.gateway(json!({"on": false}))["trouble"], Value::Null);
}

#[test]
fn a_crash_is_seen_and_the_next_start_works() {
    let (model, telegram) = (Model::saying("hi"), Telegram::open());
    let home = Home::with_bot(&config(&model, ""), &telegram);
    let _off = Off(&home);
    let mut app = home.engine();
    let was = pid(&app.gateway(json!({"on": true})));
    kill(was);
    let status = until("the crash to be seen", || {
        Some(app.status()).filter(|s| s["state"] != "running")
    });
    assert_eq!(
        (&status["state"], &status["trouble"]["code"]),
        (&json!("failed"), &json!("ended"))
    );
    let now = app.gateway(json!({"on": true}));
    assert_eq!(now["state"], "running");
    assert_ne!(pid(&now), was);
}

/// The number in the file may be another program's by now.
#[test]
fn a_number_given_to_another_program_is_left_alone() {
    let model = Model::saying("hi");
    let home = Home::new(&config(&model, ""), "ALPHA_KEY=made-up-alpha\n");
    let mut bystander = home.gateway_like_program();
    let number = bystander.0.id();
    for file in [
        format!("{number}"),
        format!("{number}\n{{\"state\":\"running\"}}\n"),
    ] {
        std::fs::write(home.path().join("gateway.pid"), file).unwrap();
        let mut app = home.engine();
        assert_ne!(app.status()["state"], "running");
        assert_eq!(app.gateway(json!({"on": false}))["state"], "stopped");
        assert!(bystander.0.try_wait().unwrap().is_none(), "still there");
    }
}

#[test]
fn starting_at_sign_in_is_one_file_of_this_homes_own() {
    let model = Model::saying("hi");
    let home = Home::new(&config(&model, ""), "ALPHA_KEY=made-up-alpha\n");
    let mut app = home.engine();
    assert_eq!(app.status()["at_login"], false);
    assert_eq!(app.gateway(json!({"at_login": true}))["at_login"], true);
    assert_eq!(
        app.status()["state"],
        "stopped",
        "only from the next sign-in on"
    );
    let entry = |home: &Home| {
        let mut found = Vec::new();
        entries(home.path(), &mut found);
        found
    };
    let text = std::fs::read_to_string(&entry(&home)[0]).unwrap();
    assert!(
        text.contains("regent-gateway") && text.contains("start"),
        "{text}"
    );
    assert!(text.contains(&home.path().display().to_string()), "{text}");

    // What a terminal from the installer asks for: the command that lasts.
    app.gateway(json!({"at_login": true, "launcher": "/usr/bin/regent"}));
    let text = std::fs::read_to_string(&entry(&home)[0]).unwrap();
    assert!(
        text.contains("/usr/bin/regent") && text.contains("gateway"),
        "{text}"
    );
    assert_eq!(app.gateway(json!({"at_login": false}))["at_login"], false);
    assert!(entry(&home).is_empty());
}

/// The sign-in files below `folder`.
fn entries(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for item in std::fs::read_dir(folder).unwrap().flatten() {
        let path = item.path();
        let name = item.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            entries(&path, found);
        } else if name.contains("regent-gateway") && !name.starts_with("gateway") {
            found.push(path);
        }
    }
}
