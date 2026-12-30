//! Where the two tools keep their chats.

use crate::domain::tool::Tool;
use std::path::{Path, PathBuf};

/// The only folders that are ever read. Always handed in: nothing here looks
/// up whose computer it is on, so a test can't reach a real chat.
#[derive(Debug, Clone)]
pub struct Places {
    home: PathBuf,
    claude: Vec<PathBuf>,
    codex: Vec<PathBuf>,
}

impl Places {
    #[must_use]
    pub fn under(home: &Path) -> Self {
        Self {
            home: home.to_path_buf(),
            // The second is where some versions keep them on Linux.
            claude: vec![
                home.join(".claude").join("projects"),
                home.join(".config").join("claude").join("projects"),
            ],
            codex: codex_in(&home.join(".codex")),
        }
    }

    /// For somebody who moved a tool's folder (`CLAUDE_CONFIG_DIR`,
    /// `CODEX_HOME`).
    #[must_use]
    pub fn moved(mut self, claude: Option<PathBuf>, codex: Option<PathBuf>) -> Self {
        if let Some(folder) = claude {
            self.claude = vec![folder.join("projects")];
        }
        if let Some(folder) = codex {
            self.codex = codex_in(&folder);
        }
        self
    }

    #[must_use]
    pub fn of(&self, tool: Tool) -> &[PathBuf] {
        match tool {
            Tool::ClaudeCode => &self.claude,
            Tool::Codex => &self.codex,
        }
    }

    /// The folder a chat was about, when it can be opened here. A chat file
    /// may name anything: a folder on another computer is never even asked
    /// for, and the whole home folder or disk is never opened to a chat.
    #[must_use]
    pub fn workspace(&self, cwd: &str) -> Option<String> {
        let path = Path::new(cwd);
        let elsewhere = cwd.starts_with(r"\\") || cwd.starts_with("//");
        let fits = !elsewhere && path.is_absolute() && !self.home.starts_with(path);
        (fits && path.is_dir()).then(|| cwd.to_owned())
    }
}

fn codex_in(folder: &Path) -> Vec<PathBuf> {
    vec![folder.join("sessions"), folder.join("archived_sessions")]
}

#[cfg(test)]
mod tests {
    use super::Places;

    #[test]
    fn a_chat_opens_its_project_and_never_the_home_folder_or_a_network_one() {
        let home = tempfile::tempdir().unwrap();
        let project = home.path().join("site");
        std::fs::create_dir(&project).unwrap();
        let places = Places::under(home.path());
        let fits = |path: &std::path::Path| places.workspace(&path.to_string_lossy()).is_some();
        assert!(fits(&project));
        assert!(!fits(home.path()));
        assert!(!fits(home.path().parent().unwrap()));
        assert!(!fits(&home.path().join("gone")));
        for path in [r"\\server\share", "//server/share", "site", ""] {
            assert!(places.workspace(path).is_none(), "{path}");
        }
    }
}
