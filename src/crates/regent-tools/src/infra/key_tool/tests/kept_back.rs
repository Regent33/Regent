use super::*;

// Made up.
const KEY: &str = "tvly-dev-a1b2c3d4e5f6g7h8";

#[test]
fn the_model_gets_a_number_and_the_number_gives_the_key() {
    let said = keep_keys_back(&format!("Here's my Tavily key {KEY}, save it."));
    assert!(!said.contains(KEY), "{said}");
    assert!(
        !said.contains("tvly"),
        "not even whose it is by its shape: {said}"
    );
    assert!(said.starts_with("Here's my Tavily key [key ") && said.ends_with("], save it."));
    let number = said.split("[key ").nth(1).unwrap()[..8].to_owned();
    assert_ne!(
        number,
        Sha256::digest(KEY)
            .iter()
            .take(4)
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        "salted"
    );
    for way in [
        number.clone(),
        format!("key {number}"),
        format!(" [key {number}: Regent kept it from you…]"),
        number.to_uppercase(),
    ] {
        assert_eq!(given_key(&way), Given::Kept(KEY.into()), "{way}");
    }
    // The same key again is the same number, and one entry.
    assert!(keep_keys_back(KEY).contains(&number));
    // From here on it is masked wherever it turns up.
    assert!(!regent_kernel::redact_secrets(&format!("x{KEY}y")).contains(KEY));
}

#[test]
fn a_message_without_a_key_is_left_as_it_is() {
    for text in [
        "",
        "play my favorite song",
        "the key user_settings_v2 is missing",
    ] {
        assert_eq!(keep_keys_back(text), text);
    }
}

#[test]
fn a_number_nobody_knows_says_so_and_a_key_is_no_number() {
    assert_eq!(given_key("0badc0de"), Given::Gone);
    assert_eq!(given_key("[key 0badc0de: Regent kept it]"), Given::Gone);
    for plain in ["", "swordfish", "BSAx9y8z7w6v5u4t3s2", "0badc0de0badc0de"] {
        assert_eq!(given_key(plain), Given::Plain, "{plain}");
    }
}

#[test]
fn a_card_shows_enough_to_know_it_by() {
    assert_eq!(known_by(KEY), "begins with tvly, 25 characters");
    assert_eq!(known_by("é"), "begins with é, 1 characters");
}
