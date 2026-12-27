//! `/create` typed in a webhook or REST message becomes its instruction.
use super::expand;

#[test]
fn a_chat_create_is_rewritten_and_plain_text_is_not() {
    let asked = expand("/create a launch teaser");
    assert!(
        asked.contains("a launch teaser") && asked.contains("create_project"),
        "{asked}"
    );
    assert_eq!(expand("hello"), "hello");
}

#[test]
fn init_and_learn_from_a_webhook_pass_through_unchanged() {
    for owner_only in ["/init", "/init add a rule", "/learn", "/learn ci flakes"] {
        assert_eq!(expand(owner_only), owner_only);
    }
}
