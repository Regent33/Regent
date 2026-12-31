//! Owner-only MCP administration. A connection is probed outside the config
//! lock, then checked against the same server before publishing the catalog.
use super::{Dispatcher, config_write::set_config_with};
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_tools::infra::connectors::{self, Server, Settings, auth};
#[path = "mcp_fields.rs"]
mod fields;
use fields::{Add, Update};
use serde_json::{Value, json};
use std::path::Path;

#[path = "mcp_known.rs"]
mod known;
#[path = "mcp_plan.rs"]
mod plan;
#[path = "mcp_presets.rs"]
mod presets;

fn summary(home: &Path, cfg: &Settings) -> Value {
    let servers: Vec<_> = cfg
        .servers
        .iter()
        .map(|(name, s)| {
            let tools = connectors::names(home, name, s);
            let status = match (s.enabled, tools.is_some()) {
                (false, _) => "disconnected",
                (true, false) => "reconnect_required",
                _ => "connected",
            };
            let transport = if s.url.is_some() { "http" } else { "stdio" };
            json!({"name":name,"revision":connectors::revision(name,s),"status":status,"transport":transport,"url":s.url,
            "authorized":s.credential.is_some(),"command":s.command,"args":s.args,"enabled":s.enabled,"allow_chat":s.allow_chat,
            "without_asking":s.without_asking,"allow_tools":s.allow_tools,"tools":tools.unwrap_or_default(),
            "tool_list":connectors::offered(home, name, s).unwrap_or_default()})
        })
        .collect();
    json!({"servers":servers,"oauth":true,"vault":true,"editable":true,"presets":presets::catalog()})
}

impl Dispatcher {
    pub(super) async fn mcp_request(&self, req: RpcRequest) {
        let result = self.mcp_action(&req.method, req.params).await;
        self.send(match result {
            Ok(value) => ok_response(req.id, value),
            Err(why) => err_response(req.id, -32602, why),
        });
    }

    async fn mcp_action(&self, method: &str, params: Value) -> Result<Value, String> {
        let home = self
            .follow
            .as_ref()
            .map(|f| f.home().to_path_buf())
            .unwrap_or_else(|| self.sessions.home());
        let settings =
            crate::application::mcp::read(&home).ok_or("Cannot read connector settings.")?;
        if method == "mcp.list" {
            return Ok(summary(&home, &settings));
        }
        if method == "connectors.list" {
            return Ok(known::known(&home, &settings, params["name"].as_str()));
        }
        if method == "connectors.add" {
            let keys = params["keys"].as_u64().unwrap_or(0) as usize;
            return plan::plan(&settings, params["name"].as_str().unwrap_or_default(), keys);
        }
        let name = params["name"]
            .as_str()
            .filter(|n| connectors::valid_name(n))
            .ok_or("Invalid MCP server name.")?
            .to_owned();
        let existing = settings.servers.get(&name);
        let get = || existing.cloned().ok_or("Unknown MCP server.");
        let params = fields::review(method, params, &name, existing)?;
        let mut destination = name.clone();
        let mut discovered = None;
        let updated = match method {
            "mcp.edit" => {
                let (next, edited) = fields::edit(params, get()?)?;
                destination = next;
                Some(edited)
            }
            "mcp.add" => {
                if existing.is_some() {
                    return Err("A server with that name already exists.".into());
                }
                let add: Add =
                    serde_json::from_value(params).map_err(|_| "Invalid MCP server fields.")?;
                let server = Server {
                    url: add.url,
                    command: add.command,
                    args: add.args,
                    allow_chat: add.allow_chat,
                    allow_tools: add.allow_tools,
                    ..Server::default()
                };
                server.validate(&add.name)?;
                Some(server)
            }
            "mcp.credential" => {
                let mut s = get()?;
                let mut params = params;
                let secret = serde_json::from_value(params["credential"].take())
                    .map_err(|_| "Invalid credential fields.")?;
                s.credential = Some(auth::save_secret(&home, &name, &s, secret).await?);
                s.enabled = false;
                s.catalog = None;
                Some(s)
            }
            "mcp.authorize" => {
                let (url, ticket) =
                    auth::start(&home, &name, &get()?, params["client_id"].as_str()).await?;
                return Ok(json!({"name":name,"url":url,"ticket":ticket}));
            }
            "mcp.finish" => {
                let mut s = get()?;
                let ticket = params["ticket"].as_str().ok_or("Missing sign-in ticket.")?;
                let Some(slot) = auth::finish(&home, &name, &s, ticket).await? else {
                    return Ok(json!({"name":name,"pending":true}));
                };
                s.credential = Some(slot);
                s.enabled = false;
                s.catalog = None;
                Some(s)
            }
            "mcp.connect" => {
                let mut s = get()?;
                let (hash, tools, notes) = connectors::discover(&home, &name, &s).await?;
                discovered = Some((tools, notes));
                s.catalog = Some(hash);
                s.enabled = true;
                Some(s)
            }
            "mcp.disconnect" => {
                let mut s = get()?;
                s.credential = None;
                s.enabled = false;
                s.catalog = None;
                Some(s)
            }
            "mcp.remove" => {
                get()?;
                None
            }
            "mcp.set" => {
                let patch: Update =
                    serde_json::from_value(params).map_err(|_| "Invalid MCP access settings.")?;
                let Update {
                    allow_chat,
                    allow_tools,
                    without_asking,
                    ..
                } = &patch;
                let nothing =
                    allow_chat.is_none() && allow_tools.is_none() && without_asking.is_none();
                if patch.name != name || nothing {
                    return Err("Provide chat access, a tool allowlist or without_asking.".into());
                }
                let mut s = get()?;
                s.without_asking = without_asking.unwrap_or(s.without_asking);
                if let Some(allow) = patch.allow_chat {
                    s.allow_chat = allow;
                }
                if let Some(tools) = patch.allow_tools {
                    if s.enabled {
                        let offered = connectors::names(&home, &name, &s)
                            .ok_or("Reconnect to refresh the catalog.")?;
                        if !tools.iter().all(|t| offered.contains(t)) {
                            return Err("Unknown MCP tool.".into());
                        }
                    }
                    s.allow_tools = tools;
                }
                s.validate(&name)?;
                Some(s)
            }
            _ => return Err("Unknown MCP operation.".into()),
        };
        let changed_login = matches!(
            method,
            "mcp.remove" | "mcp.disconnect" | "mcp.finish" | "mcp.credential" | "mcp.edit"
        );
        let fresh = updated
            .clone()
            .filter(|_| matches!(method, "mcp.finish" | "mcp.credential"));
        let result = set_config_with(&home, self.caller, |before| {
            let mut cfg = before
                .ok_or("Regent's settings cannot be read.")?
                .mcp
                .clone();
            if cfg.servers.get(&name) != existing {
                return Err("The connector changed. Refresh and try again.".into());
            }
            match updated {
                Some(s) => {
                    if destination != name {
                        if cfg.servers.contains_key(&destination) {
                            return Err("That server name is already in use.".into());
                        }
                        cfg.servers.remove(&name);
                    }
                    cfg.servers.insert(destination.clone(), s);
                }
                None => {
                    cfg.servers.remove(&name);
                }
            }
            Ok(vec![("mcp".into(), json!(cfg))])
        });
        let (_, config) = match result {
            Ok(value) => value,
            Err(error) => {
                if let Some(s) = fresh {
                    auth::clear(&home, &name, &s).await?;
                }
                return Err(error);
            }
        };
        self.apply_config(config);
        if changed_login && let Some(old) = existing {
            auth::clear(&home, &name, old).await?;
        }
        let mut reply = json!({"ok":true,"name":name});
        if let Some((tools, notes)) = discovered {
            reply["tools"] = json!(tools);
            reply["notes"] = json!(notes);
        }
        Ok(reply)
    }
}
