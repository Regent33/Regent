//! Locking the key file: only a temporary folder and made-up values.

#[cfg(windows)]
use super::super::{remove_env_var_at, swap_env_vars_at, upsert_env_var_at};
use super::*;
use std::path::PathBuf;

const PLAIN: &str = "# my keys\n\
    GROQ_API_KEY=made-up-one\n\
    \n\
    REGENT_WHISPER_LANG=en\n\
    \u{20} OPENAI_API_KEY = \"made=up two\" \n\
    # OLD_API_KEY=made-up-old\n\
    REGENT_TELEGRAM_ALLOWED_USERS=12,34\n\
    EMPTY_API_KEY=\n\
    TWILIO_ACCOUNT_SID=made-up-sid\n";

fn file(text: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(&path, text).unwrap();
    (dir, path)
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// No lock and no temporary file stays behind.
fn only_the_file_is_left(dir: &tempfile::TempDir) {
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

/// No key store, or a master key that is gone: the file stays as it was. The
/// lock is told whether values are saved that only the master key opens.
#[test]
fn a_system_that_cannot_lock_changes_nothing() {
    for (more, depended) in [("", false), ("EXA_API_KEY=enc:k1:AAAA\n", true)] {
        let before = format!("{PLAIN}{more}");
        let (dir, path) = file(&before);
        // The first key locks, the second doesn't.
        let why = lock_with(&path, |name, _, told| {
            assert_eq!(told, depended);
            match name {
                "GROQ_API_KEY" => Ok("enc:k1:AAAA".to_owned()),
                _ => Err("no key store".to_owned()),
            }
        });
        assert_eq!(why.unwrap_err(), "no key store");
        assert_eq!(text(&path), before);
        only_the_file_is_left(&dir);
    }
}

/// Already locked, but its master key can't open it here: `lock` says so and
/// doesn't count it as locked. (Damaged text, so no real key store is asked.)
#[test]
fn a_lock_does_not_pass_over_what_the_master_key_cannot_open() {
    let before = "EXA_API_KEY=enc:k1:not base64!\nGROQ_API_KEY=made-up-one\n";
    let (dir, path) = file(before);
    let why = lock_key_file(&path).unwrap_err();
    assert!(why.contains("regent keys set EXA_API_KEY"), "{why}");
    assert_eq!(text(&path), before);
    only_the_file_is_left(&dir);
}

#[cfg(windows)]
#[test]
fn lock_then_unlock_gives_back_the_same_file() {
    let (dir, path) = file(PLAIN);
    let done = lock_key_file(&path).unwrap();
    let keys = ["GROQ_API_KEY", "OPENAI_API_KEY", "TWILIO_ACCOUNT_SID"];
    assert_eq!(done.keys, keys);
    let settings = ["REGENT_WHISPER_LANG", "REGENT_TELEGRAM_ALLOWED_USERS"];
    assert_eq!(done.settings, settings);
    assert_eq!(done.commented, ["OLD_API_KEY"]);

    let locked = text(&path);
    for gone in ["made-up-one", "made=up two", "made-up-sid"] {
        assert!(!locked.contains(gone), "a key is still readable");
    }
    let names = |text: &str| -> Vec<String> {
        text.lines()
            .map(|line| line.split('=').next().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names(&locked), names(PLAIN), "names, comments and order");
    only_the_file_is_left(&dir);

    // Locking again changes nothing.
    assert_eq!(lock_key_file(&path).unwrap().keys, keys);
    assert_eq!(text(&path), locked);

    assert_eq!(unlock_key_file(&path).unwrap().keys, keys);
    assert_eq!(text(&path), PLAIN);
    only_the_file_is_left(&dir);
}

#[cfg(windows)]
#[test]
fn one_value_that_cannot_be_opened_stops_the_unlock_and_keeps_the_file() {
    let (dir, path) = file("GROQ_API_KEY=made-up-one\n");
    lock_key_file(&path).unwrap();
    let broken = format!("{}EXA_API_KEY=enc:v1:AAAA\n", text(&path));
    std::fs::write(&path, &broken).unwrap();
    let why = unlock_key_file(&path).unwrap_err();
    assert!(why.contains("regent keys set EXA_API_KEY"), "{why}");
    assert_eq!(text(&path), broken);
    only_the_file_is_left(&dir);
}

#[cfg(windows)]
#[test]
fn a_file_that_reads_back_wrong_never_replaces_the_old_one() {
    let (dir, path) = file(PLAIN);
    let why = rewrite(&path, |_, _| Ok("something else".to_owned())).unwrap_err();
    assert!(why.contains("did not read back"), "{why}");
    assert_eq!(text(&path), PLAIN);
    only_the_file_is_left(&dir);
}

#[cfg(windows)]
#[test]
fn a_key_saved_into_a_locked_file_is_locked_and_a_setting_is_not() {
    let (_dir, path) = file("GROQ_API_KEY=made-up-one\n");
    // Not locked yet: saved as given.
    upsert_env_var_at(&path, "EXA_API_KEY", "made-up-exa").unwrap();
    assert!(text(&path).contains("EXA_API_KEY=made-up-exa"));

    lock_key_file(&path).unwrap();
    upsert_env_var_at(&path, "EXA_API_KEY", "made-up-new").unwrap();
    upsert_env_var_at(&path, "REGENT_WHISPER_LANG", "nl").unwrap();
    let saved = text(&path);
    assert!(!saved.contains("made-up"));
    assert!(saved.contains("REGENT_WHISPER_LANG=nl"));
    let line = saved.lines().find(|l| l.starts_with("EXA_API_KEY=enc:v1:"));
    assert_eq!(opened(line.unwrap()).unwrap(), "EXA_API_KEY=made-up-new");

    // The CLI saves through the same rule.
    let kept = |key, value| locked_for_saving(&path, key, value).unwrap();
    assert!(kept("FAL_KEY", "made-up-fal").is_some_and(|v| is_locked(&v)));
    assert_eq!(kept("REGENT_WHISPER_LANG", "en"), None);
}

#[cfg(windows)]
#[test]
fn a_locked_file_can_be_swapped_listed_and_cleaned() {
    let (_dir, path) = file("GROQ_API_KEY=made-up-one\nGROQ_API_KEY_2=made-up-two\n");
    lock_key_file(&path).unwrap();
    let swapped = swap_env_vars_at(&path, "GROQ_API_KEY", "GROQ_API_KEY_2").unwrap();
    // What this process gets is the opened key, never the locked text.
    assert_eq!(swapped, ("made-up-one".into(), "made-up-two".into()));
    assert!(!text(&path).contains("made-up"));

    let lines = read_lines(&path).unwrap();
    let first = lines.iter().find(|l| l.starts_with("GROQ_API_KEY="));
    assert_eq!(opened(first.unwrap()).unwrap(), "GROQ_API_KEY=made-up-two");
    let value = first.unwrap().split_once('=').unwrap().1;
    assert_eq!(shown("GROQ_API_KEY", value), "****-two");
    assert!(shown("GROQ_API_KEY", "enc:v1:AAAA").contains("enter it again"));

    assert!(remove_env_var_at(&path, "GROQ_API_KEY_2").unwrap());
}

/// The live merge puts the opened key in the environment, and never the locked
/// text, also not for a key that can't be opened.
#[cfg(windows)]
#[test]
fn the_merge_opens_locked_keys_and_drops_what_it_cannot() {
    use super::super::credentials::apply_credential_lines;
    let sealed = seal("made-up-merge").unwrap();
    // SAFETY: names no other test reads.
    unsafe { std::env::set_var("LOCKMERGE_BAD_API_KEY", "enc:v1:AAAA") };
    let lines = [
        format!("LOCKMERGE_GOOD_API_KEY={sealed}"),
        "LOCKMERGE_BAD_API_KEY=enc:v1:AAAA".to_owned(),
    ];
    assert_eq!(apply_credential_lines(&lines), 1);
    let env = |name: &str| std::env::var(name).ok();
    assert_eq!(
        env("LOCKMERGE_GOOD_API_KEY").as_deref(),
        Some("made-up-merge")
    );
    assert_eq!(env("LOCKMERGE_BAD_API_KEY"), None);
    assert_eq!(
        apply_credential_lines(&lines),
        0,
        "nothing new the next time"
    );
}
