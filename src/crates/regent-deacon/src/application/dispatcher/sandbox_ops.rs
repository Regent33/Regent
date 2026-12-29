//! `sandbox.*` (Part H Task 6): what protects each kind of session, and the
//! owner's switches; Settings and `regent sandbox` build on these. Reads are
//! `Trusted` and changes `Owner` (`admin_policy`): the agent can't switch off
//! or widen its own sandbox. A change goes through config.yaml's validated
//! writer, then applies live, as a `config.set` does.

use super::Dispatcher;
use super::config_write::set_config_with;
use crate::domain::config::DeaconConfig;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_sandbox::domain::allowlist::{is_valid_host, normalize_host};
use regent_sandbox::{
    NATIVE_LIMITS, NETWORK_CEILING, NativeStatus, OwnerSetting, SessionTrust, Tier, VmStatus,
};
use regent_tools::SandboxHost;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

/// The latest blocked requests `sandbox.status` lists.
const BLOCKED_SHOWN: usize = 50;

const CHAT_ALWAYS: &str = "Chat-platform sessions always run sandboxed: only your own (local) \
    sessions can be switched.";

type Edits = Vec<(String, Value)>;

impl Dispatcher {
    /// `sandbox.status {}`
    pub(super) async fn sandbox_status(&self, req: RpcRequest) {
        let Some(host) = self.sandbox_or_reply(&req) else {
            return;
        };
        self.send(ok_response(req.id, status(&host).await));
    }

    /// `sandbox.set { enabled?: bool, vm?: bool, kind?: "local" }`: the
    /// owner's sessions on or off, and `vm: false` for the native tier.
    pub(super) async fn sandbox_set(&self, req: RpcRequest) {
        match set_edits(&req.params) {
            Ok(edits) => self.sandbox_write(req, move |_| Ok(edits)).await,
            Err(why) => self.send(err_response(req.id, -32602, why)),
        }
    }

    /// `sandbox.allow { domain }` and `sandbox.deny { domain }`: the proxy's
    /// allowlist (`example.com`, `.example.com` for every name under it).
    pub(super) async fn sandbox_domain(&self, req: RpcRequest, add: bool) {
        let raw = req.params.get("domain").and_then(Value::as_str);
        let entry = match raw.map(domain_entry) {
            Some(Ok(entry)) => entry,
            Some(Err(why)) => return self.send(err_response(req.id, -32602, why)),
            None => return self.send(err_response(req.id, -32602, "missing domain")),
        };
        let plan = move |before: Option<&DeaconConfig>| {
            let list = before.map(|c| c.sandbox.allow_domains.clone());
            let list = edit_list(list.unwrap_or_default(), &entry, add);
            Ok(vec![("sandbox.allow_domains".to_owned(), json!(list))])
        };
        self.sandbox_write(req, plan).await;
    }

    /// `sandbox.unlabel {}`: the "no read from sandboxes" labels off the
    /// denied paths. A sandbox puts them back when it next starts.
    pub(super) async fn sandbox_unlabel(&self, req: RpcRequest) {
        let Some(host) = self.sandbox_or_reply(&req) else {
            return;
        };
        match host.unlabel().await {
            Ok(()) => self.send(ok_response(req.id, status(&host).await)),
            Err(why) => self.send(err_response(req.id, -32000, why)),
        }
    }

    async fn sandbox_write(
        &self,
        req: RpcRequest,
        plan: impl FnOnce(Option<&DeaconConfig>) -> Result<Edits, String>,
    ) {
        let Some(host) = self.sandbox_or_reply(&req) else {
            return;
        };
        let Some(home) = self.config_home() else {
            return self.send(err_response(req.id, -32000, "REGENT_HOME is not set"));
        };
        match set_config_with(&home, self.caller, plan) {
            Ok((_, config)) => {
                self.apply_config(config);
                self.send(ok_response(req.id, status(&host).await));
            }
            Err(why) => self.send(err_response(req.id, -32602, why)),
        }
    }

    pub(super) fn sandbox_or_reply(&self, req: &RpcRequest) -> Option<Arc<SandboxHost>> {
        let host = self.sessions.sandbox_host();
        if host.is_none() {
            let why = "Regent runs without a sandbox (it wasn't set up when he started)";
            self.send(err_response(req.id.clone(), -32000, why));
        }
        host
    }

    /// The followed config.yaml's home, else `$REGENT_HOME`: the same folder
    /// in a running deacon.
    pub(super) fn config_home(&self) -> Option<PathBuf> {
        let followed = self.follow.as_ref().map(|f| f.home().to_path_buf());
        followed.or_else(|| std::env::var_os("REGENT_HOME").map(PathBuf::from))
    }
}

pub(super) async fn status(host: &SandboxHost) -> Value {
    let policy = host.policy();
    let vm = host.vm_status_async().await;
    let owner = policy.owner_setting();
    let kind = |trust| match regent_sandbox::pick(trust, &vm, host.native(), owner) {
        Ok(tier) => json!({ "tier": tier_name(tier), "why": why(&vm, owner, trust, tier) }),
        // Written for a command that was refused; here none was.
        Err(refusal) => {
            let why = (refusal.0).replace("so the command was not run", "so commands are not run");
            json!({ "tier": null, "why": why })
        }
    };
    let blocked: Vec<Value> = (host.blocked().iter().rev().take(BLOCKED_SHOWN))
        .map(|b| {
            let at = b.at.duration_since(UNIX_EPOCH).unwrap_or_default();
            json!({ "host": b.host, "port": b.port, "at_ms": at.as_millis() as u64 })
        })
        .collect();
    let native = match host.native() {
        NativeStatus::Ready => json!({ "ready": true, "hint": null }),
        NativeStatus::Missing(hint) => json!({ "ready": false, "hint": hint }),
    };
    json!({
        "enabled": policy.enabled,
        "vm": policy.vm,
        "local": kind(SessionTrust::Local),
        "chat_platform": kind(SessionTrust::ChatPlatform),
        "native": native,
        "vm_tier": { "ready": vm == VmStatus::Ready, "why": vm_why(&vm) },
        "vm_setup": super::sandbox_vm::details(host),
        "limits": NATIVE_LIMITS.replacen("This command ran in", "Commands run in", 1),
        "network_ceiling": NETWORK_CEILING,
        "allow_domains": policy.allow_domains,
        "blocked": blocked,
        "labels": host.labelled().await,
        // `null`: nothing to decide, the network is held for every command.
        "jobs_run_programs": (!host.holds_the_network())
            .then(regent_tools::infra::terminal::jobs_run_programs),
    })
}

fn tier_name(tier: Tier) -> &'static str {
    match tier {
        Tier::Vm => "vm",
        Tier::Native => "native",
        Tier::Host => "host",
    }
}

fn vm_why(vm: &VmStatus) -> String {
    match vm {
        VmStatus::Ready => "ready".to_owned(),
        VmStatus::NotSetUp => "it isn't set up yet".to_owned(),
        VmStatus::Unavailable(why) => why.clone(),
    }
}

fn why(vm: &VmStatus, owner: OwnerSetting, trust: SessionTrust, tier: Tier) -> String {
    let chose_native = owner == OwnerSetting::PreferNative;
    match tier {
        Tier::Vm => "Commands run in a Linux VM with read-only /work and writable /tmp.".to_owned(),
        Tier::Native if chose_native && trust == SessionTrust::Local => {
            "You chose the native sandbox for your own sessions.".to_owned()
        }
        Tier::Native => format!(
            "The VM sandbox isn't ready ({}), so the native sandbox runs these commands.",
            vm_why(vm)
        ),
        Tier::Host => "You switched the sandbox off for your own sessions: their commands run \
                       without one."
            .to_owned(),
    }
}

/// `sandbox.set`'s params as config edits; unknown keys refused by name.
pub(super) fn set_edits(params: &Value) -> Result<Edits, String> {
    let empty = serde_json::Map::new();
    let params = params.as_object().unwrap_or(&empty);
    if let Some(key) = params
        .keys()
        .find(|k| !["enabled", "vm", "kind"].contains(&k.as_str()))
    {
        return Err(format!(
            "sandbox.set doesn't take '{key}': it takes 'enabled' and 'vm' (true or false)"
        ));
    }
    match params.get("kind").map(|k| k.as_str()) {
        None | Some(Some("local")) => {}
        Some(Some("chat_platform")) => return Err(CHAT_ALWAYS.to_owned()),
        Some(_) => {
            return Err("'kind' is 'local' (chat-platform sessions can't be switched)".into());
        }
    }
    let mut edits = Edits::new();
    for key in ["enabled", "vm"] {
        match params.get(key) {
            None => {}
            Some(Value::Bool(on)) => edits.push((format!("sandbox.{key}"), json!(on))),
            Some(other) => return Err(format!("'{key}' must be true or false, not {other}")),
        }
    }
    if edits.is_empty() {
        return Err(
            "nothing to set: give 'enabled' (your own sessions' sandbox on or off) \
                    or 'vm' (false: use the native tier)"
                .to_owned(),
        );
    }
    Ok(edits)
}

/// One allowlist entry as the proxy reads it: `example.com`, or
/// `.example.com` (also written `*.example.com`) for every name under it;
/// an IP address only as itself.
pub(super) fn domain_entry(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    let (under, name) = match raw.strip_prefix("*.").or_else(|| raw.strip_prefix('.')) {
        Some(rest) => (true, normalize_host(rest)),
        None => (false, normalize_host(raw)),
    };
    let ip = name.parse::<std::net::IpAddr>().is_ok();
    if name.is_empty() || !is_valid_host(&name) || (under && ip) {
        return Err(format!(
            "'{raw}' isn't a domain: write example.com, or .example.com for every name under it"
        ));
    }
    Ok(if under { format!(".{name}") } else { name })
}

/// `list` with `entry` added once, or every spelling of it removed.
pub(super) fn edit_list(mut list: Vec<String>, entry: &str, add: bool) -> Vec<String> {
    let same = |d: &String| domain_entry(d).is_ok_and(|e| e == entry);
    if !add {
        list.retain(|d| !same(d));
    } else if !list.iter().any(same) {
        list.push(entry.to_owned());
    }
    list
}

#[cfg(test)]
#[path = "tests/sandbox_ops.rs"]
mod tests;
