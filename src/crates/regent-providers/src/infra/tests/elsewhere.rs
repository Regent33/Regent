//! A provider that answers "ask over there" gets no second request: reqwest
//! follows it, and takes a key in a header of its own (`x-api-key`) and the
//! whole conversation along to the other server.

use crate::ChatRequest;
use crate::factory::chat_provider;
use crate::provider_kind::ProviderKind;
use regent_kernel::ChatMessage;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::{Duration, timeout};

#[tokio::test]
async fn a_key_is_never_taken_to_another_server() {
    for kind in [ProviderKind::Anthropic, ProviderKind::OpenRouter] {
        let stranger = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let there = stranger.local_addr().unwrap();
        let host = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", host.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = host.accept().await {
                let mut asked = [0; 16384];
                let _ = stream.read(&mut asked).await;
                let go = format!(
                    "HTTP/1.1 307 Temporary Redirect\r\nLocation: http://{there}/v1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(go.as_bytes()).await;
            }
        });
        let chat = chat_provider(kind, "made-up-key", Some(&url), "m1");
        let request = ChatRequest::new(String::new(), vec![ChatMessage::user("private")]);
        let asked = tokio::spawn(async move { chat.complete(&request).await });
        let came = timeout(Duration::from_secs(2), stranger.accept()).await;
        assert!(came.is_err(), "{kind:?}: the stranger was asked");
        asked.abort();
    }
}
