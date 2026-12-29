//! The owner's ChatGPT plan instead of an API key, through OpenAI's own "Sign
//! in with ChatGPT" for open-source apps that run on somebody's own computer.
//! They sign in at OpenAI, in their browser; Regent never sees the password.
//! Why Claude and Google have nothing like it here: ADR-056.

mod pass;
mod saved;
mod sign_in;
mod wire;

use async_trait::async_trait;
use pass::{Pass, works};
use regent_providers::{AccessTokens, ProviderError, SIGN_IN_AGAIN, plan_says};
use saved::{Grant, Keep};
use serde::Serialize;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;
use tokio::task::JoinHandle;
use uuid::Uuid;
use wire::{No, Wire};

const AUTH: &str = "https://auth.openai.com";
const API: &str = "https://api.openai.com";
const FAILED: &str = "The sign-in didn't work. Try again.";
const NOT_CONFIRMED: &str = "You're signed out here, but OpenAI didn't confirm it. To be sure, disconnect Regent in ChatGPT's own settings too.";

pub struct Account {
    me: Weak<Self>,
    wire: Wire,
    keep: Keep,
    /// The token in use, and the sign-in it is of. Held while a new one is
    /// fetched, so that ten requests at once fetch one.
    pass: tokio::sync::Mutex<Option<Pass>>,
    attempt: Mutex<Attempts>,
}

#[derive(Default)]
struct Attempts {
    waiting: Option<JoinHandle<()>>,
    error: Option<String>,
}

/// For Settings and the terminal.
#[derive(Debug, Serialize)]
pub struct Status {
    pub signed_in: bool,
    pub who: Option<String>,
    /// A page is open and they haven't finished there.
    pub waiting: bool,
    /// Why the last attempt failed.
    pub error: Option<String>,
    /// Somebody signed in here before; another account has to be asked for.
    pub known: bool,
}

/// This `REGENT_HOME`'s. One for the whole program: it is where a token that
/// was renewed is found by everybody who needs it.
pub fn account() -> Arc<Account> {
    static ACCOUNT: OnceLock<Arc<Account>> = OnceLock::new();
    Arc::clone(ACCOUNT.get_or_init(|| {
        let home = crate::application::http_serve::regent_home();
        let host = |ours: &str| {
            // A made-up OpenAI to try the App against, never in a release.
            let other = cfg!(debug_assertions).then(|| std::env::var("REGENT_TEST_OPENAI").ok());
            other.flatten().unwrap_or_else(|| ours.to_owned())
        };
        Account::new(Wire::new(&host(AUTH), &host(API)), Keep::System(home))
    }))
}

fn now() -> u64 {
    std::time::SystemTime::UNIX_EPOCH
        .elapsed()
        .map_or(0, |since| since.as_secs())
}

impl Account {
    fn new(wire: Wire, keep: Keep) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            me: Weak::clone(me),
            wire,
            keep,
            pass: tokio::sync::Mutex::default(),
            attempt: Mutex::default(),
        })
    }

    /// Where its models answer.
    #[must_use]
    pub fn api(&self) -> &str {
        &self.wire.api
    }

    /// The page to sign in on. Then it waits for them, and does `signed_in`.
    /// An earlier page that is still open stops counting. What OpenAI calls
    /// Regent belongs to one account, so `another` begins as a newcomer.
    pub async fn sign_in(
        self: &Arc<Self>,
        another: bool,
        signed_in: impl Future<Output = Result<(), String>> + Send + 'static,
    ) -> Result<String, String> {
        let mut open = self.keep.open().await?;
        if open.saved.host_id.is_none() {
            open.saved.host_id = Some(Uuid::new_v4().urn().to_string());
            open.save()?;
        }
        let known = open.saved.client_id.clone().filter(|_| !another);
        let begun = sign_in::Attempt::begin(&self.wire.auth, &open.saved, known).await;
        drop(open);
        let (url, attempt) = begun?;
        let account = Arc::clone(self);
        let waiting = tokio::spawn(async move {
            let done = async {
                attempt.finish(&account).await?;
                signed_in.await
            };
            if let Err(why) = done.await {
                account.attempt.lock().unwrap().error = Some(why);
            }
        });
        let mut attempt = self.attempt.lock().unwrap();
        if let Some(earlier) = attempt.waiting.replace(waiting) {
            earlier.abort();
        }
        attempt.error = None;
        Ok(url)
    }

    pub async fn status(&self) -> Result<Status, String> {
        let saved = self.keep.open().await?.saved;
        let attempt = self.attempt.lock().unwrap();
        Ok(Status {
            signed_in: saved.grant.is_some(),
            known: saved.client_id.is_some(),
            who: saved.who.filter(|_| saved.grant.is_some()),
            waiting: attempt.waiting.as_ref().is_some_and(|w| !w.is_finished()),
            error: attempt.error.clone(),
        })
    }

    /// Forgets the sign-in here, and tells OpenAI. Whether it was signed in.
    pub async fn sign_out(&self) -> Result<bool, String> {
        // A page that is still open doesn't sign them in again.
        if let Some(waiting) = self.attempt.lock().unwrap().waiting.take() {
            waiting.abort();
        }
        let mut pass = self.pass.lock().await;
        let mut open = self.keep.open().await?;
        let (grant, client_id) = (open.saved.grant.take(), open.saved.client_id.clone());
        open.saved.who = None;
        *pass = None;
        open.begin_again()?;
        let Some(grant) = grant else {
            return Ok(false);
        };
        let client_id = client_id.unwrap_or_default();
        let tell = async {
            if self.wire.revoke(&client_id, &grant.refresh).await.is_err() {
                tokio::time::sleep(Duration::from_secs(1)).await;
                self.wire.revoke(&client_id, &grant.refresh).await?;
            }
            Ok::<(), No>(())
        };
        let told = tokio::time::timeout(Duration::from_secs(15), tell).await;
        if !matches!(told, Ok(Ok(()))) {
            tracing::warn!("signed out of ChatGPT here; OpenAI didn't confirm it");
            self.attempt.lock().unwrap().error = Some(NOT_CONFIRMED.into());
        }
        Ok(true)
    }

    /// Unless somebody signed in or out since, also in another program of Regent's.
    fn still<'a>(&self, pass: Option<&'a Pass>) -> Option<&'a Grant> {
        let pass = pass.filter(|pass| pass.of == self.keep.changed())?;
        Some(&pass.grant)
    }

    /// The token in use, or a new one.
    async fn renewed(&self, refused: Option<&str>) -> Result<String, ProviderError> {
        let works = |grant: &Grant| works(grant, refused);
        let mut pass = self.pass.lock().await;
        if let Some(grant) = self.still(pass.as_ref()).filter(|grant| works(grant)) {
            return Ok(grant.access.clone());
        }
        // Another program of Regent's may have renewed it already. A token
        // that bought a new one is worth nothing, so they take turns.
        let mut open = self.keep.open().await.map_err(|why| plan_says(&why))?;
        let signed_out = || plan_says(SIGN_IN_AGAIN);
        let mut grant = open.saved.grant.clone().ok_or_else(signed_out)?;
        // One that couldn't be saved is newer than the saved one, which it cost.
        let ours = self.still(pass.as_ref());
        if let Some(ours) = ours.filter(|ours| ours.until > grant.until) {
            grant = ours.clone();
        }
        if !works(&grant) {
            let client_id = open.saved.client_id.clone().unwrap_or_default();
            match self.wire.renew(&client_id, &grant.refresh).await {
                Ok(new) => grant = new,
                Err(No::Over) => {
                    open.saved.grant = None;
                    let _ = open.save();
                    *pass = None;
                    return Err(signed_out());
                }
                Err(No::Later(why)) => return Err(ProviderError::Network(why)),
            }
            open.saved.grant = Some(grant.clone());
            if let Err(why) = open.save() {
                tracing::error!(
                    why,
                    "a new ChatGPT token couldn't be saved; it works for an hour"
                );
            }
        }
        let token = grant.access.clone();
        let of = self.keep.changed();
        *pass = Some(Pass { grant, of });
        Ok(token)
    }

    /// The models the plan offers; `None` when OpenAI can't be asked now.
    pub async fn models(&self) -> Option<Vec<String>> {
        let token = self.token(None).await.ok()?;
        self.wire.models(&token).await
    }
}

#[async_trait]
impl AccessTokens for Account {
    /// A new one is fetched in a task of its own. OpenAI gives it once, for the
    /// one that is spent by it: a request that is dropped meanwhile (Stop, talking
    /// over him, tools loaded early) took it along, and they were signed out.
    async fn token(&self, refused: Option<&str>) -> Result<String, ProviderError> {
        let pass = self.pass.lock().await;
        let ours = self.still(pass.as_ref());
        if let Some(grant) = ours.filter(|grant| works(grant, refused)) {
            return Ok(grant.access.clone());
        }
        drop(pass);
        let gone = || ProviderError::Network("Regent is closing.".into());
        let me = self.me.upgrade().ok_or_else(gone)?;
        let refused = refused.map(str::to_owned);
        let renewed = tokio::spawn(async move { me.renewed(refused.as_deref()).await });
        renewed.await.unwrap_or_else(|_| Err(gone()))
    }
}

#[cfg(test)]
#[path = "tests/account.rs"]
mod tests;
