use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Answers with these statuses, one for each request, and counts them.
async fn host(
    statuses: &'static [u16],
) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let asked = std::sync::Arc::<std::sync::atomic::AtomicUsize>::default();
    let count = asked.clone();
    tokio::spawn(async move {
        for status in statuses {
            let (mut io, _) = listener.accept().await.unwrap();
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut buffer = [0; 4096];
            let _ = io.read(&mut buffer).await;
            let body = r#"{"choices":[{"message":{"content":"a page"}}],"error":{"message":"it must think"}}"#;
            let head = format!(
                "HTTP/1.1 {status} x\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            io.write_all(format!("{head}{body}").as_bytes())
                .await
                .unwrap();
        }
    });
    (base, asked)
}

#[tokio::test]
async fn a_model_that_must_think_is_asked_the_other_way_once_and_remembered() {
    let (base, asked) = host(&[400, 200, 200, 400]).await;
    let read = |think| ask_route(&base, "must-think", "", "q", "data:x", think);
    let count = || asked.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(read(false).await.unwrap(), "a page");
    assert_eq!(count(), 2);
    assert_eq!(read(false).await.unwrap(), "a page");
    assert_eq!(count(), 3, "it said so once");
    // Asked to think from the start, a refusal is a refusal.
    assert!(read(true).await.is_err());
    assert_eq!(count(), 4);
}
