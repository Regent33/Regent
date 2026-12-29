use super::*;
use regent_kernel::ChatMessage;

#[tokio::test]
async fn it_answers_every_call_with_its_reason_and_never_goes_anywhere_else() {
    let chain = Unavailable::new(
        "nvidia/nemotron",
        "provider 'nvidia' has no API key (set $NVIDIA_API_KEY)",
    );
    assert_eq!(chain.model(), "nvidia/nemotron");
    let request = ChatRequest::new("system", vec![ChatMessage::user("hi")]);
    for _ in 0..2 {
        let error = chain.complete(&request).await.unwrap_err();
        assert!(matches!(error, ProviderError::NotConfigured(_)));
        assert!(error.to_string().contains("NVIDIA_API_KEY"), "{error}");
        assert!(!error.should_failover(), "there is no next link to move to");
    }
}
