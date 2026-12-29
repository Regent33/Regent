//! Regent's own program in a command: the agent is the running engine, and its
//! keys are the owner's. Split from `terminal.rs` (file-size rule).

/// `regent keys unlock`, `regent-deacon config keys unlock`, in any shell, and
/// the programs that print Regent's master key on Linux and macOS.
pub(super) fn unlocks_the_keys(command: &str) -> bool {
    let words = command.to_lowercase().replace(['"', '\'', ',', '^'], " ");
    let words: Vec<&str> = words.split_whitespace().collect();
    let names = |any: [&str; 2]| {
        words
            .iter()
            .any(|w| any.iter().any(|name| w.contains(name)))
    };
    // These two print every entry, without naming Regent.
    if names(["dump-keychain", "kwallet-query"]) {
        return true;
    }
    names(["regent", "key-file-master-key"])
        && (words.windows(2).any(|w| w == ["keys", "unlock"])
            || names(["secret-tool", "find-generic-password"]))
}

/// Whether `command` invokes the `regent` CLI — as the first word of the command
/// or of any `&&`/`||`/`|`/`;`/newline-separated segment. The agent is the deacon,
/// so this would deadlock a second deacon on the shared store; we short-circuit it.
pub(super) fn invokes_regent_cli(command: &str) -> bool {
    command
        .split([';', '\n', '|', '&'])
        .map(str::trim)
        .filter_map(|seg| seg.split_whitespace().next())
        .any(|first| {
            let token = first.trim_matches(|c| c == '"' || c == '\'');
            let name = token.rsplit(['/', '\\']).next().unwrap_or(token);
            name.eq_ignore_ascii_case("regent") || name.eq_ignore_ascii_case("regent.exe")
        })
}

/// `regent` subcommands the CLI dispatches WITHOUT a deacon client, so running
/// them cannot spawn a second deacon or touch the shared store — the only
/// reason [`invokes_regent_cli`] blocks the CLI at all.
///
/// `gateway` is here because "set up Telegram for me" is a thing users ask,
/// and it is pure work the agent can do: it upserts `$REGENT_HOME/.env` and
/// spawns the separate gateway binary (`router.ts` → `gatewayCommand`, no
/// `withClient`). Anything needing the deacon stays blocked. Interactive
/// commands (`setup`, `chat`) must never be added — they would hang on stdin.
const DEACON_FREE: &[&str] = &["gateway"];

pub(super) fn is_deacon_free_regent_command(command: &str) -> bool {
    // Every segment must be safe — `regent gateway status && regent chat`
    // is still a blocked command.
    command
        .split([';', '\n', '|', '&'])
        .map(str::trim)
        .filter(|seg| !seg.is_empty())
        .all(|seg| {
            let mut words = seg.split_whitespace();
            let Some(first) = words.next() else {
                return true;
            };
            let token = first.trim_matches(|c| c == '"' || c == '\'');
            let name = token.rsplit(['/', '\\']).next().unwrap_or(token);
            if !(name.eq_ignore_ascii_case("regent") || name.eq_ignore_ascii_case("regent.exe")) {
                return true; // not a regent call at all
            }
            // Skip global flags to find the real subcommand — including the
            // VALUE of `--space work`, which is not itself a subcommand.
            let mut skip_value = false;
            let sub = words.find(|w| {
                if std::mem::take(&mut skip_value) {
                    return false;
                }
                if w.starts_with('-') {
                    skip_value = matches!(*w, "-p" | "--profile" | "--space");
                    return false;
                }
                true
            });
            sub.is_some_and(|s| DEACON_FREE.contains(&s.to_ascii_lowercase().as_str()))
        })
}
