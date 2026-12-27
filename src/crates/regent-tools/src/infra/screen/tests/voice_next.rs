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
