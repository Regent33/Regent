use super::*;
use regent_kernel::SessionId;

fn answer<'a>(model: &'a str, kind: &'a str, cost_nanos: Option<i64>) -> Used<'a> {
    Used {
        model,
        kind,
        input: 1_000,
        cached: 900,
        output: 50,
        cost_nanos,
    }
}

fn session(store: &Store, parent: Option<&SessionId>) -> SessionId {
    let id = SessionId::generate();
    store
        .create_session(&id, "deacon", None, None, parent)
        .unwrap();
    id
}

/// Name, calls, calls with a price, price.
fn lines(sums: &[UsageSum]) -> Vec<(&str, i64, i64, i64)> {
    let line = |s: &UsageSum| (s.calls, s.priced, s.cost_nanos);
    (sums.iter().map(|s| (s.name.as_str(), line(s))))
        .map(|(name, (calls, priced, cost))| (name, calls, priced, cost))
        .collect()
}

#[test]
fn a_week_adds_up_by_model_kind_and_day_and_older_days_stay_out() {
    let store = Store::open_in_memory().unwrap();
    let chat = session(&store, None);
    let terra = answer("terra", "deacon", Some(2_000));
    store.record_usage(&chat, &terra).unwrap();
    store.record_usage(&chat, &terra).unwrap();
    let title = answer("haiku", "title", None);
    store.record_unscoped_usage(&title).unwrap();
    let old = "INSERT INTO usage_days VALUES
        (date('now', 'localtime', '-7 days'), '', 'terra', 'code', 1, 9, 0, 9, 1, 5)";
    store.with_write(|tx| tx.execute(old, [])).unwrap();

    let week = |by| store.usage(UsageOf::Days(7), by).unwrap();
    let models = week(UsageBy::Model);
    assert_eq!(lines(&models), [("terra", 2, 2, 4_000), ("haiku", 1, 0, 0)]);
    assert_eq!(
        (models[0].input, models[0].cached, models[0].output),
        (2_000, 1_800, 100)
    );
    let kinds = week(UsageBy::Kind);
    assert_eq!(lines(&kinds), [("deacon", 2, 2, 4_000), ("title", 1, 0, 0)]);
    assert_eq!(week(UsageBy::Day).len(), 1);
    let longer = store.usage(UsageOf::Days(8), UsageBy::Day).unwrap();
    assert_eq!(longer.len(), 2, "a day further back");
}

/// A long chat goes on in a new session, and an agent works in one of its own.
#[test]
fn a_chat_is_all_its_parts_and_no_other_chat() {
    let store = Store::open_in_memory().unwrap();
    let first = session(&store, None);
    let shortened = session(&store, Some(&first));
    let agent = session(&store, Some(&first));
    let other = session(&store, None);
    for id in [&first, &shortened, &agent, &other] {
        let used = answer("terra", "deacon", Some(1));
        store.record_usage(id, &used).unwrap();
    }
    let calls = |id: &SessionId| {
        let sum = store.usage(UsageOf::Chat(id.as_str()), UsageBy::Model);
        sum.unwrap()[0].calls
    };
    assert_eq!((calls(&shortened), calls(&other)), (3, 1));
    let tokens = store.chat_tokens(shortened.as_str()).unwrap();
    assert_eq!(tokens, (3_000, 150));

    store.rename_session(&other, Some("Trip to Rome")).unwrap();
    let all = |kind: &str| (kind.to_owned(), 4, 4_000, 200);
    assert_eq!(store.usage_ever(false).unwrap(), [all("deacon")]);
    assert_eq!(store.usage_ever(true).unwrap(), [all("")]);
    let titled = ("Trip to Rome".to_owned(), 1, 1_000, 50);
    assert_eq!(store.biggest_chats().unwrap(), [titled]);
}

/// A provider that counts oddly can't make the new part negative.
#[test]
fn no_more_comes_from_the_cache_than_was_read() {
    let store = Store::open_in_memory().unwrap();
    let odd = Used {
        input: 10,
        cached: 50,
        ..Used::default()
    };
    store.record_unscoped_usage(&odd).unwrap();
    let today = store.usage(UsageOf::Days(1), UsageBy::Day).unwrap();
    assert_eq!(today[0].cached, 10);
}

#[test]
fn a_day_is_used_up_by_what_everything_in_it_cost() {
    let store = Store::open_in_memory().unwrap();
    let chat = session(&store, None);
    let half = answer("terra", "deacon", Some(500_000_000));
    store.record_usage(&chat, &half).unwrap();
    let old = "INSERT INTO usage_days VALUES
        (date('now', 'localtime', '-1 days'), '', 'terra', 'code', 1, 9, 0, 9, 1, 9000000000)";
    store.with_write(|tx| tx.execute(old, [])).unwrap();
    assert_eq!(store.day_used_up().unwrap(), None, "no limit");

    store.limit_the_day(Some(1.0));
    assert_eq!(store.day_used_up().unwrap(), None, "yesterday is over");
    store.record_unscoped_usage(&half).unwrap();
    assert_eq!(store.day_used_up().unwrap(), Some((1.0, 1.0)));
    store.limit_the_day(None);
    assert_eq!(store.day_used_up().unwrap(), None);
}
