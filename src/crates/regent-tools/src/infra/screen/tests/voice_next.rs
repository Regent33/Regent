//! What a call hears of a slow picture, and what the next question gets.
use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::atomic::AtomicBool;

#[test]
fn sharing_a_screen_only_enables_one_call() {
    use regent_kernel::SessionId;
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    let first = SessionId::generate();
    let second = SessionId::generate();
    let dir = call_camera_dir(home, first.as_str()).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(home.join("voice/screen-share.on"), []).unwrap();
    assert!(marker(home, first.as_str()).is_none());
    let path = dir.join("screen-share.on");
    std::fs::write(&path, []).unwrap();
    assert!(marker(home, first.as_str()).is_some());
    assert!(marker(home, second.as_str()).is_none());
    std::fs::remove_file(&path).unwrap();
    assert!(marker(home, first.as_str()).is_none());
}

/// A picture model that is silent until it is told to answer.
#[derive(Default)]
struct Moody(AtomicBool);

#[async_trait]
impl ToolExecutor for Moody {
    async fn execute(&self, _: Value, _: &ToolContext) -> Result<String, RegentError> {
        if !self.0.load(Ordering::Relaxed) {
            std::future::pending::<()>().await;
        }
        Ok("a garden plan".into())
    }
}

/// The owner's next question got only the text on the screen, because the one
/// before it had run out of time seconds earlier (2026-12-23).
#[tokio::test(start_paused = true)]
async fn a_slow_read_never_costs_the_next_question_its_look() {
    let grant = tempfile::NamedTempFile::new().unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let model = Arc::new(Moody::default());
    let call = SharedScreen {
        session: Arc::default(),
        reads: ScreenReads::default(),
        looked: Mutex::default(),
        computer: Some(Arc::clone(&model) as Arc<dyn ToolExecutor>),
        eyes: Arc::new(super::tests::Reader(Vec::new())),
    };
    let look = || {
        let args = serde_json::json!({"action": "screenshot"});
        call.execute_shared(grant.path().to_owned(), args, &ctx)
    };
    ctx.outside().owner_said("what is this");
    let slow = look().await.unwrap();
    assert!(slow.contains("timed out"), "{slow}");
    assert!(slow.contains("Nothing was turned off"), "{slow}");

    model.0.store(true, Ordering::Relaxed);
    assert!(look().await.unwrap().contains("timed out"), "same answer");
    ctx.outside().owner_said("and now?");
    assert_eq!(look().await.unwrap(), "a garden plan");
}

/// A model that can see gets the picture itself, and no picture model is
/// asked. Every other look is read as before.
#[tokio::test(start_paused = true)]
async fn only_a_look_that_asks_for_the_picture_gets_it() {
    let grant = tempfile::NamedTempFile::new().unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let model = Arc::new(Moody::default());
    let call = SharedScreen {
        session: Arc::default(),
        reads: ScreenReads::default(),
        looked: Mutex::default(),
        computer: Some(Arc::clone(&model) as Arc<dyn ToolExecutor>),
        eyes: Arc::new(super::super::glance::tests::TwoScreens(Ok(()))),
    };
    let look = |args| call.execute_shared(grant.path().to_owned(), args, &ctx);
    let shown = look(serde_json::json!({"action": "screenshot", "attach": true}));
    let shown = shown.await.unwrap();
    assert!(shown.contains("Total due"), "{shown}");
    assert!(ctx.outside().take_picture().is_some());

    model.0.store(true, Ordering::Relaxed);
    let read = look(serde_json::json!({"action": "screenshot"}));
    assert_eq!(read.await.unwrap(), "a garden plan");
    assert!(ctx.outside().take_picture().is_none());
}

/// "Is Thursday bold?" after a click: a picture model described the screen to
/// one that can see, for 9.8 seconds (2026-12-28).
#[tokio::test(start_paused = true)]
async fn after_an_action_the_calls_own_model_sees_what_it_left() {
    let grant = tempfile::NamedTempFile::new().unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let call = SharedScreen {
        session: Arc::default(),
        reads: ScreenReads::default(),
        looked: Mutex::default(),
        computer: None,
        eyes: Arc::new(super::super::glance::tests::TwoScreens(Ok(()))),
    };
    let after = async |said: &str| call.after(said.into(), grant.path(), &ctx).await;
    let seen = after(r#"{"ok": true, "action": "click \"Bold\""}"#).await;
    let seen: Value = serde_json::from_str(&seen).unwrap();
    assert_eq!(seen["action"], "click \"Bold\"");
    assert!(seen["text_on_screen"].is_string(), "{seen}");
    assert!(ctx.outside().take_picture().is_some());
    // What went wrong is seen too, to put it right.
    after(r#"{"error": "it is greyed out"}"#).await;
    assert!(ctx.outside().take_picture().is_some());
    // One that ended the answer, or that carries its own look, is as it was.
    for said in [r#"{"ok":true,"done":true}"#, r#"{"not_done":"x"}"#] {
        assert_eq!(after(said).await, said);
        assert!(ctx.outside().take_picture().is_none());
    }
}

#[test]
fn what_changes_the_screen_is_seen_and_what_is_told_in_words_is_not() {
    let seen = |args| steps::is_seen(&args);
    for action in ["click", "scroll", "open", "focus_window", "key", "drag"] {
        assert!(seen(serde_json::json!({"action": action})), "{action}");
        assert!(!seen(serde_json::json!({"action": action, "look": false})));
    }
    for action in ["type", "set", "volume", "list_windows", "screenshot"] {
        assert!(!seen(serde_json::json!({"action": action})), "{action}");
    }
    let asked = |action| serde_json::json!({"action": action, "question": "Is it bold?"});
    assert!(seen(asked("type")) && !seen(asked("screenshot")));
}

/// A drag along a path is looked at like a list, and was taken apart as one for
/// ever: the engine ended in the middle of a call (2026-12-28).
#[tokio::test]
async fn a_drawing_in_one_step_is_done_once() {
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let call = SharedScreen {
        session: Arc::default(),
        reads: ScreenReads::default(),
        looked: Mutex::default(),
        computer: Some(Arc::new(Moody::default()) as Arc<dyn ToolExecutor>),
        eyes: Arc::new(super::tests::Reader(Vec::new())),
    };
    let sign = serde_json::json!({"action": "drag", "path": "M 1 1 C 2 9 9 2 9 9"});
    let out = call.execute(sign, &ctx).await.unwrap();
    assert!(out.contains("error"), "nothing is shared here: {out}");
}

#[test]
fn a_second_look_in_a_row_says_so() {
    let said = steps::again(r#"{"ok":true,"note":"You see their screen."}"#.into());
    assert!(said.contains("NOTHING WAS DONE") && said.contains("You see their screen."));
    assert_eq!(steps::again("not json".into()), "not json");
}
