//! One attempt to sign in: the page to open, and what comes back from it.
//! <https://developers.openai.com/siwc/token-sharing-open-source/sign-in>

use super::saved::Saved;
use super::wire::{Code, RESOURCE, USE_PLAN};
use super::{Account, FAILED};
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use regent_tools::infra::connectors::auth::{callback, page::Outcome};
use reqwest::Url;
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::net::TcpListener;
use uuid::Uuid;

/// Stands for an app OpenAI hasn't met. It gives a name of its own back.
const NEWCOMER: &str = "dynamic_agent_client";
const PATIENCE: Duration = Duration::from_secs(600);

pub(super) struct Attempt {
    listener: TcpListener,
    host: String,
    state: String,
    nonce: String,
    verifier: String,
    known: Option<String>,
}

fn random() -> String {
    Uuid::new_v4().simple().to_string()
}

impl Attempt {
    /// The page to open, and the attempt that waits for it.
    pub(super) async fn begin(
        auth: &str,
        saved: &Saved,
        known: Option<String>,
    ) -> Result<(String, Self), String> {
        let listener = TcpListener::bind("127.0.0.1:0").await.map_err(failed)?;
        let host = listener.local_addr().map_err(failed)?.to_string();
        let attempt = Self {
            listener,
            host,
            state: random(),
            nonce: random(),
            verifier: random() + &random(),
            known,
        };
        let proof = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(&attempt.verifier));
        let mut url = Url::parse(&format!("{auth}/api/accounts/authorize")).map_err(failed)?;
        let host_id = saved.host_id.as_deref().unwrap_or_default();
        let scope = format!("openid profile email offline_access resource.invoke {USE_PLAN}");
        url.query_pairs_mut()
            .append_pair("client_id", attempt.known.as_deref().unwrap_or(NEWCOMER))
            .append_pair("ext_agent_host_id", host_id)
            .append_pair("response_type", "code")
            .append_pair("redirect_uri", &attempt.redirect())
            .append_pair("scope", &scope)
            .append_pair("resource", RESOURCE)
            .append_pair("state", &attempt.state)
            .append_pair("nonce", &attempt.nonce)
            .append_pair("code_challenge_method", "S256")
            .append_pair("code_challenge", &proof);
        if attempt.known.is_none() {
            url.query_pairs_mut()
                .append_pair("agent_name_hint", "Regent");
        }
        Ok((url.into(), attempt))
    }

    fn redirect(&self) -> String {
        format!("http://{}/callback", self.host)
    }

    /// Waits until they have signed in, and keeps what that gave.
    pub(super) async fn finish(self, account: &Account) -> Result<(), String> {
        let redirect = self.redirect();
        let heard = callback::listen(self.listener, self.host, self.state);
        let page = tokio::time::timeout(PATIENCE, heard);
        let (page, browser) = page
            .await
            .map_err(|_| "Nobody signed in. Start again when you're ready.")??;
        let proof = Proof {
            known: self.known,
            verifier: self.verifier,
            nonce: self.nonce,
            redirect,
        };
        let done = proof.redeem(account, &page).await;
        // Only now: the page says how it went.
        browser
            .show(match done {
                Ok(()) => Outcome::Plan,
                Err(_) => Outcome::Failed,
            })
            .await;
        done
    }
}

/// What shows that the answer belongs to this attempt.
struct Proof {
    known: Option<String>,
    verifier: String,
    nonce: String,
    redirect: String,
}

impl Proof {
    /// Trades what the browser brought for a grant, and keeps it.
    async fn redeem(self, account: &Account, page: &str) -> Result<(), String> {
        let page = Url::parse(page).map_err(failed)?;
        let field = |name: &str| {
            let mut fields = page.query_pairs();
            fields.find(|(k, _)| k == name).map(|(_, v)| v.into_owned())
        };
        if let Some(why) = field("error") {
            return Err(match why.as_str() {
                "access_denied" => "You didn't let Regent use your plan.".into(),
                _ => FAILED.into(),
            });
        }
        // Once OpenAI has given Regent a name, no other is accepted.
        let client_id = match (self.known, field("client_id")) {
            (Some(known), given) if given.as_ref().is_none_or(|id| *id == known) => known,
            (None, Some(given)) if !given.is_empty() && given != NEWCOMER => given,
            _ => return Err(FAILED.into()),
        };
        let code = Code {
            client_id: &client_id,
            code: &field("code").ok_or(FAILED)?,
            verifier: &self.verifier,
            redirect: &self.redirect,
            nonce: &self.nonce,
        };
        let (grant, who) = account.wire.redeem(&code).await?;
        let mut pass = account.pass.lock().await;
        let mut open = account.keep.open().await?;
        open.saved.client_id = Some(client_id);
        open.saved.who = who;
        open.saved.grant = Some(grant);
        *pass = None;
        open.begin_again()?;
        Ok(())
    }
}

fn failed(_: impl std::fmt::Display) -> String {
    FAILED.to_owned()
}
