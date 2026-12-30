//! Read only the MCP section. A missing file is an empty profile.
//! Fail closed on invalid data, including after a session has already started.
use regent_tools::infra::connectors::Settings;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Profile {
    #[serde(default)]
    mcp: Settings,
}

pub(crate) fn read(home: &Path) -> Option<Settings> {
    match std::fs::read_to_string(home.join("config.yaml")) {
        Ok(raw) if raw.trim().is_empty() => Some(Settings::default()),
        Ok(raw) => serde_yaml::from_str::<Profile>(&raw)
            .ok()
            .map(|cfg| cfg.mcp),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Settings::default()),
        Err(_) => None,
    }
}

/// Whether a session with this conversation key speaks with somebody else: then
/// only connectors the owner allowed there.
pub(crate) fn external(key: Option<&str>) -> bool {
    key.is_some() || regent_tools::sandbox_enabled()
}

pub(crate) fn attach(cat: &mut regent_tools::ToolCatalog, home: &Path, external: bool) {
    let config = home.to_path_buf();
    regent_tools::infra::connectors::register(
        cat,
        home,
        external,
        std::sync::Arc::new(move || read(&config)),
    );
}
