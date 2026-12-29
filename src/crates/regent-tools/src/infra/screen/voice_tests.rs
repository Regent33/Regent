use super::*;
use crate::domain::pointing::{Candidate, Rect};
use crate::domain::reading::Word;
use crate::infra::screen::capture::MonitorShot;
use std::time::Duration;
use tokio::time::timeout;

fn share() -> tempfile::NamedTempFile {
    tempfile::NamedTempFile::new().unwrap()
}

#[tokio::test]
async fn stalled_screenshot_returns_partial_information_and_suppresses_retries() {
    let grant = share();
    let reads = ScreenReads::default();
    let wait = Duration::from_millis(15);
    let answer = timeout(
        Duration::from_secs(1),
        reads.run(grant.path(), wait, std::future::pending(), async {
            Glance {
                app: Some("notepad".into()),
                text: String::new(),
            }
        }),
    )
    .await
    .expect("call must recover")
    .unwrap();
    let result: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(result["ok"], false);
    assert_eq!(result["foreground_app"], "notepad");
    assert!(result["error"].as_str().unwrap().contains("timed out"));
    assert!(result.get("image_path").is_none());
    let again = reads
        .run(
            grant.path(),
            wait,
            async { panic!("duplicate read") },
            async { Glance::default() },
        )
        .await
        .unwrap();
    assert!(again.contains("timed out"));
    let other = ScreenReads::default();
    let fresh = other
        .run(grant.path(), wait, async { Ok("fresh".into()) }, async {
            Glance::default()
        })
        .await
        .unwrap();
    assert_eq!(fresh, "fresh");
}

#[tokio::test]
async fn revoked_share_cancels_in_flight_read_and_hides_late_pixels() {
    let grant = share();
    let path = grant.path().to_owned();
    let reads = ScreenReads::default();
    let wait = Duration::from_secs(3);
    let answer = timeout(
        Duration::from_secs(1),
        reads.run(
            &path,
            wait,
            async {
                grant.close().unwrap();
                std::future::pending().await
            },
            async { panic!("must not look after revocation") },
        ),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(answer.contains("sharing is off"));
    let granted = share();
    let path = granted.path().to_owned();
    let late = reads
        .run(
            &path,
            wait,
            async {
                granted.close().unwrap();
                Ok("private".into())
            },
            async { Glance::default() },
        )
        .await
        .unwrap();
    assert!(late.contains("sharing is off"));
    assert!(!late.contains("private"));
}

#[tokio::test]
async fn fast_success_and_interruption_pass_through_unchanged() {
    let grant = share();
    let reads = ScreenReads::default();
    let wait = Duration::from_secs(2);
    let interrupted = reads
        .run(
            grant.path(),
            wait,
            async { Err(RegentError::Interrupted) },
            async { Glance::default() },
        )
        .await;
    assert!(matches!(interrupted, Err(RegentError::Interrupted)));
    assert_eq!(
        reads
            .run(grant.path(), wait, async { Ok("result".into()) }, async {
                Glance::default()
            })
            .await
            .unwrap(),
        "result"
    );
}

/// Eyes that only read: these words, nothing else.
pub(super) struct Reader(pub(super) Vec<Word>);

#[async_trait]
impl Eyes for Reader {
    async fn find(&self, _: &str) -> Vec<Candidate> {
        Vec::new()
    }
    fn cursor(&self) -> Option<(i32, i32)> {
        None
    }
    async fn capture(&self) -> Result<Vec<MonitorShot>, String> {
        Err("no picture".into())
    }
    async fn words(&self, _: Option<u64>) -> Vec<Word> {
        self.0.clone()
    }
    async fn ground(
        &self,
        _: &MonitorShot,
        _: &str,
        _: Option<&str>,
        _: &ToolContext,
    ) -> Result<String, String> {
        Err("no vision".into())
    }
}

#[tokio::test(start_paused = true)]
async fn a_slow_picture_still_gives_the_text_on_the_screen() {
    let word = |text: &str, line| Word {
        text: text.into(),
        rect: Rect {
            x: 0,
            y: 0,
            width: 9,
            height: 9,
        },
        line,
        front: false,
    };
    let grant = share();
    let ctx = ToolContext::new(
        std::env::temp_dir(),
        Arc::new(crate::domain::contracts::DenyAll),
    );
    let call = SharedScreen {
        session: Arc::default(),
        reads: ScreenReads::default(),
        looked: Mutex::default(),
        computer: Some(Arc::new(SlowComputer)),
        eyes: Arc::new(Reader(vec![
            word("Total", 0),
            word("due", 0),
            word("$42", 1),
        ])),
    };
    let look = || {
        let args = serde_json::json!({"action": "screenshot"});
        call.execute_shared(grant.path().to_owned(), args, &ctx)
    };
    // The second look answers at once: the picture is not tried again so soon.
    for budget in [READ_BUDGET, Duration::ZERO] {
        let start = Instant::now();
        let answer: Value = serde_json::from_str(&look().await.unwrap()).unwrap();
        assert_eq!(answer["ok"], true);
        assert_eq!(answer["text_on_screen"], "Total due\n$42");
        assert_eq!(start.elapsed(), budget);
    }
}

#[test]
fn a_call_asks_for_a_short_description_and_keeps_the_rest_of_the_request() {
    let args = brief(serde_json::json!({"question": " Is it saved? ", "screen": 2}));
    let asked = args["question"].as_str().unwrap();
    assert!(asked.starts_with("Is it saved? ") && asked.contains("60 words"));
    assert_eq!(args["screen"], 2);
    let asked = brief(serde_json::json!({"action": "screenshot"}))["question"].to_string();
    assert!(asked.contains("on this screen"), "{asked}");
}

struct SlowComputer;

#[async_trait]
impl ToolExecutor for SlowComputer {
    async fn execute(&self, args: Value, _: &ToolContext) -> Result<String, RegentError> {
        tokio::time::sleep(Duration::from_secs(62)).await;
        Ok(args["action"].to_string())
    }
}

#[tokio::test(start_paused = true)]
async fn direct_screenshot_is_bounded_but_approval_is_not_cut_short() {
    use crate::domain::contracts::DenyAll;
    let grant = share();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let call = SharedScreen {
        session: Arc::default(),
        reads: ScreenReads::default(),
        looked: Mutex::default(),
        computer: Some(Arc::new(SlowComputer)),
        eyes: Arc::new(Reader(Vec::new())),
    };
    let run = |action: &str| {
        call.execute_shared(
            grant.path().to_owned(),
            serde_json::json!({"action":action}),
            &ctx,
        )
    };
    let start = Instant::now();
    let answer = run("screenshot").await.unwrap();
    assert!(answer.contains("timed out"));
    assert_eq!(start.elapsed(), READ_BUDGET);
    let retry = Instant::now();
    assert!(run("screenshot").await.unwrap().contains("timed out"));
    assert_eq!(retry.elapsed(), Duration::ZERO);
    assert_eq!(
        run("click").await.unwrap(),
        serde_json::json!("click").to_string()
    );
    let next = Instant::now();
    assert!(run("screenshot").await.unwrap().contains("timed out"));
    assert_eq!(next.elapsed(), READ_BUDGET);
}
