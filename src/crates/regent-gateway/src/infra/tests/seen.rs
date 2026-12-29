use super::*;

fn comes(seen: &Seen, app: &str, id: usize, at: Option<u64>) -> bool {
    seen.is_new(app, &[format!("chat m{id}")], at)
}

#[test]
fn a_message_counts_once_after_a_busy_day_and_a_restart_too() {
    let home = tempfile::tempdir().unwrap();
    let seen = Seen::stored(home.path());
    assert!(comes(&seen, "slack", 0, None));
    assert!(!comes(&seen, "slack", 0, None), "again at once");
    for id in 1..PER_APP {
        assert!(comes(&seen, "slack", id, None));
    }
    assert!(!comes(&seen, "slack", 0, None), "after a busy day");
    assert!(comes(&seen, "teams", 0, None), "each app has its own");

    let seen = Seen::stored(home.path());
    assert!(!comes(&seen, "slack", 0, None), "after a restart");
    assert!(!comes(&seen, "teams", 0, None), "after a restart");
}

/// A stranger can write ten thousand mails, and send an old one again then.
#[test]
fn what_no_longer_fits_stays_out_by_its_time() {
    let home = tempfile::tempdir().unwrap();
    let seen = Seen::stored(home.path());
    let long = PER_APP * 3 + SLACK * 2;
    for id in 0..long {
        assert!(comes(&seen, "email", id, Some(1000 + id as u64)));
    }
    for seen in [seen, Seen::stored(home.path())] {
        for id in [0, 1, PER_APP, long - PER_APP - 1, long - 1] {
            assert!(!comes(&seen, "email", id, Some(1000 + id as u64)), "{id}");
        }
    }
    let lines = std::fs::read_to_string(home.path().join(FILE)).unwrap();
    let lines = lines.lines().count();
    assert!(lines <= PER_APP * 2 + SLACK + 1, "{lines} lines");
}

/// The gateway waits for the App's address and takes it over when the App
/// closes, with what came in until then.
#[test]
fn what_another_process_saw_is_known_here() {
    let home = tempfile::tempdir().unwrap();
    let (app, gateway) = (Seen::stored(home.path()), Seen::stored(home.path()));
    assert!(comes(&gateway, "teams", 1, None));
    assert!(comes(&app, "teams", 2, None));
    assert!(!comes(&gateway, "teams", 2, None));
    assert!(!comes(&app, "teams", 1, None));
}

/// One post may carry several messages; an app that tries again may add one.
#[test]
fn a_post_is_new_while_anything_in_it_is() {
    let seen = Seen::in_memory();
    let post = |ids: &[&str]| {
        let marks: Vec<_> = ids.iter().map(|&id| id.to_owned()).collect();
        seen.is_new("line", &marks, None)
    };
    assert!(post(&["a", "b"]));
    assert!(!post(&["b", "a"]));
    assert!(post(&["b", "c"]));
}

#[test]
fn a_damaged_file_costs_only_the_damaged_lines() {
    let home = tempfile::tempdir().unwrap();
    assert!(comes(&Seen::stored(home.path()), "slack", 1, None));
    let file = home.path().join(FILE);
    let good = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("slack zz\n\u{1F600}\n{good}slack 12")).unwrap();
    assert!(!comes(&Seen::stored(home.path()), "slack", 1, None));
}
