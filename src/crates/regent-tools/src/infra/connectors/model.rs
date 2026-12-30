//! Owner-managed MCP entries. No credentials or server-supplied schemas in YAML.
use serde::{Deserialize, Deserializer, Serialize};
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Default, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    #[serde(deserialize_with = "validated")]
    pub servers: BTreeMap<String, Server>,
}

fn validated<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, Server>, D::Error> {
    let servers = BTreeMap::<String, Server>::deserialize(d)?;
    if servers.len() > 96 {
        return Err(serde::de::Error::custom("at most 96 MCP servers"));
    }
    for (name, s) in &servers {
        s.validate(name).map_err(serde::de::Error::custom)?;
    }
    Ok(servers)
}

impl Settings {
    pub fn is_empty(&self) -> bool {
        self.servers.is_empty()
    }
}

#[derive(Clone, Default, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Server {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// Random slot identifier. All credential material stays in the OS vault.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
    pub enabled: bool,
    pub allow_chat: bool,
    pub allow_tools: Vec<String>,
    /// The owner lets it act without a question each time, also after Regent
    /// read something from outside. Money and strangers are still asked about.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub without_asking: bool,
    /// Hash of the validated, owner-connected tool catalog in this profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog: Option<String>,
}

pub fn valid_name(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && s.len() <= 32
        && !s.contains("__")
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_'))
}
pub(super) fn valid_tool(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 61
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

impl Server {
    pub fn validate(&self, name: &str) -> Result<(), String> {
        if !valid_name(name) {
            return Err(
                "Use 1–32 lowercase letters, digits, - or _ without a double underscore.".into(),
            );
        }
        if self
            .credential
            .as_deref()
            .is_some_and(|s| uuid::Uuid::parse_str(s).is_err())
            || (self.credential.is_some() && self.url.is_none() && name != "trello")
        {
            return Err("Invalid connector credential reference.".into());
        }
        match (&self.url, &self.command) {
            (Some(raw), None) if self.args.is_empty() => {
                let url = reqwest::Url::parse(raw).map_err(|_| "Invalid MCP URL")?;
                let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
                if !(url.scheme() == "https" || (local && url.scheme() == "http"))
                    || url.host().is_none()
                    || !url.username().is_empty()
                    || url.password().is_some()
                    || url.query().is_some()
                    || url.fragment().is_some()
                    || raw.len() > 2048
                    || raw.chars().any(char::is_control)
                    || regent_kernel::redact_secrets(raw) != *raw
                {
                    return Err("Use HTTPS or loopback HTTP without credentials, query parameters or fragments.".into());
                }
            }
            (None, Some(cmd)) => {
                let path = Path::new(cmd);
                if !path.is_absolute()
                    || cmd.chars().any(char::is_control)
                    || (cfg!(windows)
                        && (cmd.starts_with(r"\\")
                            || cmd.starts_with("//")
                            || !path
                                .extension()
                                .is_some_and(|s| s.eq_ignore_ascii_case("exe"))))
                {
                    return Err("Specify an absolute local executable path.".into());
                }
                if self.args.len() > 64
                    || self.args.iter().any(|a| {
                        let low = a.to_ascii_lowercase();
                        a.len() > 2048
                            || a.chars().any(char::is_control)
                            || regent_kernel::redact_secrets(a) != *a
                            || [
                                "--token",
                                "--password",
                                "--secret",
                                "--api-key",
                                "authorization:",
                                "bearer ",
                            ]
                            .iter()
                            .any(|p| low.contains(p))
                    })
                {
                    return Err("Use simple arguments without credentials.".into());
                }
            }
            _ => return Err("Provide either a URL or a command with optional arguments.".into()),
        }
        if self.allow_tools.len() > 256 || self.allow_tools.iter().any(|n| !valid_tool(n)) {
            return Err("Invalid MCP tool allowlist.".into());
        }
        if let Some(id) = &self.catalog {
            if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Invalid MCP catalog identifier.".into());
            }
        } else if self.enabled {
            return Err("Connect the server before enabling it.".into());
        }
        Ok(())
    }
    pub fn allows(&self, tool: &str) -> bool {
        self.allow_tools.is_empty() || self.allow_tools.iter().any(|t| t == tool)
    }
}
