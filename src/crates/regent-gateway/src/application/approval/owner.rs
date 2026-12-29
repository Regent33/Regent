//! What the owner wants from this gateway: Auto mode, and being asked before
//! what cannot be undone.

/// Auto mode (`tools.auto_approve` in config.yaml, or `REGENT_AUTO_APPROVE=1`).
///
/// Read from disk **per request** rather than cached at startup, deliberately:
/// the gateway is a long-lived background process, and a user who switches auto
/// mode OFF in the app must have that take effect without remembering to
/// restart it. One small file read per approval gate is nothing next to the
/// model call that triggered it.
pub(super) fn auto_approve_enabled() -> bool {
    if std::env::var("REGENT_AUTO_APPROVE").is_ok_and(|v| matches!(v.trim(), "1" | "true" | "yes"))
    {
        return true;
    }
    // Chat-toggled gateway flag (`/auto on`) — a gateway can be auto without the
    // desktop being, since it's a different trust context (your own bot).
    if gateway_auto_on() {
        return true;
    }
    // Also honour the shared `tools.auto_approve` (set from the app / CLI).
    owner_wants("auto_approve")
}

/// A yes-or-no setting under `tools` in config.yaml, off when it can't be read.
pub(super) fn owner_wants(setting: &str) -> bool {
    std::fs::read_to_string(regent_home().join("config.yaml"))
        .ok()
        .and_then(|raw| serde_yaml::from_str::<serde_yaml::Value>(&raw).ok())
        .and_then(|cfg| cfg.get("tools")?.get(setting)?.as_bool())
        .unwrap_or(false)
}

/// `$REGENT_HOME` else `~/.regent` — the resolution every surface uses.
fn regent_home() -> std::path::PathBuf {
    std::env::var("REGENT_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            let base = std::env::var("USERPROFILE")
                .or_else(|_| std::env::var("HOME"))
                .unwrap_or_default();
            std::path::PathBuf::from(base).join(".regent")
        })
}

/// Presence of the `gateway-auto` flag file = auto mode on for this gateway.
#[must_use]
pub fn gateway_auto_on() -> bool {
    regent_home().join("gateway-auto").exists()
}

/// Toggle the gateway auto-mode flag (chat `/auto on|off`). Takes effect on the
/// very next approval — the flag is read per request, not cached.
pub fn set_gateway_auto(on: bool) -> std::io::Result<()> {
    let path = regent_home().join("gateway-auto");
    if on {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, b"1")
    } else {
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// `/auto on|off`, or what it is now. The answer to send back.
#[must_use]
pub fn auto_command(args: &str) -> &'static str {
    let (on, done) = match args.trim().to_lowercase().as_str() {
        "on" | "enable" | "yes" => (
            true,
            "✅ Auto mode is ON. I'll run dangerous actions without asking. Turn it off with /auto off.",
        ),
        "off" | "disable" | "no" => (
            false,
            "Auto mode is OFF. I'll ask before dangerous actions.",
        ),
        _ if gateway_auto_on() => {
            return "Auto mode is ON. Send /auto off to require approval again.";
        }
        _ => return "Auto mode is OFF. Send /auto on to skip approval prompts.",
    };
    match set_gateway_auto(on) {
        Ok(()) => done,
        Err(_) => "Couldn't save the auto-mode setting.",
    }
}
