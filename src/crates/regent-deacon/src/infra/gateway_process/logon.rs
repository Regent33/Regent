//! Starting the gateway when the owner signs in: one small file where each
//! system looks for such things. No service, no administrator.

use super::PROGRAM;
use std::path::{Path, PathBuf};

fn folder(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn user_folder() -> Option<PathBuf> {
    folder("USERPROFILE").or_else(|| folder("HOME"))
}

/// This home's own name for the entry, so that switching it off for one Regent
/// never touches another's.
fn entry_name(home: &Path, user: Option<&Path>) -> String {
    if user.is_none_or(|user| home == user.join(".regent")) {
        return PROGRAM.to_owned();
    }
    let path = home.to_string_lossy();
    let plain: Vec<char> = path
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let end = &plain[plain.len().saturating_sub(60)..];
    format!("{PROGRAM}-{}", end.iter().collect::<String>())
}

/// Where the entry goes on this system.
fn place(home: &Path) -> Option<PathBuf> {
    let user = user_folder();
    let name = entry_name(home, user.as_deref());
    if cfg!(windows) {
        let startup = "Microsoft/Windows/Start Menu/Programs/Startup";
        return Some(folder("APPDATA")?.join(startup).join(format!("{name}.cmd")));
    }
    if cfg!(target_os = "macos") {
        let agents = user?.join("Library/LaunchAgents");
        return Some(agents.join(format!("ai.regent.{name}.plist")));
    }
    let config = folder("XDG_CONFIG_HOME").or_else(|| Some(user?.join(".config")))?;
    Some(config.join("autostart").join(format!("{name}.desktop")))
}

/// What the entry says: run `command` for this home.
fn entry(command: &[String], home: &Path) -> String {
    let home = home.display().to_string();
    let each = |quote: &dyn Fn(&str) -> String, between: &str| {
        let words: Vec<_> = command.iter().map(|word| quote(word)).collect();
        words.join(between)
    };
    if cfg!(windows) {
        // Read as UTF-8, for a user name with other letters. `%` is doubled.
        let quoted = |text: &str| text.replace('%', "%%");
        return format!(
            "@echo off\r\nchcp 65001 >nul\r\nset \"REGENT_HOME={}\"\r\n{}\r\n",
            quoted(&home),
            each(&|word| format!("\"{}\"", quoted(word)), " ")
        );
    }
    if cfg!(target_os = "macos") {
        let safe = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;");
        return format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\n\
             <key>Label</key><string>ai.regent.gateway</string>\n\
             <key>ProgramArguments</key><array>{}</array>\n\
             <key>EnvironmentVariables</key><dict><key>REGENT_HOME</key><string>{}</string></dict>\n\
             <key>RunAtLoad</key><true/>\n</dict></plist>\n",
            each(&|word| format!("<string>{}</string>", safe(word)), ""),
            safe(&home)
        );
    }
    let quoted = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        "[Desktop Entry]\nType=Application\nName=Regent messaging\n\
         Exec=env \"REGENT_HOME={}\" {}\nTerminal=false\nNoDisplay=true\n",
        quoted(&home),
        each(&|word| format!("\"{}\"", quoted(word)), " ")
    )
}

#[must_use]
pub fn is_on(home: &Path) -> bool {
    place(home).is_some_and(|file| file.is_file())
}

/// Switches it on or off for `home`. `launcher` is the `regent` command of an
/// installation that keeps each version in a folder of its own: the program
/// beside this engine is gone after the next update, the command isn't.
pub fn set(home: &Path, on: bool, launcher: Option<&str>) -> Result<(), String> {
    let file = place(home).ok_or("your user folder could not be found")?;
    let failed = |e: std::io::Error| format!("{}: {e}", file.display());
    if !on {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(e)),
            _ => Ok(()),
        };
    }
    let command = match launcher {
        Some(launcher) => [launcher, "gateway", "start"].map(str::to_owned).to_vec(),
        None => {
            let program = super::launch::program();
            let program = program.ok_or(format!("{PROGRAM} was not found"))?;
            vec![program.display().to_string(), "start".to_owned()]
        }
    };
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    std::fs::write(&file, entry(&command, home)).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_home_has_an_entry_of_its_own() {
        let user = Path::new("/users/sam");
        let name = |home: &str| entry_name(Path::new(home), Some(user));
        assert_eq!(name("/users/sam/.regent"), "regent-gateway");
        let work = name("/users/sam/.regent-profiles/work");
        assert_eq!(work, "regent-gateway--users-sam--regent-profiles-work");
        assert_ne!(work, name("/users/sam/.regent-profiles/play"));
    }

    #[test]
    fn the_entry_starts_this_program_for_this_home() {
        let command = ["/opt/my regent/gw", "start"].map(str::to_owned);
        let text = entry(&command, Path::new("/data/100%/home"));
        assert!(text.contains("/opt/my regent/gw"), "{text}");
        assert!(text.contains("start"), "{text}");
        let home = if cfg!(windows) {
            "/data/100%%/home"
        } else {
            "/data/100%/home"
        };
        assert!(text.contains(home), "{text}");
    }
}
