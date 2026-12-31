//! Static product metadata and non-executing local adapter detection.
use serde_json::{Value, json};

const CATALOG: &str = include_str!("../../../../../shared/contracts/mcpPresets.json");

pub(super) fn catalog() -> Vec<Value> {
    let mut presets: Vec<Value> = serde_json::from_str(CATALOG).expect("built-in MCP catalog");
    for p in &mut presets {
        if let Some((command, args)) = local(p["id"].as_str().unwrap_or_default()) {
            p["command"] = json!(command);
            p["args"] = json!(args);
        }
    }
    presets
}

// A suggestion must still pass review, server validation and explicit Connect.
// Never search the working directory for a command or launch package managers.
fn local(id: &str) -> Option<(std::path::PathBuf, Vec<String>)> {
    use std::{env::var_os, path::PathBuf};
    let root = |key: &str| var_os(key).map(PathBuf::from).filter(|p| p.is_absolute());
    let (exe, args) = match id {
        // Filled in before its switch is on as well: the launcher comes with it.
        "roblox-studio" => return regent_tools::infra::connectors::roblox_studio(),
        "docker" if cfg!(windows) => (
            regent_tools::infra::connectors::docker_plugin()?,
            vec!["gateway".into(), "run".into()],
        ),
        "blender" if cfg!(windows) => (
            root("LOCALAPPDATA")?
                .join("Programs/Regent/adapters/blender-2.6.7/Scripts/mcp-for-blender.exe"),
            vec![],
        ),
        _ if cfg!(windows) => {
            let relative = match id {
                "playwright" => "playwright-0.0.88/node_modules/@playwright/mcp/cli.js",
                "photoshop" => "desktop-1/node_modules/adobe-mcp-photoshop/src/index.js",
                "after-effects" => "desktop-1/node_modules/adobe-mcp-aftereffects/src/index.js",
                "premiere-pro" => "desktop-1/node_modules/adobe-mcp-premiere/src/index.js",
                "davinci-resolve" => "desktop-1/resolve-local.cjs",
                "trello" => "desktop-1/node_modules/@delorenj/mcp-server-trello/build/index.js",
                "godot" => "desktop-1/node_modules/@coding-solo/godot-mcp/build/index.js",
                _ => return None,
            };
            let cli = root("LOCALAPPDATA")?
                .join("Programs/Regent/adapters")
                .join(relative);
            if !cli.is_file() {
                return None;
            }
            let node = [
                root("ProgramFiles").map(|p| p.join("nodejs")),
                root("NVM_SYMLINK"),
            ]
            .into_iter()
            .flatten()
            .map(|p| p.join("node.exe"))
            .find(|p| p.is_file())?;
            let mut args = vec![cli.to_str()?.to_owned()];
            if id == "playwright" {
                args.extend(["--isolated".into(), "--headless".into()]);
            }
            (node, args)
        }
        _ => return None,
    };
    exe.is_file().then_some((exe, args))
}
