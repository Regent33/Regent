//! Whole calls of `computer_use`, as a model writes them, on a page of the
//! test's own: a mail with suggestions and formatting, two lists of one name,
//! and a place to sign. No model takes part, so what fails here is the hand.
//!
//! `#[ignore]`d: it takes the mouse and the keyboard for a few seconds, so it
//! only runs when `REGENT_TEST_SCREEN=1` says that nobody is at this computer.
#![cfg(windows)]

use regent_tools::infra::computer_use::{ComputerUseTool, PowerShellBackend};
use regent_tools::infra::screen::DesktopEyes;
use regent_tools::{AllowAll, Steps, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn page(dir: &Path) -> Kill {
    let browser = [
        "C:/Program Files/Google/Chrome/Application/chrome.exe",
        "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
    ];
    let browser = browser.into_iter().find(|b| Path::new(b).exists()).unwrap();
    let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures").replace('\\', "/");
    let command = Command::new(browser)
        .arg(format!("--user-data-dir={}", dir.join("profile").display()))
        .arg(format!("--app=file:///{fixtures}/steps_page.html"))
        .args([
            "--no-first-run",
            "--disable-sync",
            "--window-size=900,950",
            "--window-position=200,20",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    Kill(command.unwrap())
}

struct Hand(ComputerUseTool);

impl Hand {
    async fn call(&self, args: Value) -> Value {
        let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll));
        let start = Instant::now();
        let ctx = ctx.with_steps(Steps::default());
        let out = self.0.execute(args.clone(), &ctx).await.unwrap();
        println!(
            "{:>5} ms  {args}\n          {}",
            start.elapsed().as_millis(),
            cut(&out)
        );
        serde_json::from_str(&out).unwrap()
    }

    /// The page tells how it stands in its title.
    async fn page(&self) -> Value {
        let until = Instant::now() + Duration::from_secs(15);
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let list = self.call(json!({"action": "list_windows"})).await;
            let list = list["note"].as_str().unwrap_or_default().to_owned();
            let rows: Vec<Value> = serde_json::from_str(&list).unwrap_or_default();
            let title = rows.iter().find_map(|row| {
                let title = row["title"].as_str()?.strip_prefix("steps ")?;
                Some(title[..=title.rfind('}')?].to_owned())
            });
            if let Some(title) = title {
                return serde_json::from_str(&title).unwrap();
            }
            assert!(Instant::now() < until, "the page never opened: {list}");
        }
    }
}

fn cut(text: &str) -> String {
    text.chars().take(700).collect()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "takes the mouse and the keyboard of the real screen"]
async fn a_mail_two_lists_of_one_name_and_a_signature() {
    if std::env::var_os("REGENT_TEST_SCREEN").is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let tool = ComputerUseTool::new(
        Arc::new(PowerShellBackend::default()),
        Arc::new(DesktopEyes),
    );
    let hand = Hand(tool);
    let _page = page(dir.path());
    hand.page().await;
    let front = json!({"action": "focus_window", "name": "steps", "look": false});
    let front = hand.call(front).await;
    assert_eq!(
        front["ok"], true,
        "nothing is clicked in another window: {front}"
    );

    // A name opens a list over the next field: the only one in it is taken.
    let out = hand
        .call(
            json!({"action": "click", "target": "To", "look": false, "then": [
            {"action": "type", "text": "Ben"},
            {"action": "click", "target": "Subject"},
            {"action": "type", "text": "Moved"}]}),
        )
        .await;
    assert_eq!(out["ok"], true, "{out}");
    assert!(out["typed_elsewhere"].is_null(), "{out}");
    let page = hand.page().await;
    assert_eq!(
        (&page["to"], &page["subject"]),
        (&"ben@example.com".into(), &"Moved".into())
    );
    let out = hand
        .call(json!({"action": "set", "target": "To", "text": "ben@example.com", "look": false, "then": [
            {"action": "set", "target": "Subject", "text": "Moved to Thursday"},
            {"action": "set", "target": "Message", "rich": true,
             "text": "Hi Ben,\n\nIt moved to **Thursday**. Bring:\n- the budget\n- the photos"}]}))
        .await;
    assert!(out["typed_differs"].is_null(), "{out}");
    let page = hand.page().await;
    assert_eq!(page["to"], "ben@example.com");
    assert_eq!(page["subject"], "Moved to Thursday");
    let body = page["body"].as_str().unwrap();
    assert!(body.contains("<b>Thursday</b>"), "{body}");
    assert!(
        body.contains("<li>the budget</li><li>the photos</li>"),
        "{body}"
    );

    // Two lists of one name, told apart by where they are.
    let look = hand.call(json!({"action": "scroll", "amount": 1})).await;
    let names = look["can_press"].as_str().unwrap_or_default().to_owned();
    println!("{names}");
    let places: Vec<(i64, i64)> = names
        .match_indices("Size = \"Small\" at (")
        .map(|(at, found)| {
            let rest = &names[at + found.len()..];
            let (x, rest) = rest.split_once(", ").unwrap();
            let y = rest.split_once(')').unwrap().0;
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    assert_eq!(places.len(), 2, "{names}");
    let set = |n: usize, to: &str| {
        let (x, y) = places[n];
        json!({"action": "set", "target": "Size", "x": x, "y": y, "text": to, "look": false})
    };
    let mut first = set(0, "Large");
    first["then"] = json!([
        {"action": "click", "target": "Add Dark roast"},
        set(1, "Medium"),
        {"action": "click", "target": "Add Green tea"}]);
    hand.call(first).await;
    // Or named by the row it is in, without a place.
    let named =
        json!({"action": "set", "target": "Dark roast Size", "text": "Medium", "look": false});
    assert_eq!(hand.call(named).await["ok"], true);
    // The way a person does it: open the list, and press what is in it.
    let (x, y) = places[1];
    hand.call(json!({"action": "click", "target": "Size next to Green tea", "x": x, "y": y, "look": false, "then": [
            {"action": "click", "target": "Large"},
            {"action": "click", "target": "Add Green tea"}]}))
        .await;
    let page = hand.page().await;
    assert_eq!(
        page["cart"],
        json!(["Dark roast Large", "Green tea Medium", "Green tea Large"])
    );

    // A name by hand, in the box for it, in one step.
    let at = |i: usize| page["pad"][i].as_i64().unwrap();
    let start = Instant::now();
    let sign = json!({"action": "sign", "text": "Ana", "x": at(0) + 10, "y": at(1) + 10,
        "to_x": at(2) - 10, "to_y": at(3) - 10, "look": false});
    let out = hand.call(sign).await;
    assert_eq!(out["ok"], true, "{out}");
    println!("signed in {} ms", start.elapsed().as_millis());
    let page = hand.page().await;
    assert!(page["ink"].as_i64().unwrap() > 400, "{page}");
    if let Some(wait) = std::env::var_os("REGENT_TEST_HOLD") {
        println!("holding {wait:?}");
        tokio::time::sleep(Duration::from_secs(6)).await;
    }
}
