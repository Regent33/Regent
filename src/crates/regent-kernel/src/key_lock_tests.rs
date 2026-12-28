use super::*;

#[test]
fn a_plain_value_passes_through_unchanged() {
    for plain in ["", "abc", " \"quoted\" ", "enc:v2:other"] {
        assert!(!is_locked(plain));
        assert_eq!(open("A_KEY", plain).unwrap(), plain);
    }
}

#[test]
fn settings_stay_readable_and_everything_else_counts_as_a_key() {
    for setting in ["REGENT_WHISPER_LANG", "REGENT_TELEGRAM_ALLOWED_USERS"] {
        assert!(is_setting(setting), "{setting}");
    }
    for key in [
        "REGENT_API_KEY",
        "REGENT_TELEGRAM_TOKEN",
        "GROQ_API_KEY_2",
        "REGENT_SPEECH_API_KEY_2",
        "TWILIO_ACCOUNT_SID",
        "SOMETHING_NEW",
    ] {
        assert!(!is_setting(key), "{key}");
    }
}

#[test]
fn what_cannot_be_opened_names_the_key_and_never_the_value() {
    for bad in ["enc:v1:AAAA", "enc:v1:not base64!", "\"enc:v1:\""] {
        let why = open("GROQ_API_KEY", bad).unwrap_err();
        assert!(why.contains("regent keys set GROQ_API_KEY"), "{why}");
        assert!(!why.contains("enc:v1:"), "{why}");
    }
}

/// Text the other system locked is known as locked, and never used as a key.
#[test]
fn a_value_locked_on_another_system_asks_to_be_entered_again() {
    let foreign = if cfg!(windows) {
        "enc:k1:AAAA"
    } else {
        "enc:v1:AAAA"
    };
    assert!(is_locked(foreign) && is_locked(&format!(" \"{foreign}\"")));
    assert_eq!(needs_master_key(foreign), cfg!(windows));
    let why = open("GROQ_API_KEY", foreign).unwrap_err();
    assert!(why.contains("regent keys set GROQ_API_KEY"), "{why}");
    assert!(!why.contains("AAAA"), "{why}");
}

/// Run it by hand on a Mac or a Linux desktop. It makes Regent's master key when
/// there is none, and never replaces or removes one.
#[cfg(not(windows))]
#[test]
#[ignore = "asks the real key store of this computer"]
fn the_real_key_store_locks_opens_and_renames() {
    let sealed = seal_for("A_KEY", "made-up", false).unwrap();
    assert!(needs_master_key(&sealed) && !sealed.contains("made-up"));
    assert_eq!(open("A_KEY", &sealed).unwrap(), "made-up");
    assert!(open("B_KEY", &sealed).is_err());
    let moved = renamed("A_KEY", "B_KEY", &sealed).unwrap();
    assert_eq!(open("B_KEY", &moved).unwrap(), "made-up");
}

/// Only a value bound to its name changes when it moves to another one.
#[test]
fn a_plain_or_windows_value_moves_as_it_is() {
    for value in ["made-up", "enc:v1:AAAA"] {
        assert_eq!(renamed("A_KEY", "B_KEY", value).unwrap(), value);
    }
}

#[cfg(windows)]
#[test]
fn a_locked_value_opens_to_exactly_the_original() {
    for plain in ["made-up-value", "k=v==", " space ", "ключ-🔑", "x"] {
        let sealed = seal(plain).unwrap();
        assert!(is_locked(&sealed) && !sealed.contains("made-up"));
        assert_eq!(open("A_KEY", &sealed).unwrap(), plain);
        assert_eq!(open("A_KEY", &format!("\"{sealed}\"")).unwrap(), plain);
    }
}

#[cfg(windows)]
#[test]
fn one_changed_byte_is_refused() {
    let sealed = seal("made-up-value").unwrap();
    let mut bytes = STANDARD.decode(&sealed[LOCKED.len()..]).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    let damaged = format!("{LOCKED}{}", STANDARD.encode(bytes));
    assert!(open("A_KEY", &damaged).is_err());
}

#[cfg(windows)]
#[test]
fn a_started_program_opens_its_environment_and_drops_what_it_cannot() {
    let sealed = seal("made-up-value").unwrap();
    // SAFETY: names no other test reads.
    unsafe {
        std::env::set_var("KEY_LOCK_TEST_GOOD", &sealed);
        std::env::set_var("KEY_LOCK_TEST_BAD", "enc:v1:AAAA");
        std::env::set_var("KEY_LOCK_TEST_PLAIN", "plain");
    }
    let failed = open_env();
    let env = |name: &str| std::env::var(name).ok();
    assert_eq!(env("KEY_LOCK_TEST_GOOD").as_deref(), Some("made-up-value"));
    assert_eq!(env("KEY_LOCK_TEST_BAD"), None);
    assert_eq!(env("KEY_LOCK_TEST_PLAIN").as_deref(), Some("plain"));
    assert_eq!(failed.len(), 1);
    assert!(failed[0].contains("KEY_LOCK_TEST_BAD"));
}

#[test]
fn why_a_key_did_not_open_is_kept_until_it_opens() {
    let name = "KEY_LOCK_TEST_WHY";
    assert_eq!(why_not_opened(name), None);
    let why = open(name, "enc:v1:AAAA").unwrap_err();
    assert_eq!(why_not_opened(name), Some(why));
    open(name, "a new value").unwrap();
    assert_eq!(why_not_opened(name), None);
}
