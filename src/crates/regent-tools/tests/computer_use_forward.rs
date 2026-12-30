//! Does a window come forward from behind each kind of window that has been in
//! its way? The owner's Paint did not, five times on 26 December 2026 and
//! twice the next day, with a black console window in front.
//!
//! `#[ignore]`d: it opens three small windows of its own and takes the front
//! for a few seconds. No key is typed. Run it with nobody at the computer:
//!
//!   cargo test -p regent-tools --test computer_use_forward -- --ignored --nocapture
#![cfg(windows)]

use regent_tools::infra::computer_use::{Action, ComputerBackend, PowerShellBackend};
use std::time::{Duration, Instant};

/// Its own windows, by a title nobody else has; closed however the test ends.
struct Own(Vec<std::process::Child>);
impl Drop for Own {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = std::process::Command::new("taskkill")
                .args(["/PID", &child.id().to_string(), "/T", "/F"])
                .output();
            let _ = child.wait();
        }
    }
}

fn start(program: &str, args: &[&str]) -> std::process::Child {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    std::process::Command::new(program)
        .args(args)
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()
        .expect("a system program starts")
}

async fn window(backend: &PowerShellBackend, title: &str) -> i64 {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let listed = backend.act(&Action::ListWindows).await.unwrap().note;
        let rows: Vec<serde_json::Value> = serde_json::from_str(&listed).unwrap();
        let named = |w: &&serde_json::Value| w["title"].as_str().unwrap_or("").contains(title);
        if let Some(found) = rows.iter().find(named) {
            return found["window_id"].as_i64().unwrap();
        }
        assert!(Instant::now() < end, "no window called {title}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::test]
#[ignore = "takes the front of the real desktop; run explicitly with --ignored"]
async fn a_window_comes_forward_from_behind_any_other() {
    let backend = PowerShellBackend::default();
    let form = "Add-Type -A System.Windows.Forms; $f=New-Object Windows.Forms.Form; \
                $f.Text='regent-forward-form'; [Windows.Forms.Application]::Run($f)";
    let _own = Own(vec![
        start("conhost.exe", &["cmd", "/k", "title regent-forward-old"]),
        start("cmd.exe", &["/k", "title regent-forward-new"]),
        start(
            "powershell",
            &["-NoProfile", "-WindowStyle", "Hidden", "-Command", form],
        ),
    ]);
    let mut all = Vec::new();
    for title in [
        "regent-forward-old",
        "regent-forward-new",
        "regent-forward-form",
    ] {
        all.push((title, window(&backend, title).await));
    }
    let mut failed = Vec::new();
    for (in_front, front) in &all {
        for (wanted, id) in all.iter().filter(|(_, id)| id != front) {
            for (name, window_id) in [(in_front, *front), (wanted, *id)] {
                let began = Instant::now();
                let done = backend.act(&Action::FocusWindow { window_id }).await;
                println!("{name}: {:?} after {:?}", done.is_ok(), began.elapsed());
                if done.is_err() {
                    failed.push(format!("{name} from behind {in_front}"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "stayed behind: {failed:?}");
}
