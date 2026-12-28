//! From the words to the deed, with no model: "click Save", "scroll down",
//! "type hello". Does the right thing happen, and how long until the window
//! feels it? Said to a small window of the test's own, for about 20 seconds.
//!
//! `#[ignore]`d: it uses the real mouse and keyboard. It stops as soon as
//! another window is in front, so nothing reaches one that isn't its own.
//!
//!   cargo test -p regent-tools --test computer_use_words -- --ignored --nocapture
#![cfg(windows)]

use regent_tools::domain::contracts::{AllowAll, ToolExecutor};
use regent_tools::domain::entities::ToolContext;
use regent_tools::domain::instant::{InstantCommand, instant_command};
use regent_tools::infra::computer_use::{
    Action, ComputerBackend, ComputerUseTool, PowerShellBackend, instant,
};
use regent_tools::infra::screen::DesktopEyes;
use serde_json::Value;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> isize;
    fn IsWindow(window: isize) -> i32;
}

struct TestCopy {
    dir: tempfile::TempDir,
    child: Child,
    id: isize,
    twin: isize,
}

impl TestCopy {
    async fn open() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test_copy.ps1");
        let child = Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
            ])
            .args(["-File", script, "-Seconds", "50", "-Twin", "-Folder"])
            .arg(dir.path())
            .spawn()
            .unwrap();
        let (id, twin) = (0, 0);
        let mut window = Self {
            dir,
            child,
            id,
            twin,
        };
        for _ in 0..200 {
            if let Ok(places) = std::fs::read(window.path("places.json")) {
                let places: Value = serde_json::from_slice(&places).unwrap();
                window.id = places["window"].as_i64().unwrap() as isize;
                window.twin = places["twin"].as_i64().unwrap() as isize;
                tokio::time::sleep(Duration::from_millis(400)).await;
                return window;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the window never opened");
    }
    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
    fn log(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.path("log.txt")).unwrap_or_default();
        text.lines().map(str::to_owned).collect()
    }
    fn in_front(&self) -> bool {
        front() == self.id
    }
}

/// What the words ask for. The window is a script's, and in a command line
/// they would be left alone: so for any other program, after the real look-up.
fn understood(said: &str) -> Option<InstantCommand> {
    let _ = instant(said);
    instant_command(said, "form")
}

fn front() -> isize {
    // SAFETY: takes nothing and returns a handle or 0.
    unsafe { GetForegroundWindow() }
}

impl Drop for TestCopy {
    fn drop(&mut self) {
        let _ = std::fs::write(self.path("quit"), "");
        std::thread::sleep(Duration::from_millis(500));
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What is said, and what the window then writes down first.
const SAID: &[(&str, &str)] = &[
    ("Click Save.", "click save"),
    ("Press the Save button, please", "click save"),
    ("Click Dark mode", "dark"),
    ("Double-click Row 3", "double Row 3"),
    ("Right-click Row 2", "right list"),
    ("Scroll down", "wheel -"),
    ("scroll up a little", "wheel "),
    ("Page down", "key Next"),
    ("Press Escape", "key Escape"),
    ("Click the Colours tab", "tab Colours"),
    ("Click General", "tab General"),
    ("Click Message", ""),
    ("Type hello there.", "typed hello there"),
    ("Select all", "key ControlKey"),
    ("Undo", "key ControlKey"),
    ("Type cats and press enter", "key Return"),
];
/// Two of one name, one behind something, one greyed out, none at all.
const REFUSED: &[&str] = &[
    "Click Apply",
    "Click Archive",
    "Click Export",
    "Click Nowhere",
];
const ROUNDS: usize = 5;

#[tokio::test(flavor = "multi_thread")]
#[ignore = "uses the real mouse and keyboard; run explicitly with --ignored"]
async fn a_few_words_do_the_right_thing_at_once() {
    // SAFETY: the only test of this program, before anything reads it.
    unsafe { std::env::set_var("REGENT_COMPUTER_USE", "1") };
    let window = TestCopy::open().await;
    // No settings, so no picture model either: nothing on the screen can
    // leave this computer.
    // SAFETY: as above.
    unsafe { std::env::set_var("REGENT_HOME", window.dir.path()) };
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll));
    let tool = ComputerUseTool::new(
        Arc::new(PowerShellBackend::default()),
        Arc::new(DesktopEyes),
    );
    let focus = Action::FocusWindow {
        window_id: window.id as i64,
    };
    let _ = PowerShellBackend::default().act(&focus).await;
    let mut wrong = Vec::new();
    println!(
        "{:<34}{:>8}{:>9}{:>9}",
        "said", "median", "slowest", "answer"
    );
    let refused = REFUSED.iter().map(|said| (*said, None));
    for (said, wanted) in SAID.iter().map(|(s, w)| (*s, Some(*w))).chain(refused) {
        let (mut felt, mut answered) = (Vec::new(), Vec::new());
        let mut told = String::new();
        // A tab that is on already can't be switched to again.
        let rounds = match wanted {
            Some(tab) if tab.starts_with("tab") => 1,
            _ => ROUNDS,
        };
        for _ in 0..rounds {
            if !window.in_front() {
                panic!("another window is in front: stopped before {said:?}");
            }
            let before = window.log().len();
            let start = Instant::now();
            let Some(command) = understood(said) else {
                wrong.push(format!("{said:?} was not understood"));
                break;
            };
            let run = tool.execute(command.args, &ctx);
            let watch = async {
                let wait = Duration::from_millis(if wanted.is_some() { 700 } else { 400 });
                while start.elapsed() < wait {
                    let new = window.log().into_iter().skip(before).collect::<Vec<_>>();
                    match wanted {
                        Some("") => return Some(Duration::ZERO),
                        Some(wanted) if new.iter().any(|l| l.starts_with(wanted)) => {
                            return Some(start.elapsed());
                        }
                        None if !new.is_empty() => return Some(start.elapsed()),
                        _ => tokio::time::sleep(Duration::from_millis(2)).await,
                    }
                }
                None
            };
            let answer = async {
                let out = run.await.unwrap();
                (out, start.elapsed())
            };
            let (at, (out, took)) = tokio::join!(watch, answer);
            told = out;
            answered.push(took.as_millis());
            match (at, wanted) {
                (Some(at), Some(_)) => felt.push(at.as_millis()),
                (None, None) if told.contains("error") => felt.push(took.as_millis()),
                _ => wrong.push(format!("{said:?}: {told}")),
            }
        }
        felt.sort_unstable();
        answered.sort_unstable();
        let at = |times: &[u128], i: usize| times.get(i).map_or("-".into(), |t| t.to_string());
        let (middle, last) = (felt.len() / 2, felt.len().saturating_sub(1));
        println!(
            "{said:<34}{:>8}{:>9}{:>9}   {}/{rounds} {}",
            at(&felt, middle),
            at(&felt, last),
            at(&answered, answered.len() / 2),
            felt.len(),
            told.chars().take(150).collect::<String>()
        );
    }
    // Two windows of one program: the one that was named comes forward, and
    // only the one in front closes.
    let say = async |said: &str| {
        let start = Instant::now();
        let command = understood(said).expect(said);
        let told = tool.execute(command.args, &ctx).await.unwrap();
        let ms = start.elapsed().as_millis();
        println!("{said:<34}{ms:>25}   {told}");
    };
    for _ in 0..ROUNDS {
        assert!(window.in_front(), "another window is in front");
        say("Switch to twin").await;
        assert_eq!(front(), window.twin);
        PowerShellBackend::default().act(&focus).await.unwrap();
    }
    say("Switch to twin").await;
    if front() == window.twin {
        say("Close this window").await;
        // SAFETY: a plain lookup.
        let (left, gone) = unsafe { (IsWindow(window.id), IsWindow(window.twin)) };
        assert_eq!((left, gone), (1, 0));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
