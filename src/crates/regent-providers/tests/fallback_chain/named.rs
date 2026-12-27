//! A stand-in is told its own name, not that of the model that failed.

use super::*;
use regent_providers::FallbackChat;
use std::sync::Mutex;

/// Keeps what it was told, then answers.
struct Told(Mutex<Vec<String>>);

#[async_trait]
impl ChatProvider for Told {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.0.lock().unwrap().push(request.system.clone());
        Flaky::healthy("stand-in").complete(request).await
    }

    fn model(&self) -> &str {
        "stand-in"
    }
}

#[tokio::test]
async fn a_stand_in_is_told_its_own_name() {
    let told = Arc::new(Told(Mutex::default()));
    let first = Flaky::failing_with("first", || ProviderError::RateLimited {
        retry_after_ms: None,
    });
    let chain = FallbackChat::new(vec![first, Arc::clone(&told) as Arc<dyn ChatProvider>]).unwrap();
    let system = ChatRequest::instructions("Be kind.", chain.model());
    let hello = || vec![ChatMessage::user("hello")];
    chain
        .complete(&ChatRequest::new(system, hello()))
        .await
        .unwrap();
    // Instructions that name no model stay as they are.
    chain
        .complete(&ChatRequest::new("Name this chat.", hello()))
        .await
        .unwrap();
    let want = ChatRequest::instructions("Be kind.", "stand-in");
    assert_eq!(
        *told.0.lock().unwrap(),
        [want, "Name this chat.".to_owned()]
    );
}
