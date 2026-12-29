//! Where programs keep sign-ins, keys and cookies, relative to the home folder
//! and written with `/`. No sandbox may read them. A whole folder where
//! nothing else in it is of use to a command; a path that isn't there on this
//! system is harmless.
//!
//! Left readable on purpose, because builds stop without them, and named in
//! `SECURITY.md`: `.m2/settings.xml`, `.gradle/gradle.properties` and NuGet's
//! `NuGet.Config`.

use std::path::{Path, PathBuf};

const PLACES: &[&str] = &[
    // Keys, and the sign-ins of command line programs.
    ".ssh",
    ".aws",
    ".gnupg",
    ".config/gcloud",
    "AppData/Roaming/gcloud",
    ".azure",
    ".kube",
    ".docker/config.json",
    ".config/containers/auth.json",
    ".npmrc",
    ".pypirc",
    ".netrc",
    "_netrc",
    ".git-credentials",
    ".config/git/credentials",
    ".config/gh",
    "AppData/Roaming/GitHub CLI",
    ".cargo/credentials",
    ".cargo/credentials.toml",
    ".composer/auth.json",
    ".config/composer/auth.json",
    "AppData/Roaming/Composer/auth.json",
    ".gem/credentials",
    ".local/share/gem/credentials",
    ".bundle/config",
    ".config/rclone",
    "AppData/Roaming/rclone",
    ".terraform.d/credentials.tfrc.json",
    "AppData/Roaming/terraform.d/credentials.tfrc.json",
    ".pulumi/credentials.json",
    ".vault-token",
    ".oci",
    ".fly/config.yml",
    ".supabase",
    ".config/configstore/firebase-tools.json",
    ".local/share/com.vercel.cli",
    "AppData/Roaming/com.vercel.cli",
    ".wrangler/config",
    ".config/.wrangler",
    "Library/Preferences/.wrangler",
    "AppData/Roaming/xdg.config/.wrangler",
    ".ngrok2",
    ".config/ngrok",
    "AppData/Local/ngrok",
    // Databases, and servers files are copied to.
    ".pgpass",
    "AppData/Roaming/postgresql",
    ".my.cnf",
    ".mylogin.cnf",
    "AppData/Roaming/MySQL/.mylogin.cnf",
    ".config/filezilla",
    "AppData/Roaming/FileZilla",
    // A running notebook server's token starts programs outside the sandbox.
    ".jupyter",
    ".local/share/jupyter/runtime",
    "Library/Jupyter/runtime",
    "AppData/Roaming/jupyter/runtime",
    // Other AI tools.
    ".claude/.credentials.json",
    ".codex/auth.json",
    ".gemini",
    ".local/share/opencode",
    ".config/github-copilot",
    "AppData/Local/github-copilot",
    ".cache/huggingface/token",
    // The system's own key stores.
    "AppData/Roaming/Microsoft/Credentials",
    "AppData/Local/Microsoft/Credentials",
    "AppData/Roaming/Microsoft/Vault",
    "AppData/Local/Microsoft/Vault",
    "Library/Keychains",
    ".local/share/keyrings",
    ".local/share/kwalletd",
    ".config/op",
    // What was typed into a shell, keys too.
    ".bash_history",
    ".zsh_history",
    ".local/share/fish/fish_history",
    "AppData/Roaming/Microsoft/Windows/PowerShell/PSReadLine",
    // Mail and chat.
    ".thunderbird",
    "AppData/Roaming/Thunderbird",
    "Library/Thunderbird",
    ".local/share/TelegramDesktop",
    // Browser profiles: cookies, saved logins and session tokens.
    "AppData/Local/Google/Chrome",
    "AppData/Local/Google/Chrome Beta",
    "AppData/Local/Google/Chrome Dev",
    "AppData/Local/Google/Chrome SxS",
    "AppData/Local/Chromium",
    "AppData/Local/Microsoft/Edge",
    "AppData/Local/Microsoft/Edge Beta",
    "AppData/Local/Microsoft/Edge Dev",
    "AppData/Local/Microsoft/Edge SxS",
    "AppData/Local/BraveSoftware",
    "AppData/Local/Vivaldi",
    "AppData/Roaming/Mozilla/Firefox",
    "AppData/Roaming/Opera Software",
    "Library/Application Support/Google/Chrome",
    "Library/Application Support/Google/Chrome Beta",
    "Library/Application Support/Google/Chrome Canary",
    "Library/Application Support/Google/Chrome Dev",
    "Library/Application Support/Microsoft Edge",
    "Library/Application Support/Arc",
    "Library/Application Support/Firefox",
    "Library/Application Support/com.operasoftware.Opera",
    "Library/Safari",
    "Library/Cookies",
    ".config/google-chrome",
    ".config/google-chrome-beta",
    ".config/google-chrome-unstable",
    ".config/microsoft-edge",
    ".config/vivaldi",
    ".config/opera",
    ".config/chromium",
    ".mozilla",
    // The same programs from Flatpak and Snap.
    ".var/app",
    "snap/firefox",
    "snap/chromium",
    "snap/thunderbird",
];

/// Where Windows, macOS and Linux have a program's own folder.
const APP_FOLDERS: [&str; 3] = ["AppData/Roaming", "Library/Application Support", ".config"];

/// Under the same name in each of [`APP_FOLDERS`].
const APPS: &[&str] = &[
    // An editor's `state.vscdb` holds its extensions' tokens.
    "Code/User/globalStorage",
    "Code - Insiders/User/globalStorage",
    "VSCodium/User/globalStorage",
    "Cursor/User/globalStorage",
    "Windsurf/User/globalStorage",
    "discord",
    "Slack",
    "Signal",
    "Telegram Desktop",
    "Bitwarden",
    "1Password",
    "BraveSoftware",
    "Chromium",
    "Vivaldi",
];

/// Folders that only Windows has, and only Linux. macOS reads every place
/// anew for each command, some 0.7 ms each, so there they are left out. The
/// other two don't mind.
const NOT_ON_A_MAC: [&str; 3] = ["AppData/", "snap/", ".var/"];

/// All of them in the home folder `home`.
pub fn signins(home: &Path) -> Vec<PathBuf> {
    let here = |place: &PathBuf| {
        let rest = place.strip_prefix(home).unwrap_or(place);
        !cfg!(target_os = "macos") || !NOT_ON_A_MAC.iter().any(|f| rest.starts_with(f))
    };
    let apps = APP_FOLDERS
        .iter()
        .flat_map(|folder| APPS.iter().map(move |app| home.join(folder).join(app)));
    let places = PLACES.iter().map(|p| home.join(p));
    places.chain(apps).filter(here).collect()
}
