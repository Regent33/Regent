//! Interactive MCP authorization. Only the public browser URL and a short-lived
//! ticket cross the RPC boundary. The browser never posts tokens to the app.
pub mod callback;
mod half;
pub mod page;
pub(super) mod secret;
mod words;
pub use secret::save_secret;
#[cfg(test)]
mod tests;
pub mod vault;
use super::{Server, revision};
use reqwest::{Url, header::HeaderValue};
use rmcp::transport::auth::{
    AuthorizationManager, AuthorizationRequest, CredentialStore, InMemoryCredentialStore,
    OAuthState, StoredCredentials,
};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use tokio::{net::TcpListener, sync::oneshot, time::timeout};
use uuid::Uuid;
use vault::Vault;

/// Who Regent is, for a service that registers nobody but reads up on them
/// (ElevenLabs): `oauth/client.json` on `gh-pages`. Moving it ends those sign-ins.
const WHO: &str = "https://regent33.github.io/Regent/oauth/client.json";

const LOGIN: &str = "Sign-in failed. Check your account and the provider’s MCP setup.";
const EXPIRED: &str = "Sign-in expired. Start again.";
const REGISTER: &str = "Could not start OAuth. Check the server address and supply a registered public OAuth client ID if required.";

struct Pending {
    home: PathBuf,
    revision: String,
    ticket: String,
    result: oneshot::Receiver<Result<StoredCredentials, String>>,
}
static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn endpoint(s: &Server) -> Result<&str, String> {
    s.url
        .as_deref()
        .filter(|v| v.starts_with("https://"))
        .ok_or_else(|| "Sign-in requires an HTTPS endpoint.".into())
}

pub async fn start(
    home: &Path,
    name: &str,
    s: &Server,
    client_id: Option<&str>,
) -> Result<(String, String), String> {
    let manager = AuthorizationManager::new(endpoint(s)?)
        .await
        .map_err(|_| REGISTER)?;
    begin(home, name, s, client_id, manager).await
}
async fn begin(
    home: &Path,
    name: &str,
    s: &Server,
    client_id: Option<&str>,
    mut manager: AuthorizationManager,
) -> Result<(String, String), String> {
    if client_id.is_some_and(|id| {
        id.is_empty()
            || id.len() > 512
            || id.contains(char::is_whitespace)
            || regent_kernel::redact_secrets(id) != id
    }) {
        return Err("Expected a public OAuth client ID.".into());
    }
    let listener = TcpListener::bind("127.0.0.1:0").await.map_err(|_| LOGIN)?;
    let port = listener.local_addr().map_err(|_| LOGIN)?.port();
    let back_to = |host: &'static str| {
        let request = AuthorizationRequest::new(format!("http://{host}:{port}/callback"))
            .with_client_name("Regent")
            .with_initial_scope_selection();
        (host, request)
    };
    let (ip, usual) = back_to("127.0.0.1");
    let ways = match client_id {
        Some(id) => vec![(ip, usual.with_preregistered_client(id))],
        // Calendly and Epidemic Sound register only `localhost`. `WHO` comes last:
        // whether they know it shows only in the browser.
        None => vec![
            (ip, usual.clone()),
            back_to("localhost"),
            (ip, usual.with_client_metadata_url(WHO)),
        ],
    };
    let store = InMemoryCredentialStore::new();
    manager.set_credential_store(store.clone());
    let mut state = OAuthState::Unauthorized(manager);
    let mut taken = None;
    for (host, request) in ways {
        let begun = timeout(Duration::from_secs(18), state.start_authorization(request));
        if begun.await.map_err(|_| REGISTER)?.is_ok() {
            taken = Some(format!("{host}:{port}"));
            break;
        }
    }
    let host = taken.ok_or(REGISTER)?;
    let url = state.get_authorization_url().await.map_err(|_| LOGIN)?;
    let parsed = Url::parse(&url).map_err(|_| LOGIN)?;
    if parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.fragment().is_some()
    {
        return Err(LOGIN.into());
    }
    let csrf = parsed
        .query_pairs()
        .find(|(k, _)| k == "state")
        .map(|(_, s)| s.into_owned())
        .ok_or(LOGIN)?;
    let ticket = Uuid::new_v4().to_string();
    let (mut tx, result) = oneshot::channel();
    *PENDING.lock().map_err(|_| LOGIN)? = Some(Pending {
        home: home.into(),
        revision: revision(name, s),
        ticket: ticket.clone(),
        result,
    });
    let (key, service) = (ticket.clone(), name.to_owned());
    tokio::spawn(async move {
        let sign_in = async {
            let (callback, browser) = callback::listen(listener, host, csrf).await?;
            let signed_in = async {
                state
                    .handle_callback_url(&callback)
                    .await
                    .map_err(|_| LOGIN)?;
                // handle_callback_url already transitions the session to Authorized.
                store
                    .load()
                    .await
                    .map_err(|_| LOGIN)?
                    .filter(|v| v.token_response.is_some())
                    .ok_or_else(|| LOGIN.to_owned())
            };
            let signed_in = signed_in.await;
            browser
                .show(match signed_in {
                    Ok(_) => page::Outcome::Service(&service),
                    Err(_) => page::Outcome::Failed,
                })
                .await;
            signed_in
        };
        tokio::select! {
            _=tx.closed()=>return,
            result=timeout(Duration::from_secs(150),sign_in)=>{let _=tx.send(result.unwrap_or_else(|_|Err(EXPIRED.into())));}
        }
        tokio::time::sleep(Duration::from_secs(25)).await;
        if let Ok(mut guard) = PENDING.lock()
            && guard.as_ref().is_some_and(|p| p.ticket == key)
        {
            *guard = None
        }
    });
    Ok((url, ticket))
}

pub async fn finish(
    home: &Path,
    name: &str,
    s: &Server,
    ticket: &str,
) -> Result<Option<String>, String> {
    let grant = {
        let mut guard = PENDING.lock().map_err(|_| LOGIN)?;
        let pending = guard
            .as_mut()
            .filter(|p| p.home == home && p.revision == revision(name, s) && p.ticket == ticket)
            .ok_or(EXPIRED)?;
        let result = match pending.result.try_recv() {
            Ok(v) => v,
            Err(oneshot::error::TryRecvError::Empty) => return Ok(None),
            Err(_) => Err(EXPIRED.into()),
        };
        *guard = None;
        result?
    };
    let slot = Uuid::new_v4().to_string();
    let vault = Vault::open(home, name, endpoint(s)?, &slot).await?;
    vault.save(&serde_json::to_vec(&grant).map_err(|_| LOGIN)?)?;
    Ok(Some(slot))
}

pub async fn clear(home: &Path, name: &str, s: &Server) -> Result<(), String> {
    if let Some(id) = &s.credential {
        Vault::open(home, name, &secret::target(name, s)?, id)
            .await?
            .clear()?;
    }
    Ok(())
}

pub(super) async fn header(
    home: &Path,
    name: &str,
    s: &Server,
) -> Result<Option<HeaderValue>, String> {
    let Some(id) = &s.credential else {
        return Ok(None);
    };
    let vault = Vault::open(home, name, &secret::target(name, s)?, id).await?;
    let data = vault.load()?;
    if let Ok(secret) = serde_json::from_slice::<secret::Secret>(&data) {
        return bearer(&secret.token);
    }
    let url = endpoint(s)?;
    let manager = AuthorizationManager::new(url).await.map_err(|_| LOGIN)?;
    restore(vault, manager).await
}

async fn restore(
    vault: Vault,
    mut manager: AuthorizationManager,
) -> Result<Option<HeaderValue>, String> {
    let data = vault.load()?;
    let store = InMemoryCredentialStore::new();
    store
        .save(serde_json::from_slice(&data).map_err(|_| LOGIN)?)
        .await
        .map_err(|_| LOGIN)?;

    manager.set_credential_store(store.clone());
    if !manager.initialize_from_store().await.map_err(|_| LOGIN)? {
        return Err(LOGIN.into());
    }
    let token = manager.get_access_token().await.map_err(|_| LOGIN)?;
    let after = store.load().await.map_err(|_| LOGIN)?.ok_or(LOGIN)?;
    let bytes = serde_json::to_vec(&after).map_err(|_| LOGIN)?;
    if bytes != data {
        vault.save(&bytes)?
    }
    bearer(&token)
}
fn bearer(token: &str) -> Result<Option<HeaderValue>, String> {
    regent_kernel::hide_token(token);
    let mut header = HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| LOGIN)?;
    header.set_sensitive(true);
    Ok(Some(header))
}
