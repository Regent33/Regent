//! A sign-out ends it everywhere: in the App, the chat apps, and on a page that
//! was left open.

use super::*;

/// Another program of Regent's, on the same saved sign-in.
fn beside(account: &Account) -> Arc<Account> {
    let Keep::Memory(kept, changed) = &account.keep else {
        unreachable!()
    };
    let keep = Keep::Memory(Arc::clone(kept), Arc::clone(changed));
    Account::new(Wire::new(&account.wire.auth, &account.wire.api), keep)
}

/// The chat apps run beside the App and went on using the plan for up to an
/// hour after a sign-out there, or the account before (attacked 2026-12-28).
#[tokio::test]
async fn a_sign_out_holds_in_every_program_at_once() {
    let ai = OpenAi::default();
    let app = account_at(ai.clone(), signed_in(now() + 600)).await;
    let gateway = beside(&app);
    assert_eq!(gateway.token(None).await.unwrap(), "access-0");
    assert!(app.sign_out().await.unwrap());
    let over = gateway.token(None).await.unwrap_err();
    assert!(over.to_string().contains("signed out"), "{over}");

    visit(&app, &ai, "code=the-code").await;
    let new = app.token(None).await.unwrap();
    assert_eq!(gateway.token(None).await.unwrap(), new);
    visit(&app, &ai, "code=the-code").await;
    let newer = app.token(None).await.unwrap();
    assert_ne!(newer, new);
    assert_eq!(gateway.token(None).await.unwrap(), newer);
}

#[tokio::test]
async fn a_page_left_open_does_not_sign_in_after_a_sign_out() {
    let ai = OpenAi::default();
    let account = account_at(ai.clone(), signed_in(now() + 600)).await;
    let url = account.sign_in(false, async { Ok(()) }).await.unwrap();
    let page = fields(url.split_once('?').unwrap().1);
    *ai.page.lock().unwrap() = page.clone();
    account.sign_out().await.unwrap();
    let back = format!(
        "{}?state={}&code=the-code",
        page["redirect_uri"], page["state"]
    );
    assert!(reqwest::get(back).await.is_err(), "nobody listens any more");
    let status = account.status().await.unwrap();
    assert!(!status.signed_in && !status.waiting, "{status:?}");
}
