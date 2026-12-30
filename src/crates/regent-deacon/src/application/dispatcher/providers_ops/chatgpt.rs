//! `chatgpt.*`: the owner's ChatGPT plan as a provider. Signing in adds it to
//! config.yaml with the models the plan has; signing out takes it away again.

use super::Dispatcher;
use super::remove::still_used;
use crate::application::dispatcher::config_write::set_config_with;
use crate::domain::admin_policy::Caller;
use crate::domain::config::{DeaconConfig, ProviderKind};
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use crate::infra::chatgpt::{Account, account};
use crate::infra::config_offline::unset_config_path;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

impl Dispatcher {
    /// Detached: OpenAI is asked, and the read loop must not wait for that.
    pub(super) fn chatgpt(&self, req: RpcRequest) {
        let (out_tx, home) = (self.out_tx.clone(), self.config_home());
        let config = self.config_snapshot().unwrap_or_default();
        tokio::spawn(async move {
            let done = match home {
                Some(home) => {
                    let another = req.params["another"] == true;
                    answer(&req.method, another, account(), home, config).await
                }
                None => Err("REGENT_HOME is not set".to_owned()),
            };
            let response = match done {
                Ok(value) => ok_response(req.id, value),
                Err(why) => err_response(req.id, -32000, why),
            };
            if let Ok(line) = serde_json::to_string(&response) {
                out_tx.send(line).ok();
            }
        });
    }
}

async fn answer(
    method: &str,
    another: bool,
    account: Arc<Account>,
    home: PathBuf,
    config: DeaconConfig,
) -> Result<Value, String> {
    match method {
        "chatgpt.sign_in" => {
            let signed_in = Arc::clone(&account);
            let offer = async move { offer_models(&signed_in, &home).await };
            let url = account.sign_in(another, offer).await?;
            return Ok(json!({ "url": url }));
        }
        "chatgpt.sign_out" => {
            account.sign_out().await?;
            // While something still runs on it, it stays, and says what to do.
            if let Some(name) = entry(&config)
                && still_used(&config, name).is_ok()
            {
                unset_config_path(&home, &format!("providers.{name}"))?;
            }
        }
        _ => {}
    }
    let status = account.status().await?;
    // OpenAI adds models and takes them away: look again, for the next time.
    if status.signed_in && !status.waiting {
        tokio::spawn(async move {
            if let Err(why) = offer_models(&account, &home).await {
                tracing::warn!(why, "the ChatGPT plan's models couldn't be listed");
            }
        });
    }
    Ok(json!(status))
}

/// The plan's name in the config. One added by hand may have another.
fn entry(config: &DeaconConfig) -> Option<&str> {
    let mut plans = config.providers.iter();
    let plan = plans.find(|(_, spec)| spec.kind == ProviderKind::ChatGpt);
    plan.map(|(name, _)| name.as_str())
}

/// Puts the models of the plan where every list of models is made from.
async fn offer_models(account: &Account, home: &Path) -> Result<(), String> {
    let models = account.models().await.filter(|models| !models.is_empty());
    let models = models.ok_or(
        "You're signed in, but OpenAI didn't say which models you have. Try again in a minute.",
    )?;
    // Signed out while OpenAI was asked: it is not put back.
    if !account.status().await?.signed_in {
        return Ok(());
    }
    let written = set_config_with(home, Caller::Owner, |config| {
        Ok(config.map_or_else(Vec::new, |config| edit(config, &models)))
    });
    match written {
        Err(why) if why == NOTHING_TO_SET => Ok(()),
        written => written.map(drop),
    }
}

/// What `set_config_with` says when there is nothing to change.
const NOTHING_TO_SET: &str = "no keys to set";

fn edit(config: &DeaconConfig, models: &[String]) -> Vec<(String, Value)> {
    let taken = config.providers.contains_key("chatgpt");
    let free = if taken { "chatgpt-plan" } else { "chatgpt" };
    match entry(config) {
        Some(name) if config.providers[name].models == models => Vec::new(),
        Some(name) => vec![(format!("providers.{name}.models"), json!(models))],
        None => vec![(
            format!("providers.{free}"),
            json!({"kind": "chatgpt", "models": models}),
        )],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(providers: &str) -> DeaconConfig {
        serde_yaml::from_str(&format!("_config_version: 1\nproviders: {providers}\n")).unwrap()
    }

    #[test]
    fn a_plan_is_added_once_and_follows_openai() {
        let models = ["gpt-6-luna".to_owned()];
        let added = |providers: &str| edit(&config(providers), &models);
        let new = json!({"kind": "chatgpt", "models": ["gpt-6-luna"]});
        assert_eq!(added("{}"), [("providers.chatgpt".to_owned(), new.clone())]);
        // Somebody's own server has the name already.
        let own = "{chatgpt: {kind: litellm}}";
        assert_eq!(added(own), [("providers.chatgpt-plan".to_owned(), new)]);
        let old = "{chatgpt: {kind: chatgpt, models: [gpt-5]}}";
        let newer = ("providers.chatgpt.models".to_owned(), json!(models));
        assert_eq!(added(old), [newer]);
        assert!(added("{mine: {kind: chatgpt, models: [gpt-6-luna]}}").is_empty());
    }

    #[test]
    fn writing_the_same_models_again_leaves_the_file_alone() {
        let home = tempfile::tempdir().unwrap();
        let nothing = set_config_with(home.path(), Caller::Owner, |_| Ok(Vec::new()));
        assert_eq!(nothing.unwrap_err(), NOTHING_TO_SET);
        assert!(!home.path().join("config.yaml").exists());
    }
}
