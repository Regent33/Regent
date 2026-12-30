//! Regent anywhere's switch and first-time consent.
use super::{anywhere_status, anywhere_writes};
use serde_json::json;

#[test]
fn it_is_on_and_unasked_until_set() {
    assert_eq!(
        anywhere_status(None, None, None),
        json!({"enabled": true, "consent": null, "wake": false})
    );
    assert_eq!(
        anywhere_status(Some("off"), Some("declined"), Some("on")),
        json!({"enabled": false, "consent": "declined", "wake": true})
    );
    assert_eq!(
        anywhere_status(Some("on"), Some("maybe"), None)["consent"],
        json!(null)
    );
}

#[test]
fn hey_regent_is_off_until_turned_on_and_brings_regent_anywhere_with_it() {
    assert_eq!(anywhere_status(None, None, Some("yes"))["wake"], false);
    assert_eq!(
        anywhere_writes(&json!({"wake": true})).unwrap(),
        [
            ("REGENT_ANYWHERE", "on".to_owned()),
            ("REGENT_ANYWHERE_CONSENT", "allowed".to_owned()),
            ("REGENT_ANYWHERE_WAKE", "on".to_owned()),
        ]
    );
    // Off touches nothing else: the keys still work.
    assert_eq!(
        anywhere_writes(&json!({"wake": false})).unwrap(),
        [("REGENT_ANYWHERE_WAKE", "off".to_owned())]
    );
}

#[test]
fn turning_it_on_agrees_and_declining_turns_it_off() {
    assert_eq!(
        anywhere_writes(&json!({"enabled": true})).unwrap(),
        [
            ("REGENT_ANYWHERE", "on".to_owned()),
            ("REGENT_ANYWHERE_CONSENT", "allowed".to_owned()),
        ]
    );
    assert_eq!(
        anywhere_writes(&json!({"consent": "declined"})).unwrap(),
        [
            ("REGENT_ANYWHERE_CONSENT", "declined".to_owned()),
            ("REGENT_ANYWHERE", "off".to_owned()),
        ]
    );
    assert_eq!(
        anywhere_writes(&json!({"consent": "allowed"})).unwrap(),
        [("REGENT_ANYWHERE_CONSENT", "allowed".to_owned())]
    );
    // Off keeps whatever was agreed: turning it back on asks nothing again.
    assert_eq!(
        anywhere_writes(&json!({"enabled": false})).unwrap(),
        [("REGENT_ANYWHERE", "off".to_owned())]
    );
}

#[test]
fn contradictions_and_junk_are_refused() {
    let err = |p| anywhere_writes(&p).unwrap_err();
    assert!(err(json!({"enabled": true, "consent": "declined"})).contains("can't"));
    assert!(err(json!({"consent": "yes"})).contains("allowed or declined"));
    assert!(err(json!({"enabled": "on"})).contains("true or false"));
    assert!(err(json!({"wake": "on"})).contains("true or false"));
    assert!(err(json!({"wake": true, "enabled": false})).contains("needs"));
    assert!(err(json!({"wake": true, "consent": "declined"})).contains("can't"));
    assert!(err(json!({})).contains("give"));
}
