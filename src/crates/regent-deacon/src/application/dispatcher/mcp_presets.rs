//! Static product metadata and non-executing local adapter detection.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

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

/// The program of `package`, where `npm install -g` puts it (its `hint`). npm
/// names it after the package, or it is the only one.
fn installed(modules: &Path, package: &str) -> Option<PathBuf> {
    let folder = modules.join(package);
    let about = std::fs::read_to_string(folder.join("package.json")).ok()?;
    let about: Value = serde_json::from_str(&about).ok()?;
    let all = about["bin"].as_object()?;
    let program = all.get(package).or_else(|| all.values().next())?;
    Some(folder.join(program.as_str()?.trim_start_matches("./")))
}

// A suggestion must still pass review, server validation and explicit Connect.
// Never search the working directory for a command or launch package managers.
fn local(id: &str) -> Option<(PathBuf, Vec<String>)> {
    use std::env::var_os;
    let root = |key: &str| var_os(key).map(PathBuf::from).filter(|p| p.is_absolute());
    let (exe, args) = match id {
        "roblox-studio" => (regent_tools::infra::connectors::roblox_studio()?, vec![]),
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
            let from_npm = |package| installed(&root("APPDATA")?.join("npm/node_modules"), package);
            let at = |path: &str| {
                let adapters = root("LOCALAPPDATA")?.join("Programs/Regent/adapters");
                Some(adapters.join(path))
            };
            let cli = match id {
                "chrome-devtools" => from_npm("chrome-devtools-mcp"),
                "playcanvas" => from_npm("@playcanvas/editor-mcp-server"),
                "playwright" => at("playwright-0.0.88/node_modules/@playwright/mcp/cli.js"),
                "photoshop" => at("desktop-1/node_modules/adobe-mcp-photoshop/src/index.js"),
                "after-effects" => at("desktop-1/node_modules/adobe-mcp-aftereffects/src/index.js"),
                "premiere-pro" => at("desktop-1/node_modules/adobe-mcp-premiere/src/index.js"),
                "davinci-resolve" => at("desktop-1/resolve-local.cjs"),
                "trello" => at("desktop-1/node_modules/@delorenj/mcp-server-trello/build/index.js"),
                "godot" => at("desktop-1/node_modules/@coding-solo/godot-mcp/build/index.js"),
                _ => None,
            }?;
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
            if matches!(id, "playwright" | "chrome-devtools") {
                args.extend(["--isolated".into(), "--headless".into()]);
            }
            if id == "chrome-devtools" {
                // It would tell Google how it is used, and which pages it measured.
                args.push("--no-usage-statistics".into());
                args.push("--no-performance-crux".into());
            }
            (node, args)
        }
        _ => return None,
    };
    exe.is_file().then_some((exe, args))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_from_npm_is_found_by_its_name() {
        let modules = tempfile::tempdir().unwrap();
        for (package, bin) in [
            ("two-mcp", r#"{"two": "a.js", "two-mcp": "./out/b.js"}"#),
            ("@some/one", r#"{"one-mcp": "cli.mjs"}"#),
        ] {
            let folder = modules.path().join(package);
            std::fs::create_dir_all(&folder).unwrap();
            let about = format!(r#"{{"bin": {bin}}}"#);
            std::fs::write(folder.join("package.json"), about).unwrap();
        }
        let at = |package| installed(modules.path(), package);
        let two = modules.path().join("two-mcp").join("out/b.js");
        assert_eq!(at("two-mcp"), Some(two));
        assert!(at("@some/one").unwrap().ends_with("cli.mjs"));
        assert_eq!(at("not-there"), None);
    }
}
