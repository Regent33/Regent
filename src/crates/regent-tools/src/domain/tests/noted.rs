use super::*;
use crate::{AllowAll, DenyAll};
use std::io::Write;
use std::sync::Mutex;

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Asked, and nobody was there.
struct Away;

#[async_trait]
impl ApprovalHandler for Away {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        ApprovalDecision::NoAnswer("nobody answered".into())
    }
}

fn noted(inner: Arc<dyn ApprovalHandler>) -> Noted {
    let session = Arc::new(OnceLock::from("chat-1".to_owned()));
    Noted { inner, session }
}

#[tokio::test]
async fn each_answer_is_one_line_without_what_was_to_be_done() {
    let lines = Lines::default();
    let to = lines.clone();
    let log = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || to.clone())
        .finish();
    let _on = tracing::subscriber::set_default(log);

    let auto = noted(Arc::new(AllowAll));
    let said = auto.request("terminal", "rm -r C:/private", "deletes files");
    assert_eq!(said.await, ApprovalDecision::Approve);
    let nobody = noted(Arc::new(DenyAll));
    assert!(
        nobody
            .request_spend("video", "x", "it is paid for")
            .await
            .denied()
    );
    nobody.request("ask_user", "Which colour?", "").await;
    let away = noted(Arc::new(Away));
    away.request("terminal", "x", "deletes files").await;

    let log = String::from_utf8(lines.0.lock().unwrap().clone()).unwrap();
    let log: Vec<&str> = log.lines().collect();
    assert_eq!(log.len(), 3, "{log:?}");
    assert!(log[2].contains("ran out") && !log[2].contains("a person"));
    for part in [
        SAFETY,
        "terminal",
        "deletes files",
        r#"answer="yes""#,
        "Auto mode",
        "chat-1",
    ] {
        assert!(log[0].contains(part), "{part}: {}", log[0]);
    }
    assert!(!log[0].contains("private"));
    assert!(log[1].contains(r#"answer="no""#) && log[1].contains("a person"));
}
