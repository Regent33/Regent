//! Dangerous-command detection (ports the `DANGEROUS_PATTERNS`
//! concept): a match never blocks outright — it routes the command through
//! the human approval gate. Enforced below the model, not by prompt text.

use regex::RegexSet;
use std::sync::OnceLock;

const PATTERNS: &[(&str, &str)] = &[
    (
        r"(?i)\brm\s+(-[a-z]*[rf][a-z]*\s+)+",
        "recursive/forced file deletion",
    ),
    // In any spelling: `ri src -r -fo`, `rd /s old`, and a list piped into it.
    (
        r"(?i)\b(remove-item|del|erase|rd|rmdir|ri|rm)\b[^\n]*(\s-r(e(c(u(r(se?)?)?)?)?)?\b|/s\b)|\s-r(ecurse)?\b[^\n]*\|\s*(remove-item|del|erase|rd|ri|rm)\b|\bfind\b[^\n|;]*\s-delete\b|\bxargs\b[^\n]*\brm\b",
        "recursive deletion",
    ),
    // `del /q src\*.ts` took every source file, and nobody was asked (blind
    // test, 2026-12-30). One named file goes unasked: a copy of it is kept.
    (
        r"(?im)(^|[;&|({\n]|\bcmd(\.exe)?\s+/[ck]\s)\s*(del|erase|rm|unlink|remove-item|ri)\s[^\n;&|]*[*?]",
        "deletes every file that fits a pattern",
    ),
    (r"(?i)\bmkfs(\.|\s)", "filesystem format"),
    (r"(?i)\bformat\s+[a-z]:", "drive format (Windows)"),
    (r"(?i)\bdd\s+.*\bof=/dev/", "raw device overwrite"),
    (
        r"(?i)\b(drop\s+(table|database)|truncate\s+table)\b",
        "destructive SQL",
    ),
    (r"(?i)>\s*/etc/", "system config overwrite"),
    (
        r"(?i)\b(curl|wget|irm|iwr|invoke-(webrequest|restmethod))\b[^;\n]*\|\s*(sudo\s+)?(/\S*/)?((ba|z|da|k|fi)?sh|python[\d.]*|perl|ruby|node|php|iex|invoke-expression|pwsh|powershell)\b",
        "piping a download into a shell",
    ),
    (
        r"(?i)\b(iex|invoke-expression)\b.*(\birm\b|\biwr\b|invoke-(webrequest|restmethod)|download(string|file|data))|\b((ba|z)?sh|eval|source)\b[^\n]*[<$]\(\s*(curl|wget)\b",
        "running a download as a script",
    ),
    (
        r"(?i)\b(powershell|pwsh)(\.exe)?\b[^\n]*\s-e(nc?|ncodedcommand)?\s+[a-z0-9+/=]{16,}|\b(base64|openssl|xxd)\b[^\n]*\|\s*(ba|z|da)?sh\b",
        "runs a command hidden in encoded text",
    ),
    // What outlives the chat: it starts again by itself, or lets someone in.
    (
        r"(?i)\bschtasks(\.exe)?\s+/(create|change)|\b(register|set)-scheduledtask\b|\bnew-service\b|\bsc(\.exe)?\s+(create|config)\b|\bcrontab\s+(-e\b|-r\b|-\s*$|[^-\s])|\bsystemctl\s+(--user\s+)?enable\b|\blaunchctl\s+(load|bootstrap|submit)\b|currentversion\\+run|start menu\\+programs\\+startup",
        "makes something start by itself",
    ),
    (
        r"(?i)(>|\b(tee|add-content|set-content|out-file|cp|mv|copy|move|copy-item|move-item|ln|new-item)\b)[^\n;|&]*(\.git[\\/]+hooks|\.(bash|zsh)(rc|_profile|env)\b|\.profile\b|\$profile\b|authorized_keys|\.ssh[\\/]+config)|core\.hookspath",
        "changes a file that runs by itself or lets someone in",
    ),
    (
        r"(?i)\b(set|add)-mppreference\b|\bnetsh\s+(advfirewall|firewall)\s+(set|add|delete)\b|\bset-netfirewallprofile\b|\bufw\s+disable\b|\bsetenforce\s+0|\bnet1?(\.exe)?\s+(user|localgroup)\b[^\n]*/add\b",
        "turns off a protection of this computer or adds an account",
    ),
    (r":\(\)\s*\{.*\}\s*;?\s*:", "fork bomb"),
    (r"(?i)\b(shutdown|reboot)\b", "system shutdown/reboot"),
    (r"(?i)\bgit\s+push\s+.*--force", "git force push"),
    // Work that git cannot give back (blind audit 2026-10-17). Everyday git
    // next to each (`checkout -b`, `push -u`, `clean -n`, `restore --staged`,
    // `branch -d`) does not match.
    (r"(?i)\bgit\s+push\b.*\s-[a-z]*f[a-z]*\b", "git force push"),
    (
        r"(?i)\bgit\s+reset\b.*--hard\b",
        "discards uncommitted work (git reset --hard)",
    ),
    (
        r"(?i)\bgit\s+clean\b.*(\s-[a-z]*f|--force)",
        "deletes untracked files (git clean)",
    ),
    (
        r"(?i)\bgit\s+checkout\b(.*\s--(\s|$)|\s+\.(\s|$))",
        "discards uncommitted changes (git checkout --)",
    ),
    (
        r"(?i)\bgit\s+restore\s+(-W\b|--worktree\b|[^-\s])",
        "discards uncommitted changes (git restore)",
    ),
    (r"\bgit\s+branch\b.*\s-D\b", "deletes an unmerged branch"),
    (
        r"(?i)\bgit\s+stash\s+(drop|clear)\b",
        "throws away stashed work",
    ),
    // Out for everyone under a version number, and nobody can take that back.
    (
        r"(?i)\b(npm|pnpm|yarn(\s+npm)?|bun|cargo|uv|poetry|flit|hatch|vsce|ovsx|lerna)(\s+[-+]\S+(\s+[^-\s]\S*)?)*\s+publish\b|\btwine\s+upload\b|\bgem\s+push\b|\bnuget\s+push\b|\bgh\s+release\s+create\b",
        "publishes it for everyone",
    ),
    // Raising privilege, as the command word (`echo use sudo` is not one).
    (
        r"(?im)(^|[;&|\n(])\s*(sudo|runas(\.exe)?)\s|-verb\s+runas\b",
        "runs with administrator rights",
    ),
    (
        r"(?i)\b(chmod|chown)\s+(-[a-z]*r[a-z]*|--recursive)\b",
        "changes permissions recursively",
    ),
    // ADR-048: owner-only settings must not change behind the owner's back.
    // The offline config writer and the CLI's settings/keys commands run as
    // the owner, so reaching them from the agent's shell asks first. Best
    // effort, like every pattern here: an encoded command evades any regex.
    // Sessions whose input comes from outside users get no local shell at all.
    // The terminal refuses `regent` as a command word outright; these catch
    // what that word check cannot see (critic round 3): an owner-level
    // subcommand after flags (`regent -p work providers add`), the CLI run
    // through a launcher, and the deacon run through `cargo run`.
    (
        r#"(?i)(\bregent-deacon(\.exe)?["']?|\$env:REGENT_DEACON_PATH|\$REGENT_DEACON_PATH)\s+config\b|\bregent(\.exe)?["']?\s+(?:-{1,2}[\w-]+(?:\s+[^\s-][^\s"']*)?\s+)*(config|keys|gatekeeper|providers|persona|soul|profile|space|auth|auto|security|migrate|update|mcp|setup)\b"#,
        "changes Regent's own settings or keys",
    ),
    (
        r#"(?i)\b(cmd(\.exe)?\s+/[ck]|start-process|start|powershell(\.exe)?|pwsh(\.exe)?|bash|wsl)\b[^\n]*?\bregent(\.exe)?["']?(\s|$)"#,
        "runs the Regent CLI through another shell",
    ),
    (
        r"(?i)\bcargo\s+run\b[^\n]*\bregent-deacon\b",
        "runs Regent's own deacon, which can change any setting",
    ),
    // A bare deacon reads JSON-RPC on stdin as the owner, so RUNNING one is
    // the same reach as `config set` (critic round 2). Gated when it is the
    // command word (segment start, after a pipe, `cmd /c`, `Start-Process`),
    // quoted or not, any path; naming it (`cargo build -p regent-deacon`)
    // is not. The variable that points at it only ever exists to run it.
    (
        r#"(?im)(?:^|[;&|\n(]|\bcmd(?:\.exe)?\s+/[ck]\s|\bstart-process\s|\bstart\s)\s*(?:&\s*)?(?:"(?:[^"\n]*[\\/])?regent-deacon(?:\.exe)?"|'(?:[^'\n]*[\\/])?regent-deacon(?:\.exe)?'|(?:[^\s"';&|<>]*[\\/])?regent-deacon(?:\.exe)?)(?:\s|$|[<>|;&)])|\$env:REGENT_DEACON_PATH|\$\{?REGENT_DEACON_PATH|%REGENT_DEACON_PATH%"#,
        "runs Regent's own deacon, which can change any setting",
    ),
    // What a breached agent goes for next: the logins Windows, macOS, Linux, git
    // and GitHub keep for this user, which the sandbox can't hide.
    (
        r"(?i)\bcmdkey\b|\bcred(read|enumerate)[aw]?\b|\bpasswordvault\b|\bprotecteddata\b|\bcryptunprotectdata\b|\bgit\s+credential(-manager)?\s+(fill|get)\b|\bgh\s+auth\s+token\b|\bfind-(generic|internet)-password\b|\bsecret-tool\s+(lookup|search)\b",
        "reads logins that are saved on this computer",
    ),
    // Regent's own config.yaml and .env (keys): reading leaks secrets into
    // the transcript, writing changes owner-only settings.
    (
        r"(?is)(\.regent\b|REGENT_HOME).*(config\.ya?ml|\.env\b)",
        "reads or changes Regent's own settings or keys",
    ),
];

fn pattern_set() -> &'static RegexSet {
    static SET: OnceLock<RegexSet> = OnceLock::new();
    SET.get_or_init(|| {
        RegexSet::new(PATTERNS.iter().map(|(p, _)| *p)).expect("dangerous patterns compile")
    })
}

/// Returns the human-readable reason when `command` matches a dangerous
/// pattern, or `None` when it looks safe. Looked at twice: as written, and as
/// a shell reads it, where `r\m`, `cu^rl` and `r''m` are plain words again.
#[must_use]
pub fn detect_dangerous_command(command: &str) -> Option<&'static str> {
    let found = |text: &str| pattern_set().matches(text).iter().next();
    found(command)
        .or_else(|| found(&as_the_shell_reads_it(command)))
        .map(|index| PATTERNS[index].1)
}

pub(super) fn as_the_shell_reads_it(command: &str) -> String {
    command
        .replace("\\\n", " ")
        .replace("${IFS}", " ")
        .replace("$IFS", " ")
        .chars()
        .filter(|c| !matches!(c, '\\' | '\'' | '"' | '^' | '`'))
        .filter(|c| !regent_kernel::is_invisible_or_control(*c))
        .collect()
}

#[cfg(test)]
#[path = "tests/guard.rs"]
mod tests;
