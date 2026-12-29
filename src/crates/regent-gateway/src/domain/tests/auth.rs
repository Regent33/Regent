use super::*;

fn policy(allowlist: &[&str]) -> AuthPolicy {
    AuthPolicy::new(AuthSnapshot {
        allowlist: allowlist.iter().map(|s| (*s).to_owned()).collect(),
        ..AuthSnapshot::default()
    })
}

#[test]
fn a_stranger_is_denied_until_a_code_lets_them_in_once() {
    let auth = policy(&["telegram:1"]);
    assert_eq!(auth.role("telegram:1"), Some(Role::Operator));
    assert_eq!(auth.role("telegram:2"), None);

    assert!(!auth.try_redeem_code("PAIR-NOPE", "telegram:2"));
    assert_eq!(auth.role("telegram:2"), None);

    let code = auth.create_pairing_code(Role::Guest);
    assert!(auth.try_redeem_code(&code, "telegram:2"));
    assert_eq!(auth.role("telegram:2"), Some(Role::Guest));
    assert!(!auth.try_redeem_code(&code, "telegram:3"), "one use");
}

#[test]
fn only_an_operator_code_makes_an_operator() {
    let auth = policy(&[]);
    let code = auth.create_pairing_code(Role::Operator);
    assert!(auth.try_redeem_code(&code.to_lowercase(), "slack:U1"));
    assert_eq!(auth.role("slack:U1"), Some(Role::Operator));
}

/// Anyone can send an email or a text message in the owner's name.
#[test]
fn nobody_is_an_operator_where_the_sender_can_be_faked() {
    let faked = [
        "email:me@x.com",
        "twilio_sms:+15550100",
        "jira:1",
        "azure_devops:1",
    ];
    let auth = policy(&faked);
    for user in faked {
        assert_eq!(auth.role(user), Some(Role::Guest), "{user}");
    }
}

/// Allow-all opens the door; it doesn't hand out the owner's rights.
#[test]
fn allow_all_lets_everyone_in_as_a_guest() {
    let auth = AuthPolicy::new(AuthSnapshot {
        allow_all: true,
        allowlist: ["telegram:1".to_owned()].into(),
        ..AuthSnapshot::default()
    });
    assert_eq!(auth.role("anything:anyone"), Some(Role::Guest));
    assert_eq!(auth.role("telegram:1"), Some(Role::Operator));
}

#[test]
fn a_code_stops_working_after_ten_minutes() {
    let auth = policy(&[]);
    let code = auth.create_pairing_code(Role::Guest);
    let later = Instant::now() + CODE_LIFE + Duration::from_secs(1);
    assert!(!auth.redeem_at(&code, "telegram:2", later));
    assert_eq!(auth.role("telegram:2"), None);
}

/// Guessing is cut off, even when the guess would be right.
#[test]
fn a_stranger_who_keeps_guessing_is_ignored() {
    let auth = policy(&[]);
    let code = auth.create_pairing_code(Role::Guest);
    for n in 0..TRIES_PER_MINUTE {
        assert!(!auth.try_redeem_code(&format!("PAIR-{n:012}"), "telegram:2"));
    }
    assert!(!auth.try_redeem_code(&code, "telegram:2"));
    assert!(auth.try_redeem_code(&code, "telegram:3"), "others can");
}

/// `regent auth revoke` edits the file while the gateway runs. It used to be
/// written back from memory within a minute, so nobody stayed revoked.
#[test]
fn revoking_works_at_once_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    let auth = AuthPolicy::stored(dir.path());
    for user in ["slack:U1", "slack:U2"] {
        let code = auth.create_pairing_code(Role::Guest);
        assert!(auth.try_redeem_code(&code, user));
    }
    let mut saved = load_auth_snapshot(dir.path());
    assert!(
        saved.paired.remove("slack:U1"),
        "a pairing is saved at once"
    );
    persist_auth_snapshot(dir.path(), &saved).unwrap();

    assert_eq!(auth.role("slack:U1"), None);
    assert_eq!(auth.role("slack:U2"), Some(Role::Guest));
    // The next pairing saves the file again, without the revoked one.
    let code = auth.create_pairing_code(Role::Guest);
    assert!(auth.try_redeem_code(&code, "slack:U3"));
    let saved = load_auth_snapshot(dir.path()).paired;
    assert!(!saved.contains("slack:U1") && saved.contains("slack:U3"));
}

/// A file from before roles existed: whoever was paired then is a guest.
#[test]
fn an_older_file_still_loads() {
    let dir = tempfile::tempdir().unwrap();
    let old = r#"{"allow_all":false,"allowlist":[],"paired":["telegram:7"]}"#;
    std::fs::write(dir.path().join("gateway-auth.json"), old).unwrap();
    let auth = AuthPolicy::stored(dir.path());
    assert_eq!(auth.role("telegram:7"), Some(Role::Guest));
}

/// The number alone, or the whole of what the bot said.
#[test]
fn a_telegram_number_is_taken_either_way() {
    assert_eq!(on_telegram("123"), "telegram:123");
    assert_eq!(on_telegram("telegram:123"), "telegram:123");
}
