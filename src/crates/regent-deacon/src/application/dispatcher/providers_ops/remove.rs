//! `providers.remove {name}`: takes a provider out of config.yaml. The App
//! offers it for a server on this computer that was added and is not wanted.

use crate::application::dispatcher::Dispatcher;
use crate::domain::config::DeaconConfig;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use crate::infra::config_offline::unset_config_path;
use serde_json::{Value, json};

impl Dispatcher {
    pub(in crate::application::dispatcher) fn providers_remove(&self, req: RpcRequest) {
        let name = req.params.get("name").and_then(Value::as_str).unwrap_or("");
        let config = self.config_snapshot().unwrap_or_default();
        let done = still_used(&config, name).and_then(|()| {
            let home = self.config_home().ok_or("REGENT_HOME is not set")?;
            unset_config_path(&home, &format!("providers.{name}"))
        });
        match done {
            Ok(removed) => {
                self.follow_config_file();
                self.send(ok_response(req.id, json!({ "removed": removed })));
            }
            Err(why) => self.send(err_response(req.id, -32602, why)),
        }
    }
}

/// Refused while a model that was picked runs there: that would stop working.
/// An agent's own model isn't one: without it he works on the main model.
pub(super) fn still_used(config: &DeaconConfig, name: &str) -> Result<(), String> {
    if !config.providers.contains_key(name) || name.contains('.') {
        return Err(format!("there is no provider named '{name}'"));
    }
    let picked = &config.agents_defaults;
    if picked.primary.as_ref().is_some_and(|m| m.provider == name) {
        return Err("Your main model runs there. Pick another main model first.".into());
    }
    if picked.fallbacks.iter().any(|m| m.provider == name) {
        return Err("A stand-in model runs there. Take it out of your stand-ins first.".into());
    }
    let there = |model: &str| {
        model
            .split_once('/')
            .is_some_and(|(provider, _)| provider == name)
    };
    let (vision, call) = (&config.speech.vision, &config.speech.call);
    let place = if there(&call.fast_model) {
        "Your model for calls runs there. Pick another one in Settings, Voice first."
    } else if vision.provider == name || vision.point_provider == name {
        "The model that looks at pictures runs there. Pick another one in Settings, Model first."
    } else if config.gateway.own_model().is_some_and(there) {
        "Messaging runs on a model there. Pick another one on the Messaging page first."
    } else {
        return Ok(());
    };
    Err(place.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_provider_in_use_stays() {
        let config: DeaconConfig = serde_yaml::from_str(
            "_config_version: 1\nproviders:\n  a: {kind: ollama}\n  b: {kind: ollama}\n  c: {kind: ollama}\nagents_defaults:\n  primary: {provider: a, model: m}\n  fallbacks: [{provider: b, model: m}]\n",
        )
        .unwrap();
        assert!(still_used(&config, "a").unwrap_err().contains("main model"));
        assert!(still_used(&config, "b").unwrap_err().contains("stand-in"));
        assert!(
            still_used(&config, "nope")
                .unwrap_err()
                .contains("no provider")
        );
        assert_eq!(still_used(&config, "c"), Ok(()));
    }

    #[test]
    fn one_that_only_calls_or_pictures_run_on_stays_too() {
        let used = |more: &str| {
            let text = format!("_config_version: 1\nproviders:\n  a: {{kind: ollama}}\n{more}\n");
            still_used(&serde_yaml::from_str(&text).unwrap(), "a")
        };
        for (more, word) in [
            ("speech: {call: {fast_model: a/m}}", "calls"),
            ("speech: {vision: {provider: a, model: m}}", "pictures"),
            ("speech: {vision: {point_provider: a}}", "pictures"),
            ("gateway: {model: a/m}", "Messaging"),
        ] {
            assert!(used(more).unwrap_err().contains(word), "{more}");
        }
        assert_eq!(used("speech: {call: {fast_model: ab/m}}"), Ok(()));
    }
}
