//! One bounded, initialized MCP connection per discovery or invocation.
//! Never pass a shell command, user environment or raw server errors through.
use super::Server;
use serde_json::{Value, json};
use std::{process::Stdio, time::Duration};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

pub(super) const MAX: usize = 1024 * 1024;
/// A reply may hold a picture: Blender's view of a scene was twice too much (2026-12-31).
pub(super) const REPLY: usize = 8 * MAX;
const VERSION: &str = "2025-11-25";
const INVALID: &str = "The connector returned an invalid MCP response.";
const CLOSED: &str = "The connector stopped responding.";
pub(super) const REFUSED: &str = "The connector refused the MCP request.";
/// A program that ends before its first answer nearly always misses one of these.
const NEVER_BEGAN: &str = "The program ended before it answered. It may need its key first, or another program \
    that isn't open, such as Docker Desktop.";
/// Where Perforce's program finds the owner's server, and the ticket of their
/// sign-in there. Never its password (`P4PASSWD`).
const PERFORCE: &[&str] = &[
    "HOME",
    "P4CLIENT",
    "P4CONFIG",
    "P4PORT",
    "P4TICKETS",
    "P4USER",
    "USERPROFILE",
];
type Reply = Result<Value, String>;

// One per open connector, so a box would save nothing.
#[allow(clippy::large_enum_variant)]
pub(super) enum Wire {
    Local {
        child: Child,
        input: ChildStdin,
        output: BufReader<ChildStdout>,
        /// The numbers that calls before this one used up (`again`).
        used: u32,
    },
    Web(super::http::Http),
}

impl Wire {
    pub async fn open(home: &std::path::Path, name: &str, s: &Server) -> Result<Self, String> {
        let mut wire = if let Some(url) = &s.url {
            Self::Web(super::http::Http::new(
                url,
                super::auth::header(home, name, s).await?,
            )?)
        } else {
            let cmd = s.command.as_deref().ok_or("Missing MCP program.")?;
            let newest = super::roblox::current(s);
            let path = newest.as_deref().unwrap_or(std::path::Path::new(cmd));
            let mut start = Command::new(path);
            start
                .env_clear()
                .current_dir(path.parent().ok_or("Expected an executable file.")?);
            let perforce = path.file_stem().is_some_and(|name| name == "p4-mcp-server");
            let more = if perforce { PERFORCE } else { &[] };
            for key in ["SystemRoot", "WINDIR", "LANG", "TEMP", "TMP", "TMPDIR"]
                .iter()
                .chain(more)
            {
                if let Some(v) = std::env::var_os(key) {
                    start.env(key, v);
                }
            }
            super::docker::configure(path, &mut start);
            super::roblox::configure(s, &mut start);
            if name == "blender" {
                start.env("BLENDER_MCP_DISABLE_TELEMETRY", "1");
            }
            super::auth::secret::configure(home, name, s, &mut start).await?;
            #[cfg(windows)]
            start.creation_flags(0x08000000);
            let mut child = start
                .args(&s.args)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()
                .map_err(|_| "Could not start the MCP program.")?;
            let input = child.stdin.take().ok_or(CLOSED)?;
            let output = BufReader::new(child.stdout.take().ok_or(CLOSED)?);
            Self::Local {
                child,
                input,
                output,
                used: 0,
            }
        };
        let hello = wire
            .send(
                Some(1),
                "initialize",
                json!({
                    "protocolVersion":VERSION,"capabilities":{},
                    "clientInfo":{"name":"regent","version":env!("CARGO_PKG_VERSION")}
                }),
            )
            .await
            .map_err(|why| match (&wire, why.as_str()) {
                (Self::Local { .. }, CLOSED) if super::roblox::is_studio(s) => {
                    super::roblox::CLOSED.to_owned()
                }
                (Self::Local { .. }, CLOSED) => NEVER_BEGAN.to_owned(),
                _ => why,
            })?;
        let version = hello["protocolVersion"].as_str().ok_or(INVALID)?;
        if !matches!(
            version,
            "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25"
        ) {
            return Err("The connector requires a different MCP version.".into());
        }
        if let Self::Web(http) = &mut wire {
            http.version = version.to_owned();
        }
        wire.send(None, "notifications/initialized", json!({}))
            .await?;
        Ok(wire)
    }

    /// The same connection for another call; `None` when its program has ended.
    pub fn again(mut self) -> Option<Self> {
        let Self::Local { child, used, .. } = &mut self else {
            return None;
        };
        *used += 1000;
        matches!(child.try_wait(), Ok(None)).then_some(self)
    }

    pub async fn send(&mut self, id: Option<u32>, method: &str, params: Value) -> Reply {
        let id = id.map(|id| match self {
            Self::Local { used, .. } => id + *used,
            Self::Web(_) => id,
        });
        let mut request = json!({"jsonrpc":"2.0","method":method,"params":params});
        if let Some(id) = id {
            request["id"] = json!(id);
        }
        if request.to_string().len() > MAX {
            return Err("MCP request exceeds 1 MiB.".into());
        }
        match self {
            Self::Web(http) => http.send(&request, id).await,
            Self::Local { input, output, .. } => {
                let mut encoded = request.to_string();
                encoded.push('\n');
                input
                    .write_all(encoded.as_bytes())
                    .await
                    .map_err(|_| CLOSED)?;
                input.flush().await.map_err(|_| CLOSED)?;
                let Some(id) = id else { return Ok(Value::Null) };
                let mut budget = REPLY;
                loop {
                    let mut buf = Vec::new();
                    let n = (&mut *output)
                        .take(budget as u64 + 1)
                        .read_until(b'\n', &mut buf)
                        .await
                        .map_err(|_| CLOSED)?;
                    if n == 0 {
                        return Err(CLOSED.into());
                    }
                    budget = budget.checked_sub(n).ok_or("MCP reply exceeds 8 MiB.")?;
                    if let Some(value) = parse(&buf, id)? {
                        return Ok(value);
                    }
                }
            }
        }
    }
    pub async fn close(mut self) {
        match &mut self {
            Self::Local { input, child, .. } => {
                let _ = input.shutdown().await;
                let _ = tokio::time::timeout(Duration::from_millis(150), child.wait()).await;
            }
            Self::Web(http) => http.close().await,
        }
    }
}

pub(super) fn parse(line: &[u8], id: u32) -> Result<Option<Value>, String> {
    let mut msg: Value = serde_json::from_slice(line).map_err(|_| INVALID)?;
    if msg["jsonrpc"] != "2.0" {
        return Err(INVALID.into());
    }
    if msg.get("id").is_none() && msg["method"].is_string() {
        return Ok(None);
    }
    if msg["id"] != id {
        return Err(INVALID.into());
    }
    if msg.get("error").is_some() {
        return Err(REFUSED.into());
    }
    if !msg["result"].is_object() {
        return Err(INVALID.into());
    }
    Ok(Some(msg["result"].take()))
}
