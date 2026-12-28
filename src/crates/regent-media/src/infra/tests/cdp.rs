use super::*;

#[test]
fn console_messages_are_dropped_and_other_events_kept() {
    let (tx, mut rx) = broadcast::channel(8);
    let pending = Pending::default();
    let log = r#"{"method":"Runtime.consoleAPICalled","params":{"args":[{"value":"spam"}]}}"#;
    dispatch(log, &pending, &tx);
    dispatch(
        r#"{"method":"Runtime.exceptionThrown","sessionId":"s1","params":{}}"#,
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
    let door = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", door.local_addr().unwrap());
    let chrome = tokio::spawn(async move {
        let (socket, _) = door.accept().await.unwrap();
        let ws = tokio_tungstenite::accept_async(socket).await.unwrap();
        let (mut out, mut ws) = ws.split();
        let mut asked = async || {
            let asked = ws.next().await.unwrap().unwrap().into_text().unwrap();
            let asked: Value = serde_json::from_str(&asked).unwrap();
            assert_eq!(asked["method"], SCREENSHOT);
            asked["id"].clone()
        };
        // Twice it can't, once the question is lost.
        let failed = json!({"message": "Unable to capture screenshot"});
        let answers = [
            Some(json!({"error": failed})),
            Some(json!({"error": failed})),
            None,
            Some(json!({"result": {"data": "png"}})),
        ];
        for answer in answers {
            let id = asked().await;
            if let Some(mut answer) = answer {
                answer["id"] = id;
                out.send(Message::text(answer.to_string())).await.unwrap();
            }
        }
        (out, ws)
    });
    let cdp = Cdp::connect(&url).await.unwrap();
    let patience = Duration::from_millis(200);
    let shot = tokio::time::timeout(
        Duration::from_secs(10),
        cdp.screenshot_within(json!({}), patience),
    );
    assert_eq!(shot.await.expect("asked again").unwrap()["data"], "png");
    drop(chrome.await.unwrap());
}
