//! `set` on real controls: a window of an ordinary Windows program and a page
//! in a browser, both of the test's own.
//!
//! `#[ignore]`d: it takes the keyboard for a few seconds, so it only runs when
//! `REGENT_TEST_SCREEN=1` says that nobody is at this computer.
#![cfg(windows)]

use regent_tools::infra::computer_use::{Action, ComputerBackend, PowerShellBackend};
use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn form(dir: &Path) -> Kill {
    let mut command = Command::new("powershell");
    command
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
        ])
        .args(["-File", &format!("{FIXTURES}/set_form.ps1"), "-Folder"])
        .arg(dir)
        .creation_flags(0x0800_0000);
    Kill(command.spawn().unwrap())
}

/// What the form holds, as it wrote it down itself.
fn told(dir: &Path) -> Value {
    for _ in 0..20 {
        let read = std::fs::read(dir.join("form.json")).unwrap_or_default();
        let text = String::from_utf8_lossy(&read);
        if let Ok(form) = serde_json::from_str(text.trim_start_matches('\u{feff}')) {
            return form;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the form wrote nothing");
}

fn page(dir: &Path) -> Kill {
    let browser = [
        "C:/Program Files/Google/Chrome/Application/chrome.exe",
        "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
    ];
    let browser = browser.into_iter().find(|b| Path::new(b).exists()).unwrap();
    let page = format!(
        "--app=file:///{}",
        FIXTURES.replace('\\', "/") + "/set_page.html"
    );
    let command = Command::new(browser)
        .arg(format!("--user-data-dir={}", dir.join("profile").display()))
        .args([
            "--no-first-run",
            "--disable-sync",
            "--window-size=900,900",
            &page,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    Kill(command.unwrap())
}

struct Hand(PowerShellBackend);

impl Hand {
    async fn act(&self, action: Action) -> Result<String, String> {
        let done = self.0.act(&action).await;
        done.map(|out| out.note).map_err(|e| e.to_string())
    }

    /// Waits for the window whose title starts with `title`, and its title.
    async fn window(&self, title: &str) -> (i64, String) {
        let until = Instant::now() + Duration::from_secs(20);
        while Instant::now() < until {
            let list = self.act(Action::ListWindows).await.unwrap_or_default();
            let rows: Vec<Value> = serde_json::from_str(&list).unwrap_or_default();
            for row in rows {
                let name = row["title"].as_str().unwrap_or_default();
                if name.starts_with(title) {
                    return (row["window_id"].as_i64().unwrap(), name.to_owned());
                }
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("no window called {title}");
    }

    async fn set(&self, target: &str, value: &str) -> Result<String, String> {
        let start = Instant::now();
        let action = Action::Set {
            target: target.into(),
            at: None,
            value: value.into(),
            html: None,
        };
        let done = self.act(action).await;
        println!(
            "{:>5} ms  {target} = {value}: {done:?}",
            start.elapsed().as_millis()
        );
        done
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "takes the keyboard of the real screen"]
async fn every_kind_of_control_in_a_program_takes_its_value() {
    if std::env::var_os("REGENT_TEST_SCREEN").is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let hand = Hand(PowerShellBackend::default());
    let window = form(dir.path());
    let (window_id, _) = hand.window("Trip booking").await;
    hand.act(Action::FocusWindow { window_id }).await.unwrap();
    for (target, value) in [
        ("Name", "Ana Cruz"),
        ("City", "Cebu"),
        ("Dish", "Soup of the day"),
        ("Guests", "3"),
        ("Arrival", "2027-02-20"),
        ("Breakfast", "on"),
        ("Budget", "7"),
    ] {
        hand.set(target, value).await.unwrap();
    }
    // Longer than what is typed letter by letter: it arrives each time.
    for n in 0..12 {
        let wish =
            format!("Wish {n}: a window seat, please; is that possible? Thanks, \"Ana & Co.\"");
        hand.set("Wishes", &wish).await.unwrap();
        tokio::time::sleep(Duration::from_millis(350)).await;
        assert_eq!(told(dir.path())["wish"], wish.as_str());
    }
    let wrong = hand.set("City", "Atlantis").await.unwrap_err();
    assert!(wrong.contains("Cebu"), "it says what it reads: {wrong}");
    let wrong = hand.set("Budget", "70").await.unwrap_err();
    assert!(wrong.contains("from 0 to 10"), "{wrong}");
    tokio::time::sleep(Duration::from_millis(400)).await;
    let form = told(dir.path());
    println!("{form}");
    drop(window);
    for (key, value) in [
        ("name", "Ana Cruz"),
        ("city", "Cebu"),
        ("dish", "Soup of the day"),
        ("date", "2027-02-20"),
    ] {
        assert_eq!(form[key], value);
    }
    assert_eq!(
        (&form["guests"], &form["breakfast"], &form["budget"]),
        (&3.into(), &true.into(), &7.into())
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "takes the keyboard of the real screen"]
async fn every_kind_of_control_on_a_page_does_too() {
    if std::env::var_os("REGENT_TEST_SCREEN").is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let hand = Hand(PowerShellBackend::default());
    let _page = page(dir.path());
    let (window_id, _) = hand.window("controls").await;
    hand.act(Action::FocusWindow { window_id }).await.unwrap();
    for (target, value) in [
        ("Name", "Ana Cruz"),
        ("Day", "2027-02-20"),
        ("Time", "15:30"),
        ("Volume", "7"),
        ("Count", "3"),
        ("Size", "Large"),
        ("Send me news", "on"),
        ("Blue", "on"),
        ("Country", "Philippines"),
        ("Dark mode", "on"),
    ] {
        hand.set(target, value).await.unwrap();
    }
    // Its list is open already: the page opens it at this key.
    let opens = Action::Key {
        combo: "f9".into(),
        hold_ms: 0,
    };
    hand.act(opens).await.unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    hand.set("Size", "Medium").await.unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    let (_, title) = hand.window("controls").await;
    println!("{title}");
    let page: Value =
        serde_json::from_str(title[title.find('{').unwrap()..=title.rfind('}').unwrap()].trim())
            .unwrap();
    for (key, value) in [
        ("name", "Ana Cruz"),
        ("day", "2027-02-20"),
        ("time", "15:30"),
        ("vol", "7"),
        ("count", "3"),
        ("size", "Medium"),
        ("country", "Philippines"),
        ("dark", "true"),
    ] {
        assert_eq!(page[key], value, "{key}");
    }
    assert_eq!((&page["news"], &page["blue"]), (&true.into(), &true.into()));
}
