//! What is asked of OpenAI for a sign-in: tokens for a code, new ones for old,
//! an end to them, and which models the plan has.
//! <https://developers.openai.com/siwc/token-sharing-open-source/token-reference>

use super::saved::Grant;
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use reqwest::{Client, Response};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

/// Who signs the ID tokens.
const ISSUER: &str = "https://auth.openai.com";
/// What a token is for.
pub(super) const RESOURCE: &str = "https://api.openai.com/v1";
/// Without this one a token can't be used for models.
pub(super) const USE_PLAN: &str = "chatgpt.tokens.use.direct";

pub(super) struct Wire {
    pub auth: String,
    pub api: String,
    client: Client,
}

#[derive(Debug, PartialEq)]
pub(super) enum No {
    /// The sign-in is over: only a new one helps.
    Over,
    /// It may work the next time.
    Later(String),
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    /// Not every answer brings a new one; then the old one stays good.
    #[serde(default)]
    refresh_token: String,
    expires_in: u64,
    #[serde(default)]
    id_token: String,
    #[serde(default)]
    scope: String,
}

#[derive(Deserialize)]
struct Claims {
    nonce: Option<String>,
    email: Option<String>,
}

/// What came back from the browser, and what it has to fit.
pub(super) struct Code<'a> {
    pub client_id: &'a str,
    pub code: &'a str,
    pub verifier: &'a str,
    pub redirect: &'a str,
    pub nonce: &'a str,
}

/// What OpenAI says when a sign-in is over.
/// <https://developers.openai.com/siwc/token-sharing-open-source/errors-and-recovery>
const OVER: [&str; 6] = [
    "invalid_grant",
    "invalid_refresh_token",
    "token_expired",
    "refresh_token_expired",
    "refresh_token_invalidated",
    "refresh_token_reused",
];

impl Wire {
    pub(super) fn new(auth: &str, api: &str) -> Self {
        // A token is sent to nobody but the address that was asked.
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .build();
        Self {
            auth: auth.to_owned(),
            api: api.to_owned(),
            client: client.unwrap_or_default(),
        }
    }

    async fn form(&self, path: &str, fields: &[(&str, &str)]) -> Result<Response, No> {
        let url = format!("{}/api/accounts/oauth/{path}", self.auth);
        let sent = self.client.post(url).form(fields).send().await;
        let response = sent.map_err(|_| No::Later("Can't reach OpenAI right now.".into()))?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        // Anything else (a company's proxy, a rush, a rule) isn't the end of it.
        let body: Value = response.json().await.unwrap_or_default();
        let code = [&body["error"], &body["error"]["code"], &body["code"]];
        let code = code.iter().find_map(|code| code.as_str());
        if code.is_some_and(|code| OVER.contains(&code)) {
            tracing::warn!(%status, path, code, "a ChatGPT sign-in is over");
            return Err(No::Over);
        }
        if status.is_client_error() {
            tracing::warn!(%status, path, code, "OpenAI turned down a ChatGPT sign-in");
            return Err(No::Later(format!(
                "OpenAI turned that down for now ({status}). Try again in a minute."
            )));
        }
        Err(No::Later(format!(
            "OpenAI has a problem of its own ({status})."
        )))
    }

    async fn tokens(&self, fields: &[(&str, &str)]) -> Result<(Tokens, Grant), No> {
        let asked = super::now();
        let response = self.form("token", fields).await?;
        let unclear = |_| No::Later("OpenAI's answer wasn't clear. Try again.".into());
        let tokens: Tokens = response.json().await.map_err(unclear)?;
        let grant = Grant {
            access: tokens.access_token.clone(),
            refresh: tokens.refresh_token.clone(),
            until: asked + tokens.expires_in,
        };
        Ok((tokens, grant))
    }

    /// The grant for a code, and the account's email.
    pub(super) async fn redeem(&self, code: &Code<'_>) -> Result<(Grant, Option<String>), String> {
        let fields = [
            ("grant_type", "authorization_code"),
            ("client_id", code.client_id),
            ("code", code.code),
            ("code_verifier", code.verifier),
            ("redirect_uri", code.redirect),
            ("resource", RESOURCE),
        ];
        let (tokens, grant) = self.tokens(&fields).await.map_err(|no| match no {
            No::Over => "OpenAI turned the sign-in down. Try again.".to_owned(),
            No::Later(why) => why,
        })?;
        if !tokens.scope.split(' ').any(|scope| scope == USE_PLAN) {
            return Err("You signed in, but Regent wasn't allowed to use your plan. Sign in again and leave that switched on.".into());
        }
        let who = self.who(&tokens.id_token, code).await;
        who.map(|who| (grant, who))
            .ok_or_else(|| "The sign-in didn't come from OpenAI. Try again.".into())
    }

    /// Checks that the sign-in is OpenAI's, for Regent, and for this attempt.
    async fn who(&self, id_token: &str, code: &Code<'_>) -> Option<Option<String>> {
        let url = format!("{}/.well-known/jwks.json", self.auth);
        let keys: JwkSet = self.client.get(url).send().await.ok()?.json().await.ok()?;
        let key = keys.find(&decode_header(id_token).ok()?.kid?)?;
        let mut rules = Validation::new(Algorithm::RS256);
        rules.set_issuer(&[ISSUER]);
        rules.set_audience(&[code.client_id]);
        rules.set_required_spec_claims(&["exp", "iss", "aud"]);
        let key = DecodingKey::from_jwk(key).ok()?;
        let claims = decode::<Claims>(id_token, &key, &rules).ok()?.claims;
        (claims.nonce.as_deref() == Some(code.nonce)).then_some(claims.email)
    }

    pub(super) async fn renew(&self, client_id: &str, refresh: &str) -> Result<Grant, No> {
        let fields = [
            ("grant_type", "refresh_token"),
            ("client_id", client_id),
            ("refresh_token", refresh),
            ("resource", RESOURCE),
        ];
        let mut grant = self.tokens(&fields).await?.1;
        if grant.refresh.is_empty() {
            grant.refresh = refresh.to_owned();
        }
        Ok(grant)
    }

    pub(super) async fn revoke(&self, client_id: &str, refresh: &str) -> Result<(), No> {
        let hint = ("token_type_hint", "refresh_token");
        let fields = [("token", refresh), hint, ("client_id", client_id)];
        self.form("revoke", &fields).await.map(drop)
    }

    /// The models this plan offers, the way OpenAI orders them.
    pub(super) async fn models(&self, token: &str) -> Option<Vec<String>> {
        let url = format!("{}/v1/models", self.api);
        let response = self.client.get(url).bearer_auth(token).send().await.ok()?;
        let body: Value = response.error_for_status().ok()?.json().await.ok()?;
        let offered = body["models"].as_array()?.iter();
        let offered = offered.filter(|model| model["visibility"] == "list");
        let names = offered.filter_map(|model| model["slug"].as_str().map(str::to_owned));
        Some(names.collect())
    }
}
