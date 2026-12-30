//! The API Keys page's sub-label data: every hosted kind says where to get a
//! key, and a shape is only ever a prefix, never something that reads as a key.

use crate::provider_kind::ProviderKind;

#[test]
fn every_hosted_kind_links_its_own_keys_page_and_servers_you_run_link_none() {
    for kind in ProviderKind::ALL {
        let hint = kind.key_hint();
        if kind.needs_key() {
            let url = hint
                .url
                .unwrap_or_else(|| panic!("{kind:?} has no keys page"));
            assert!(url.starts_with("https://"), "{kind:?}: {url}");
        } else {
            assert_eq!(
                hint.url, None,
                "{kind:?}: a server you run has no keys page"
            );
        }
        if let Some(shape) = hint.shape {
            assert!(shape.ends_with('…'), "{kind:?}: a prefix shape ends in …");
            assert!(shape.chars().count() <= 12, "{kind:?}: never a real key");
        }
    }
}

#[test]
fn well_known_prefixes_are_shown() {
    assert_eq!(ProviderKind::OpenRouter.key_hint().shape, Some("sk-or-…"));
    assert_eq!(ProviderKind::Nvidia.key_hint().shape, Some("nvapi-…"));
    assert_eq!(ProviderKind::Groq.key_hint().shape, Some("gsk_…"));
    assert_eq!(ProviderKind::Anthropic.key_hint().shape, Some("sk-ant-…"));
}

/// Local Ollama and Ollama Cloud share OLLAMA_API_KEY, but only the cloud
/// service ever needs it: its hint is the cloud one, pointing at ollama.com.
#[test]
fn the_shared_ollama_key_points_at_the_cloud_service() {
    let url = ProviderKind::OllamaCloud.key_hint().url.unwrap();
    assert!(url.starts_with("https://ollama.com/"), "{url}");
    assert_eq!(ProviderKind::Ollama.key_hint().url, None);
}
