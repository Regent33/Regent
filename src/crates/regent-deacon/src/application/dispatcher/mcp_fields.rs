//! Validate owner changes before contact with a server or the credential store.
use regent_tools::infra::connectors::{self, Server};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Add {
    pub name: String,
    pub url: Option<String>,
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub allow_tools: Vec<String>,
    #[serde(default)]
    pub allow_chat: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Update {
    pub name: String,
    pub allow_tools: Option<Vec<String>>,
    pub allow_chat: Option<bool>,
    pub without_asking: Option<bool>,
}

pub(super) fn review(
    method: &str,
    mut params: Value,
    name: &str,
    current: Option<&Server>,
) -> Result<Value, String> {
    let obj = params.as_object_mut().ok_or("Invalid MCP parameters.")?;
    let requires = matches!(
        method,
        "mcp.connect" | "mcp.edit" | "mcp.credential" | "mcp.authorize" | "mcp.finish"
    );
    if requires || (method != "mcp.add" && obj.contains_key("revision")) {
        let old = current.ok_or("Unknown MCP server.")?;
        if obj.remove("revision") != Some(Value::String(connectors::revision(name, old))) {
            return Err("The connector changed. Refresh and review it again.".into());
        }
    }
    let valid = match method {
        "mcp.edit" | "mcp.set" | "mcp.add" => true, // Typed requests below reject unknown fields.
        "mcp.credential" => obj.len() == 2 && obj.contains_key("credential"),
        "mcp.authorize" => {
            obj.len() == 1 || (obj.len() == 2 && obj.get("client_id").is_some_and(Value::is_string))
        }
        "mcp.finish" => obj.len() == 2 && obj.get("ticket").is_some_and(Value::is_string),
        _ => obj.len() == 1,
    };
    if !valid {
        return Err("Invalid MCP parameters.".into());
    }
    Ok(params)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    name: String,
    new_name: Option<String>,
    url: Option<String>,
    command: Option<String>,
    args: Option<Vec<String>>,
    allow_tools: Option<Vec<String>>,
}

pub(super) fn edit(params: Value, mut s: Server) -> Result<(String, Server), String> {
    let patch: Edit = serde_json::from_value(params).map_err(|_| "Invalid edit fields.")?;
    let destination = patch.new_name.unwrap_or_else(|| patch.name.clone());
    if patch.url.is_some() || patch.command.is_some() {
        s.url = patch.url;
        s.command = patch.command;
        s.args = patch.args.unwrap_or_default();
    } else if patch.args.is_some() || destination == patch.name {
        return Err("Choose a new name or provide the complete new endpoint or command.".into());
    }
    if let Some(tools) = patch.allow_tools {
        s.allow_tools = tools
    }
    // No prior grant, enabled flag or remote chat consent follows a replacement.
    s.credential = None;
    s.enabled = false;
    s.catalog = None;
    s.allow_chat = false;
    s.without_asking = false;
    s.validate(&destination)?;
    Ok((destination, s))
}
