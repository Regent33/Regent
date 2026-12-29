//! How long finding things by name takes: a button, a window, a tab. In a small
//! window and in a real browser with 3,000 links on the page, both of the
//! test's own.
//!
//! `#[ignore]`d, and it refuses to run on the desktop someone is using: it
//! lists windows, and theirs are none of its business. `REGENT_TEST_DESKTOP=1`
//! says it was started on a desktop of its own (CreateDesktop).
#![cfg(windows)]

use regent_tools::domain::named::Sight;
use regent_tools::infra::computer_use::{Action, ComputerBackend, PowerShellBackend};
use regent_tools::infra::screen::uia::{find_named, the_one_in};
use serde_json::json;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> isize;
}

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Opens the test's window; what it says of itself once it is there.
async fn window(dir: &Path, title: &str, more: &[&str]) -> (Kill, serde_json::Value) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test_copy.ps1");
    std::fs::create_dir_all(dir).unwrap();
    let child = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script])
        .args(["-Title", title, "-Seconds", "100"])
        .args(more)
        .arg("-Folder")
        .arg(dir)
        .creation_flags(0x0800_0000) // no console of its own
        .spawn()
        .unwrap();
    let window = Kill(child);
    let places = dir.join("places.json");
    while !places.exists() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let places = serde_json::from_slice(&std::fs::read(places).unwrap()).unwrap();
    (window, places)
}

fn browser(dir: &Path) -> Kill {
    let page = |title: &str, links: usize| {
        let links: String = (0..links)
            .map(|n| format!("<a href='#{n}'>Story {n}</a> "))
            .collect();
        let html = format!("<title>{title}</title><button>Sign in</button><p>{links}</p>");
        let file = dir.join(format!("{title}.html"));
        std::fs::write(&file, html).unwrap();
        format!("file:///{}", file.display().to_string().replace('\\', "/"))
    };
    let edge = "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
    let child = Command::new(edge)
        .arg(format!("--user-data-dir={}", dir.join("profile").display()))
        .args([
            "--no-first-run",
            "--disable-sync",
            "--no-sandbox",
            "--window-size=1200,900",
        ])
        .args([
            page("Harbour", 5),
            page("Orchard", 5),
            page("Lantern", 3000),
            page("Meadow", 5),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    Kill(child)
}

/// Runs it five times: median and slowest.
async fn time<T>(what: &str, mut run: impl AsyncFnMut() -> T) -> T {
    let mut times = Vec::new();
    let mut last = None;
    for _ in 0..5 {
        let start = Instant::now();
        last = Some(run().await);
        times.push(start.elapsed().as_millis());
    }
    let first = times[0];
    times.sort_unstable();
    println!(
        "{what:<34} median {:>5}  slowest {:>5}  first {first:>5} ms",
        times[2], times[4]
    );
    last.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a desktop of its own"]
async fn names_are_found_in_a_moment() {
    if std::env::var_os("REGENT_TEST_DESKTOP").is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let (_window, places) = window(dir.path(), "TEST COPY", &[]).await;
    let hand = PowerShellBackend::default();
    let act = async |action: Action| match hand.act(&action).await {
        Ok(out) => out.note,
        Err(error) => format!("ERROR {error}"),
    };
    let id = places["window"].as_i64().unwrap();
    let found = time("button Save", async || find_named("Save").await).await;
    println!("    {found:?}\n    really {}", places["save"]);
    let found = time("button Apply (two)", async || find_named("Apply").await).await;
    println!("    {found:?}");
    let window_id = id as isize;
    for (name, sure) in [
        ("the Save button", true),
        ("Export", true),
        ("Dark mode", true),
        ("Row 3", true),
        ("Colours tab", true),
        ("Apply", false),
        ("Archive", false),
        ("Row 60", false),
        ("Nowhere", false),
    ] {
        let one = time(&format!("certain: {name}"), async || {
            the_one_in(window_id, name).await
        })
        .await;
        println!("    {one:?}");
        assert_eq!(one.one().is_some(), sure, "{name}");
    }
    // A message box over a window that has a button of the same name.
    let title = "TEST COPY 2";
    let (asking, place) = window(&dir.path().join("asks"), title, &["-Asks"]).await;
    let asks: Vec<u16> = format!("{title} asks\0").encode_utf16().collect();
    let mut over = 0;
    while over == 0 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        // SAFETY: a zero-ended name; 0 while there is no such window.
        over = unsafe { FindWindowW(std::ptr::null(), asks.as_ptr()) };
    }
    let one = the_one_in(over, "OK").await.one().map(|n| n.rect);
    println!("in the message box: {one:?}, in the window {}", place["ok"]);
    let one = one.expect("the box has an OK");
    assert_ne!(place["ok"], json!([one.x, one.y, one.width, one.height]));
    // The first window now lies under the second: a click would miss it.
    let under = the_one_in(window_id, "Save").await;
    println!("in the covered window: {under:?}");
    assert_eq!(under, Sight::Unclear);
    drop(asking);
    tokio::time::sleep(Duration::from_millis(300)).await;
    time("nothing called that", async || {
        find_named("Nowhere").await.len()
    })
    .await;
    let list = time("list the windows", async || act(Action::ListWindows).await).await;
    println!("    {list}");
    let tabs = time("list the tabs", async || {
        act(Action::ListTabs { window_id: id }).await
    })
    .await;
    println!("    {tabs}");
    let mut turn = 0;
    let note = time("switch to a tab", async || {
        turn += 1;
        let target = ["Colours", "About"][turn % 2].to_owned();
        act(Action::SelectTab {
            window_id: id,
            target,
        })
        .await
    })
    .await;
    println!("    {note}");
    // On a desktop of its own nothing comes to the front; the tab changes.
    let log = std::fs::read_to_string(dir.path().join("log.txt")).unwrap();
    let told = |tab: &str| log.contains(tab);
    assert!(told("tab Colours") && told("tab About"), "{log}");

    let _browser = browser(dir.path());
    let mut page = None;
    for _ in 0..60 {
        let list = act(Action::ListWindows).await;
        let rows: Vec<serde_json::Value> = serde_json::from_str(&list).unwrap_or_default();
        page = rows.iter().find_map(|r| {
            let ours = r["process"].as_str()?.eq_ignore_ascii_case("msedge");
            ours.then(|| r["window_id"].as_i64())?
        });
        if page.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let page = page.expect("the browser never opened");
    tokio::time::sleep(Duration::from_secs(4)).await;
    for name in ["Lantern", "Harbour"] {
        act(Action::SelectTab {
            window_id: page,
            target: name.into(),
        })
        .await;
        tokio::time::sleep(Duration::from_millis(700)).await;
        let found = time(&format!("browser: Sign in on {name}"), async || {
            find_named("Sign in").await
        })
        .await;
        println!("    {found:?}");
        let one = async || the_one_in(page as isize, "Sign in").await;
        let one = time(&format!("browser: certain on {name}"), one).await;
        println!("    {one:?}");
        assert!(one.one().is_some());
    }
    let tabs = time("browser: list the tabs", async || {
        act(Action::ListTabs { window_id: page }).await
    })
    .await;
    println!("    {tabs}");
    let once = async |what: &str, action: Action| {
        let start = Instant::now();
        let note = act(action).await;
        println!("{what:<34} {:>12} ms  {note}", start.elapsed().as_millis());
        assert!(!note.contains("ERROR"), "{what}: {note}");
    };
    for target in ["Orchard".to_owned(), String::new()] {
        let what = format!("browser: close tab {target:?}");
        let window_id = page;
        once(&what, Action::CloseTab { window_id, target }).await;
    }
    // Two pages are left, so the browser asks whether to close them all.
    let window_id = page;
    once(
        "browser: close the window",
        Action::CloseWindow { window_id },
    )
    .await;
    let window_id = id;
    for large in [true, false] {
        once("resize a window", Action::Resize { window_id, large }).await;
    }
    once("close a window", Action::CloseWindow { window_id }).await;
}
