//! Unit tests for `pictures` (repo convention: tests/ folder via #[path]).

use crate::infra::db::Store;

fn store() -> Store {
    let store = Store::open_in_memory().unwrap();
    store.create_profile("work").unwrap();
    store
        .upsert_agent("Rev.2", "reviews", "Review.", None, None)
        .unwrap();
    store
}

fn all(store: &Store) -> Vec<(&'static str, String, String)> {
    store.list_pictures().unwrap()
}

fn row(owner: &'static str, name: &str, picture: &str) -> (&'static str, String, String) {
    (owner, name.to_owned(), picture.to_owned())
}

#[test]
fn every_profile_and_agent_keeps_its_own_picture() {
    let store = store();
    assert!(all(&store).is_empty());
    store.set_picture("profile", "default", Some("a")).unwrap();
    store.set_picture("profile", "work", Some("b")).unwrap();
    // An agent's name may have a dot in it.
    store.set_picture("agent", "Rev.2", Some("c")).unwrap();
    let mut got = all(&store);
    got.sort();
    assert_eq!(
        got,
        [
            row("agent", "Rev.2", "c"),
            row("profile", "default", "a"),
            row("profile", "work", "b"),
        ]
    );
    // Changed, then taken away.
    store.set_picture("profile", "work", Some("b2")).unwrap();
    assert!(all(&store).contains(&row("profile", "work", "b2")));
    store.set_picture("profile", "work", None).unwrap();
    assert!(!all(&store).iter().any(|(_, name, _)| name == "work"));
    // A picture is no profile and no character.
    assert_eq!(store.list_profiles().unwrap(), ["default", "work"]);
}

#[test]
fn nobody_who_is_not_there_gets_a_picture() {
    let store = store();
    for (owner, name) in [("profile", "nope"), ("agent", "work"), ("pet", "work")] {
        assert!(
            store.set_picture(owner, name, Some("x")).is_err(),
            "{owner} {name}"
        );
    }
    assert!(all(&store).is_empty());
}

#[test]
fn a_picture_goes_with_its_owner() {
    let store = store();
    store.set_picture("profile", "work", Some("b")).unwrap();
    store.set_picture("agent", "Rev.2", Some("c")).unwrap();
    store.rename_profile("work", "office").unwrap();
    assert!(all(&store).contains(&row("profile", "office", "b")));
    store.delete_profile("office").unwrap();
    assert!(store.remove_agent("Rev.2").unwrap());
    assert!(all(&store).is_empty());
}
