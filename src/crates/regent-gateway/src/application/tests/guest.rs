use super::*;
use regent_tools::core_catalog_from_env;

#[test]
fn a_guest_has_a_conversation_of_their_own() {
    let operator = conversation_for(Role::Operator, "slack:C1".into());
    let guest = conversation_for(Role::Guest, "slack:C1".into());
    assert_ne!(operator, guest);
    assert!(is_guest(&guest) && !is_guest(&operator));
    // Both answer in the same chat.
    assert_eq!(chat_of(&guest), "slack:C1");
    assert_eq!(chat_of(&operator), "slack:C1");
}

/// A chat id is the platform's to choose: it can't leave the folder, or share
/// one with another chat.
#[test]
fn a_guests_folder_is_its_own_whatever_the_chat_is_called() {
    let home = Path::new("home");
    let area = |key: &str| guest_area(home, key);
    let guests = home.join("artifacts").join("chat").join("guests");
    for key in ["slack:C1#guest", "x:../../..#guest", "x:a/b\\c#guest"] {
        assert_eq!(area(key).parent(), Some(guests.as_path()), "{key}");
    }
    assert_ne!(area("x:a/b#guest"), area("x:a_b#guest"));
}

#[test]
fn a_guest_gets_no_shell_no_screen_and_no_way_to_load_them() {
    let mut catalog = core_catalog_from_env().unwrap();
    assert!(catalog.names().iter().any(|name| name == "terminal"));
    keep_guest_tools(&mut catalog);
    let names = catalog.names();
    assert!(names.iter().any(|name| name == "read_file"));
    for name in &names {
        assert!(GUEST_TOOLS.contains(&name.as_str()), "{name}");
    }
}
