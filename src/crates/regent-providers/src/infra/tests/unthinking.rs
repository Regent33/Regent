use super::*;

const CATALOG: &str = r#"{"data": [
    {"id": "optional", "reasoning": {"mandatory": false, "supported_efforts": ["max", "low", "none"]}},
    {"id": "bare", "reasoning": {"mandatory": false}},
    {"id": "always", "reasoning": {"mandatory": true, "supported_efforts": ["max", "high", "low"]}},
    {"id": "minimal", "reasoning": {"mandatory": true, "supported_efforts": ["high", "low", "minimal"]}},
    {"id": "strong", "reasoning": {"mandatory": true, "supported_efforts": ["max", "xhigh", "high"]}},
    {"id": "unlisted", "reasoning": {"mandatory": true}},
    {"id": "plain"}
]}"#;

#[test]
fn a_model_is_asked_for_the_least_it_lists() {
    note_catalog("least", CATALOG);
    for (model, word) in [
        ("optional", "none"),
        ("bare", "none"),
        ("always", "low"),
        ("minimal", "minimal"),
        ("strong", "high"),
        ("unlisted", "low"),
    ] {
        assert_eq!(least("least", model), Some(Some(word)), "{model}");
    }
    assert_eq!(least("least", "plain"), Some(None), "it never thinks");
    assert_eq!(least("least", "never-heard-of-it"), None);
    assert_eq!(least("another-endpoint", "optional"), None);
    note_catalog("broken", "not json");
    assert_eq!(least("broken", "optional"), None);
}
