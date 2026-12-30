//! A click with a `target` is aimed at click time, on a fresh look.
use super::*;
use crate::domain::contracts::{AllowAll, ApprovalDecision, ApprovalHandler};
use crate::infra::computer_use::ClickKind;
use crate::infra::computer_use::ComputerUseTool;
use crate::infra::computer_use::fakes::{FakeEyes, RecBackend, next_button};
use crate::infra::computer_use::foreground::Front;
use crate::infra::computer_use::rig::{CALM, FakeFront};
use std::sync::Arc;
use std::sync::Mutex;

pub(super) fn ctx() -> ToolContext {
    ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll))
}

async fn aimed_click(
    eyes: &FakeEyes,
    backend: &RecBackend,
    target: &str,
) -> Result<ActOutput, RegentError> {
    aimed_click_with(eyes, backend, target, &CALM).await
}

async fn aimed_click_with(
    eyes: &FakeEyes,
    backend: &RecBackend,
    target: &str,
    front: &dyn Front,
) -> Result<ActOutput, RegentError> {
    let ctx = ctx();
    let aimed = Aimed {
        backend,
        eyes,
        front,
        ctx: &ctx,
        aim: Aim {
            target: target.into(),
            name: None,
            to: None,
            placed: false,
        },
        stops_at: None,
        sure: false,
        short: false,
    };
    aimed.act(&CLICK).await
}

#[tokio::test]
async fn the_click_lands_on_the_target_where_ui_automation_finds_it_now() {
    let eyes = FakeEyes {
        found: next_button(),
        ..FakeEyes::new()
    };
    let backend = RecBackend::default();
    let out = aimed_click(&eyes, &backend, "Next").await.unwrap();
    assert_eq!(
        *backend.last.lock().unwrap(),
        Some(Action::Click {
            x: 2000,
            y: 900,
            kind: ClickKind::LEFT
        })
    );
    assert!(out.note.contains("(2000, 900)") && out.note.contains("Next"));
}

#[tokio::test]
async fn a_target_that_is_not_on_screen_is_an_error_and_nothing_is_clicked() {
    let eyes = FakeEyes {
        grounds: Ok("[POINT:none]".into()),
        ..FakeEyes::new()
    };
    let backend = RecBackend::default();
    let error = aimed_click(&eyes, &backend, "Next").await.unwrap_err();
    assert!(error.to_string().contains("could not find"), "{error}");
    assert_eq!(*backend.last.lock().unwrap(), None, "no click");
}

#[tokio::test]
async fn vision_finds_it_when_ui_automation_cannot_and_the_point_is_a_screen_pixel() {
    // 2560x1600 screen, 1600x1000 picture: (800, 500) is (1280, 800).
    let eyes = FakeEyes {
        grounds: Ok("[POINT:800,500:Next]".into()),
        ..FakeEyes::new()
    };
    let backend = RecBackend::default();
    aimed_click(&eyes, &backend, "the Next button")
        .await
        .unwrap();
    assert_eq!(
        *backend.last.lock().unwrap(),
        Some(Action::Click {
            x: 1280,
            y: 800,
            kind: ClickKind::LEFT
        })
    );
}

/// Records the label the user is asked to approve.
struct Asked(Mutex<Vec<String>>);
#[async_trait]
impl ApprovalHandler for Asked {
    async fn request(&self, _: &str, label: &str, _: &str) -> ApprovalDecision {
        self.0.lock().unwrap().push(label.to_owned());
        ApprovalDecision::Deny
    }
}

#[tokio::test]
async fn the_user_is_asked_about_the_target_not_a_made_up_coordinate() {
    let asked = Arc::new(Asked(Mutex::new(Vec::new())));
    let tool = ComputerUseTool::new(Arc::new(RecBackend::default()), Arc::new(FakeEyes::new()));
    let ctx = ToolContext::new(std::env::temp_dir(), asked.clone());
    let args = serde_json::json!({"action": "click", "target": "Next"});
    let out = tool.run(args, &ctx).await.unwrap();
    assert!(out.contains("denied"), "{out}");
    assert_eq!(*asked.0.lock().unwrap(), ["click \"Next\""]);
}

fn eyes_that_find_next() -> FakeEyes {
    FakeEyes {
        found: next_button(),
        ..FakeEyes::new()
    }
}

#[tokio::test]
async fn a_click_is_refused_when_regents_own_window_took_the_front_while_it_was_located() {
    let backend = RecBackend::default();
    let front = FakeFront {
        process: Some("Regent"),
        holds: Some(true),
    };
    let error = aimed_click_with(&eyes_that_find_next(), &backend, "Next", &front)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Regent's own window"), "{error}");
    assert_eq!(*backend.last.lock().unwrap(), None, "no click");
}

#[tokio::test]
async fn a_target_outside_the_window_in_front_is_not_clicked() {
    // A "Next" in a background browser page, found by the whole-screen search.
    let backend = RecBackend::default();
    let front = FakeFront {
        process: Some("notepad"),
        holds: Some(false),
    };
    let error = aimed_click_with(&eyes_that_find_next(), &backend, "Next", &front)
        .await
        .unwrap_err();
    let message = error.to_string();
    assert!(message.contains("\"Next\"") && message.contains("not in the window in front"));
    assert_eq!(*backend.last.lock().unwrap(), None, "no click");
}

#[tokio::test]
async fn an_unknown_front_window_does_not_block_the_click() {
    // Off Windows nothing can say; the click goes as it did before.
    let backend = RecBackend::default();
    let front = FakeFront {
        process: None,
        holds: None,
    };
    aimed_click_with(&eyes_that_find_next(), &backend, "Next", &front)
        .await
        .unwrap();
    assert!(backend.last.lock().unwrap().is_some());
}

/// Before its target is found.
pub(super) const CLICK: Action = Action::Click {
    x: 0,
    y: 0,
    kind: ClickKind::LEFT,
};

#[test]
fn the_approval_label_quotes_the_target_and_caps_its_length() {
    let aim = |target: &str| Aim {
        target: target.into(),
        name: None,
        to: None,
        placed: false,
    };
    assert_eq!(aim("Next").label(&CLICK), "click \"Next\"");
    // The model writes the target; the user reads this line to decide.
    let long = aim(&"Delete everything ".repeat(10)).label(&CLICK);
    assert!(
        long.chars().count() <= "click \"\"".len() + 60 + 1,
        "{long}"
    );
    assert!(long.ends_with("…\""), "{long}");
    assert_eq!(aim("two\nlines").label(&CLICK), "click \"two\\nlines\"");
}

/// A backend whose coordinates are not the native capture's (like CUA).
struct NonNative<'a>(&'a RecBackend);
#[async_trait]
impl ComputerBackend for NonNative<'_> {
    async fn act(&self, action: &Action) -> Result<ActOutput, RegentError> {
        self.0.act(action).await
    }
    fn native_pixels(&self) -> bool {
        false
    }
}

#[tokio::test]
async fn a_target_click_is_refused_when_the_backend_is_not_in_native_pixels() {
    let eyes = FakeEyes {
        found: next_button(),
        ..FakeEyes::new()
    };
    let recorder = RecBackend::default();
    let backend = NonNative(&recorder);
    let ctx = ctx();
    let aimed = Aimed {
        backend: &backend,
        eyes: &eyes,
        front: &CALM,
        ctx: &ctx,
        aim: Aim {
            target: "Next".into(),
            name: None,
            to: None,
            placed: false,
        },
        stops_at: None,
        sure: false,
        short: false,
    };

    let error = aimed.act(&CLICK).await.unwrap_err();

    let message = error.to_string();
    assert!(
        message.contains("native") && message.contains("coordinates"),
        "{message}"
    );
    assert!(!message.contains("  "), "lost line continuation: {message}");
    assert_eq!(*recorder.last.lock().unwrap(), None, "no input was sent");
}
