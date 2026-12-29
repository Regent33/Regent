use super::*;
use crate::domain::auth::AuthSnapshot;

fn owner_only() -> AuthPolicy {
    AuthPolicy::new(AuthSnapshot {
        allowlist: ["slack:owner".to_owned()].into(),
        ..AuthSnapshot::default()
    })
}

#[test]
fn a_stranger_learns_who_they_are_and_can_only_send_a_code() {
    let (auth, rate) = (owner_only(), RateLimiter::per_minute(0));
    assert_eq!(admit(&auth, &rate, "slack:owner", "hi"), Ok(Role::Operator));
    let refused = admit(&auth, &rate, "slack:bob", "hi").unwrap_err().unwrap();
    assert!(refused.contains("Not authorized"), "{refused}");
    assert!(refused.contains("slack:bob"), "{refused}");

    let code = auth.create_pairing_code(Role::Guest);
    let paired = admit(&auth, &rate, "slack:bob", &code)
        .unwrap_err()
        .unwrap();
    assert!(paired.contains("Paired"), "{paired}");
    assert_eq!(admit(&auth, &rate, "slack:bob", "hi"), Ok(Role::Guest));
}

#[test]
fn too_many_messages_are_answered_only_for_people_we_know() {
    let (auth, rate) = (owner_only(), RateLimiter::per_minute(1));
    for user in ["slack:owner", "slack:bob"] {
        let _ = admit(&auth, &rate, user, "hi");
    }
    let known = admit(&auth, &rate, "slack:owner", "hi").unwrap_err();
    assert!(known.is_some_and(|reply| reply.contains("too fast")));
    assert_eq!(admit(&auth, &rate, "slack:bob", "hi"), Err(None));
}

/// The owner is a guest in WeChat until its message key is saved. Making them an
/// operator again would change nothing, so they read what does.
#[test]
fn in_wechat_the_refusal_names_the_missing_key() {
    let told = |who| operators_only(who).contains("WECHAT_ENCODING_AES_KEY");
    assert!(told("wechat:me") && !told("slack:me"));
}

/// Every text back costs money, and somebody can have thousands of numbers.
#[test]
fn all_strangers_together_get_a_few_answers_and_a_code_still_works() {
    let (auth, rate) = (owner_only(), RateLimiter::per_minute(30));
    let answers = |app: &str| {
        let asks = |n| admit(&auth, &rate, &format!("{app}:+1900{n}"), "hi");
        (0..120).filter(|n| asks(*n) != Err(None)).count()
    };
    assert_eq!(answers("twilio_sms"), 10);
    assert_eq!(answers("whatsapp"), 10, "each app has its own");
    let code = auth.create_pairing_code(Role::Guest);
    let paired = admit(&auth, &rate, "twilio_sms:+1777", &code);
    assert!(
        paired
            .unwrap_err()
            .is_some_and(|said| said.contains("Paired"))
    );
    assert_eq!(admit(&auth, &rate, "slack:owner", "hi"), Ok(Role::Operator));
}

#[test]
fn a_turn_never_ends_in_silence() {
    let said = |outcome: Result<&str, &str>| turn_reply(outcome.map(str::to_owned));
    assert_eq!(said(Ok("done")), "done");
    assert_eq!(said(Ok(" \n")), NO_WORDS);
    assert!(said(Err("out of credit")).contains("out of credit"));
    assert_eq!(said(Err("core: interrupted")), "Stopped.");
    assert!(said(Err("the stream was interrupted")).contains("failed"));
}
