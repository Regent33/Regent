//! Windows Docker CLI does not always find the bundled MCP plugin.
//! Use the reviewed executable directly, without inheriting Docker secrets.
use std::path::{Path, PathBuf};
use tokio::process::Command;

pub fn docker_plugin() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let root = PathBuf::from(std::env::var_os("ProgramFiles")?);
    root.is_absolute()
        .then(|| root.join("Docker/Docker/resources/cli-plugins/docker-mcp.exe"))
}

pub(super) fn configure(path: &Path, start: &mut Command) {
    if docker_plugin().as_deref() != Some(path) {
        return;
    }
    // Go's Windows runtime needs ProgramData. Docker resolves its MCP profile
    // under USERPROFILE and its own tools in the adjacent bin directory.
    for key in ["ProgramData", "USERPROFILE"] {
        if let Some(value) = std::env::var_os(key) {
            start.env(key, value);
        }
    }
    if let Some(resources) = path.parent().and_then(Path::parent) {
        start.env("PATH", resources.join("bin"));
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn only_the_installed_plugin_gets_docker_profile_paths() {
        let Some(plugin) = docker_plugin() else {
            return;
        };
        let mut cmd = Command::new(&plugin);
        cmd.env_clear();
        configure(Path::new(r"C:\temp\docker-mcp.exe"), &mut cmd);
        assert_eq!(cmd.as_std().get_envs().count(), 0);
        configure(&plugin, &mut cmd);
        let env = cmd
            .as_std()
            .get_envs()
            .map(|(key, _)| key.to_string_lossy())
            .collect::<Vec<_>>();
        assert!(env.iter().any(|k| k.eq_ignore_ascii_case("PATH")));
        assert!(env.iter().all(|k| {
            ["ProgramData", "USERPROFILE", "PATH"]
                .iter()
                .any(|ok| k.eq_ignore_ascii_case(ok))
        }));
        if std::env::var_os("ProgramData").is_some() {
            assert!(env.iter().any(|k| k.eq_ignore_ascii_case("ProgramData")));
        }
    }
}
