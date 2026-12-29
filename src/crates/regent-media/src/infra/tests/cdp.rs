use super::*;
use std::io::pipe;

#[test]
fn console_messages_are_dropped_and_other_events_kept() {
    let (tx, mut rx) = broadcast::channel(8);
    let pending = Pending::default();
    let log = br#"{"method":"Runtime.consoleAPICalled","params":{"args":[{"value":"spam"}]}}"#;
    dispatch(log, &pending, &tx);
    dispatch(
        br#"{"method":"Runtime.exceptionThrown","sessionId":"s1","params":{}}"#,
        &pending,
        &tx,
    );
    let e = rx.try_recv().expect("the exception is kept");
    assert_eq!(
        (e.method.as_str(), e.session.as_deref()),
        ("Runtime.exceptionThrown", Some("s1"))
    );
    assert!(rx.try_recv().is_err(), "the console message was queued");
}

/// Chrome sometimes never answers a screenshot, and the export stood still for
/// two minutes and failed.
#[tokio::test]
async fn a_screenshot_chrome_lost_is_asked_for_again() {
    let ((asks, to), (from, mut answers)) = (pipe().unwrap(), pipe().unwrap());
    let chrome = std::thread::spawn(move || {
        let mut asks = BufReader::new(asks);
        // Twice it can't, once the question is lost.
        let failed = json!({"message": "Unable to capture screenshot"});
        let all = [
            Some(json!({"error": failed})),
            Some(json!({"error": failed})),
            None,
            Some(json!({"result": {"data": "png"}})),
        ];
        for answer in all {
            let mut asked = Vec::new();
            asks.read_until(0, &mut asked).unwrap();
            let asked: Value = serde_json::from_slice(&asked[..asked.len() - 1]).unwrap();
            assert_eq!(asked["method"], SCREENSHOT);
            if let Some(mut answer) = answer {
                answer["id"] = asked["id"].clone();
                write!(answers, "{answer}\0").unwrap();
            }
        }
        (asks, answers)
    });
    let cdp = Cdp::over(from, to);
    let patience = Duration::from_millis(200);
    let shot = tokio::time::timeout(
        Duration::from_secs(10),
        cdp.screenshot_within(json!({}), patience),
    );
    assert_eq!(shot.await.expect("asked again").unwrap()["data"], "png");
    // A browser that is gone answers at once, not after two minutes.
    drop(chrome.join().unwrap());
    let late = tokio::time::timeout(Duration::from_secs(5), cdp.call("Page.enable", json!({})));
    assert!(late.await.expect("no waiting").is_err());
}
