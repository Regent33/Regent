//! Owner-entered MCP bearer credentials and Trello's two scoped variables.
//! Never inherit arbitrary environment variables or accept environment names over IPC.
use super::{LOGIN, Server, Vault};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Secret {
    pub(super) token: String,
    api_key: Option<String>,
}

pub(super) fn target(name: &str, s: &Server) -> Result<String, String> {
    if let Some(url) = &s.url {
        return Ok(url.clone());
    }
    if name == "trello" && s.command.is_some() {
        return serde_json::to_string(&(&s.command, &s.args)).map_err(|_| LOGIN.into());
    }
    Err("This adapter does not support saved credentials.".into())
}

fn valid(value: &str) -> bool {
    !value.is_empty() && value.len() <= 16384 && value.bytes().all(|c| c.is_ascii_graphic())
}

pub async fn save_secret(
    home: &Path,
    name: &str,
    s: &Server,
    secret: Secret,
) -> Result<String, String> {
    s.validate(name)?;
    let binding = target(name, s)?;
    if !valid(&secret.token)
        || secret.api_key.as_deref().is_some_and(|v| !valid(v))
        || secret.api_key.is_some() != s.command.is_some()
    {
        return Err("Enter valid connector credentials without spaces.".into());
    }
    let id = Uuid::new_v4().to_string();
    let vault = Vault::open(home, name, &binding, &id).await?;
    vault.save(&serde_json::to_vec(&secret).map_err(|_| LOGIN)?)?;
    Ok(id)
}

pub(in crate::infra::connectors) async fn configure(
    home: &Path,
    name: &str,
    s: &Server,
    cmd: &mut tokio::process::Command,
) -> Result<(), String> {
    let Some(id) = &s.credential else {
        return Ok(());
    };
    if name != "trello" || s.url.is_some() {
        return Err(LOGIN.into());
    }
    let vault = Vault::open(home, name, &target(name, s)?, id).await?;
    let secret: Secret = serde_json::from_slice(&vault.load()?).map_err(|_| LOGIN)?;
    regent_kernel::hide_token(&secret.token);
    cmd.env("TRELLO_API_KEY", secret.api_key.ok_or(LOGIN)?)
        .env("TRELLO_TOKEN", secret.token);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_secrets_require_an_exact_reviewed_command() {
        let mut s = Server {
            command: Some("adapter".into()),
            ..Default::default()
        };
        assert!(target("unknown", &s).is_err());
        let binding = target("trello", &s).unwrap();
        s.args.push("another-script".into());
        assert_ne!(target("trello", &s).unwrap(), binding);
        for invalid in ["", "a b", "a\r\nX: injected"] {
            assert!(!valid(invalid))
        }
    }
    #[tokio::test]
    #[ignore = "requires a native vault and deletes the synthetic credential"]
    async fn bearer_is_bound_to_a_single_endpoint() {
        let temp = tempfile::tempdir().unwrap();
        let mut s = Server {
            url: Some("http://127.0.0.1:8080/mcp".into()),
            ..Default::default()
        };
        let secret = Secret {
            token: "test-example".into(),
            api_key: None,
        };
        s.credential = Some(save_secret(temp.path(), "demo", &s, secret).await.unwrap());
        assert!(!serde_json::to_string(&s).unwrap().contains("test-example"));
        let h = super::super::header(temp.path(), "demo", &s)
            .await
            .unwrap()
            .unwrap();
        assert!(h.is_sensitive());
        assert_eq!(h, "Bearer test-example");
        let mut other = s.clone();
        other.url = Some("https://example.org".into());
        assert!(
            super::super::header(temp.path(), "demo", &other)
                .await
                .is_err()
        );
        super::super::clear(temp.path(), "demo", &s).await.unwrap();
    }
}
