//! What a chat hears back when it isn't a plain turn: a turn that failed, and
//! `/stop` while the queue is full.

use super::*;

/// Parses the body as the message, and answers in the HTTP response.
struct SaysBody;
impl WebhookAdapter for SaysBody {
    fn platform(&self) -> &str {
        "says"
    }
    fn verify(&self, _b: &[u8], _s: Option<&str>, _t: Option<&str>) -> bool {
        true
    }
    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError> {
        Ok(vec![MessageEvent {
            platform: "says".into(),
            chat_id: "c1".into(),
            user_id: "me".into(),
            text: String::from_utf8_lossy(body).into_owned(),
            private: true,
        }])
    }
    fn send_request(&self, _m: &OutboundMessage) -> SendRequest {
        unimplemented!("answers in the response")
    }
    fn signature_header(&self) -> Option<&str> {
        None
    }
    fn sync_reply(&self) -> bool {
        true
    }
}

/// Every turn fails the way an empty balance does; one is always running.
struct NoCredit;
#[async_trait]
impl ChatService for NoCredit {
    async fn chat(&self, _s: Option<String>, _m: String) -> Result<ChatReply, DeaconError> {
        Err(DeaconError::Config("requires more credits".into()))
    }
    async fn stop(&self, _conversation: &str) -> bool {
        true
    }
}

#[tokio::test]
async fn a_failed_turn_is_said_and_stop_gets_past_a_full_queue() {
    let queue = Arc::new(QueueGate::new(1));
    let mut reg = Registry::new();
    reg.insert("says".into(), Arc::new(SaysBody));
    let app = router(
        reg,
        Arc::new(NoCredit),
        allow_all_auth(),
        test_rate(),
        Arc::clone(&queue),
        test_seen(),
    );
    let say = |text: &'static str| {
        let request = Request::post("/webhook/says").body(axum::body::Body::from(text));
        let answer = app.clone().oneshot(request.unwrap());
        async move {
            let body = answer.await.unwrap().into_body();
            let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
            String::from_utf8(bytes.to_vec()).unwrap()
        }
    };
    let failed = say("hello").await;
    assert!(failed.contains("requires more credits"), "{failed}");

    let _running = queue.try_enter("says:c1#guest").expect("the one place");
    let waiting = say("hello again").await;
    assert!(waiting.contains("Still working"), "{waiting}");
    let stopped = say("/stop").await;
    assert!(stopped.contains("Stopping"), "{stopped}");
}
