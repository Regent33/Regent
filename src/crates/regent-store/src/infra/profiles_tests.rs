//! Unit tests for `profiles` (extracted for the file-size rule).

use crate::infra::db::Store;

fn store() -> Store {
    Store::open_in_memory().unwrap()
}

#[test]
fn default_profile_always_exists_and_is_active() {
    let store = store();
    assert_eq!(store.active_profile(), "default");
    assert_eq!(store.list_profiles().unwrap(), vec!["default"]);
}

#[test]
fn create_switch_and_namespaced_persona_roundtrip() {
    let store = store();
    store.set_persona("soul", "default soul").unwrap();
    store.create_profile("work").unwrap();
    store.switch_profile("work").unwrap();
    assert_eq!(store.active_profile(), "work");
    // The new profile starts empty; writes land in its namespace.
    assert_eq!(store.get_persona("soul").unwrap(), "");
    store.set_persona("soul", "work soul").unwrap();
    assert_eq!(store.get_persona("soul").unwrap(), "work soul");
    // Switching back restores the untouched default persona.
    store.switch_profile("default").unwrap();
    assert_eq!(store.get_persona("soul").unwrap(), "default soul");
    assert_eq!(store.list_profiles().unwrap(), vec!["default", "work"]);
}

#[test]
fn constitution_is_global_across_profiles() {
    let store = store();
    store
        .set_persona("constitution", "the values layer")
        .unwrap();
    store.create_profile("alt").unwrap();
    store.switch_profile("alt").unwrap();
    assert_eq!(
        store.get_persona("constitution").unwrap(),
        "the values layer",
        "ADR-028: a profile switch must never swap the constitution"
    );
}

#[test]
fn bad_names_duplicates_and_unknown_switch_are_rejected() {
    let store = store();
    assert!(store.create_profile("Bad Name!").is_err());
    assert!(store.create_profile("a.b").is_err(), "a dot ends the name");
    for any_alphabet in ["андрей", "小明", "がくせい", "josé-2"] {
        store.create_profile(any_alphabet).unwrap();
        store.switch_profile(any_alphabet).unwrap();
        assert_eq!(store.active_profile(), any_alphabet);
        store.delete_profile(any_alphabet).unwrap();
    }
    assert!(store.create_profile("").is_err());
    assert!(store.create_profile("default").is_err(), "default is taken");
    store.create_profile("work").unwrap();
    assert!(store.create_profile("work").is_err(), "duplicate");
    assert!(store.switch_profile("nope").is_err(), "unknown profile");
}

/// What every profile holds: its character and its notes about the owner.
fn filled(store: &Store, name: &str) {
    store.create_profile(name).unwrap();
    store.switch_profile(name).unwrap();
    store.set_persona("soul", "calm").unwrap();
    store.set_persona("about.goals", "a second shop").unwrap();
}

#[test]
fn a_rename_keeps_everything_and_the_active_mark() {
    let store = store();
    filled(&store, "work");
    // A name that only begins the same must not be swept along.
    store.create_profile("work-2").unwrap();
    store.rename_profile("work", "office").unwrap();
    assert_eq!(store.active_profile(), "office");
    assert_eq!(store.get_persona("soul").unwrap(), "calm");
    assert_eq!(store.get_persona("about.goals").unwrap(), "a second shop");
    assert_eq!(
        store.list_profiles().unwrap(),
        ["default", "office", "work-2"]
    );
    // One that isn't active leaves the active one alone.
    store.rename_profile("work-2", "work").unwrap();
    assert_eq!(store.active_profile(), "office");
}

#[test]
fn a_refused_rename_changes_nothing() {
    let store = store();
    filled(&store, "work");
    store.create_profile("home").unwrap();
    for (from, to) in [
        ("default", "x"),
        ("work", "home"),
        ("work", "default"),
        ("work", "Bad Name!"),
        ("work", ""),
        ("nope", "x"),
    ] {
        assert!(store.rename_profile(from, to).is_err(), "{from} to {to}");
    }
    assert_eq!(store.active_profile(), "work");
    assert_eq!(store.get_persona("soul").unwrap(), "calm");
    assert_eq!(store.list_profiles().unwrap(), ["default", "home", "work"]);
}

#[test]
fn a_delete_takes_only_its_own_and_goes_back_to_default() {
    let store = store();
    store.set_persona("soul", "the main one").unwrap();
    filled(&store, "work");
    store.create_profile("work-2").unwrap();
    store.delete_profile("work").unwrap();
    assert_eq!(store.active_profile(), "default");
    assert_eq!(store.get_persona("soul").unwrap(), "the main one");
    assert_eq!(store.list_profiles().unwrap(), ["default", "work-2"]);
    // Made again, it starts empty: nothing was left behind.
    store.create_profile("work").unwrap();
    store.switch_profile("work").unwrap();
    assert_eq!(store.get_persona("about.goals").unwrap(), "");
    assert!(store.delete_profile("default").is_err(), "the main one");
    assert!(store.delete_profile("nope").is_err());
}
