//! Unit tests for `sandbox_ops`: what `sandbox.set` and the allowlist accept.

use super::{domain_entry, edit_list, set_edits};
use serde_json::json;

#[test]
fn set_takes_the_owners_switches_and_nothing_else() {
    let edits = set_edits(&json!({"enabled": false, "vm": true})).unwrap();
    assert_eq!(
        edits,
        [
            ("sandbox.enabled".to_owned(), json!(false)),
            ("sandbox.vm".to_owned(), json!(true))
        ]
    );
    let err = set_edits(&json!({"enabled": false, "kind": "chat_platform"})).unwrap_err();
    assert!(err.contains("always run sandboxed"), "{err}");
    let err = set_edits(&json!({"enable": false})).unwrap_err();
    assert!(err.contains("'enable'"), "{err}");
    let err = set_edits(&json!({"enabled": "no"})).unwrap_err();
    assert!(err.contains("true or false"), "{err}");
    assert!(set_edits(&json!({})).is_err());
}

#[test]
fn a_domain_is_a_host_or_a_dotted_suffix() {
    assert_eq!(domain_entry(" Crates.IO. ").unwrap(), "crates.io");
    assert_eq!(domain_entry("*.npmjs.org").unwrap(), ".npmjs.org");
    assert_eq!(domain_entry(".npmjs.org").unwrap(), ".npmjs.org");
    assert_eq!(domain_entry("140.82.112.3").unwrap(), "140.82.112.3");
    for bad in [
        "",
        "http://x.com",
        "x.com/path",
        "a b.com",
        "*.1.2.3.4",
        "x.com:443",
        ".",
    ] {
        assert!(domain_entry(bad).is_err(), "{bad:?} was taken");
    }
}

#[test]
fn the_allowlist_gains_an_entry_once_and_loses_every_spelling() {
    let list = edit_list(vec!["Crates.io".into()], "crates.io", true);
    assert_eq!(list, ["Crates.io"]);
    let list = edit_list(list, ".npmjs.org", true);
    assert_eq!(list, ["Crates.io", ".npmjs.org"]);
    let list = edit_list(
        vec!["*.npmjs.org".into(), "crates.io".into()],
        ".npmjs.org",
        false,
    );
    assert_eq!(list, ["crates.io"]);
}
