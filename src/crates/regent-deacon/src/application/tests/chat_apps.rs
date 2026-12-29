//! The words for trouble; the apps themselves are in `tests/gateway_live` and
//! `tests/platforms`.

use super::*;

#[test]
fn trouble_is_named_by_what_the_owner_can_do_about_it() {
    let code = |error: GatewayError| trouble_of("telegram", &error).code;
    let lost = |why: &str| GatewayError::Transport(why.to_owned());
    assert_eq!(
        code(GatewayError::Refused("Unauthorized (401)".into())),
        "refused"
    );
    assert_eq!(code(lost("Conflict: other getUpdates (409)")), "busy");
    assert_eq!(code(lost("error sending request")), "offline");
}

#[test]
fn trouble_with_one_app_ends_when_that_app_is_back() {
    let home = tempfile::tempdir().unwrap();
    let claim = Arc::new(Claim::take(home.path()).unwrap().unwrap());
    let (telegram, discord) = (watch(&claim, "telegram"), watch(&claim, "discord"));
    let now = || {
        crate::infra::gateway_process::status(home.path())
            .report
            .trouble
    };
    telegram(Some(&GatewayError::Transport("gone".into())));
    assert_eq!(now().unwrap().app.as_deref(), Some("telegram"));
    discord(None);
    assert!(
        now().is_some(),
        "Discord being fine says nothing about Telegram"
    );
    telegram(None);
    assert_eq!(now(), None);
}
