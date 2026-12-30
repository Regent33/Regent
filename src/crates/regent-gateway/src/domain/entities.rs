/// One normalized inbound message from any platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageEvent {
    pub platform: String,
    pub chat_id: String,
    pub user_id: String,
    pub text: String,
    /// Nobody but the writer and Regent reads this chat.
    pub private: bool,
}

impl MessageEvent {
    /// Somebody sent something Regent can't open in this app. It is a turn all
    /// the same: a person who sends a picture must not get silence.
    #[must_use]
    pub fn unreadable(platform: &str, chat: &str, user: &str, what: &str, caption: &str) -> Self {
        let note = format!(
            "[The person sent {what}. You can't open it in this app: say so, and that they can \
             write it out instead.]"
        );
        Self {
            platform: platform.to_owned(),
            chat_id: chat.to_owned(),
            user_id: user.to_owned(),
            text: format!("{note}\n{caption}").trim().to_owned(),
            private: false,
        }
    }

    /// `platform:chat` — the key approvals and guards route on.
    #[must_use]
    pub fn chat_key(&self) -> String {
        format!("{}:{}", self.platform, self.chat_id)
    }

    /// `platform:user` — the key the auth policy evaluates.
    #[must_use]
    pub fn user_key(&self) -> String {
        format!("{}:{}", self.platform, self.user_id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundMessage {
    pub chat_id: String,
    pub text: String,
}

/// The conversation a message belongs to: the key the engine keeps a chat's
/// session, files and rights under. Never construct keys by hand.
#[must_use]
pub fn build_session_key(platform: &str, chat_id: &str) -> String {
    format!("{platform}:{chat_id}")
}

/// One slash command — a single registry feeds dispatch, help text, and
/// (later) CLI autocomplete, so surfaces can never drift (the
/// `COMMAND_REGISTRY` pattern).
#[derive(Debug, Clone, Copy)]
pub struct CommandDef {
    pub name: &'static str,
    pub description: &'static str,
    pub aliases: &'static [&'static str],
    /// May reach the runner while an agent is busy (the two-level guard
    /// bypass: stop/approve/deny must never be queued behind a turn).
    pub bypass_when_running: bool,
    /// Listed in `/help`, but carried out by the model in a normal turn: the
    /// runner passes the text on and `regent_agent::rewrite_command` expands it.
    pub model_turn: bool,
    /// Decides something for the owner, so a guest can't use it.
    pub operator_only: bool,
}

pub const COMMAND_REGISTRY: &[CommandDef] = &[
    CommandDef {
        name: "help",
        description: "List available commands.",
        aliases: &[],
        bypass_when_running: false,
        model_turn: false,
        operator_only: false,
    },
    CommandDef {
        name: "new",
        description: "Start a fresh conversation.",
        aliases: &["reset"],
        bypass_when_running: false,
        model_turn: false,
        operator_only: false,
    },
    CommandDef {
        name: "stop",
        description: "Interrupt the running turn.",
        aliases: &[],
        bypass_when_running: true,
        model_turn: false,
        operator_only: false,
    },
    CommandDef {
        name: "approve",
        description: "Approve the pending dangerous action.",
        aliases: &[],
        bypass_when_running: true,
        model_turn: false,
        operator_only: true,
    },
    CommandDef {
        name: "deny",
        description: "Deny the pending dangerous action.",
        aliases: &[],
        bypass_when_running: true,
        model_turn: false,
        operator_only: false,
    },
    CommandDef {
        name: "pair",
        description: "Let someone in: /pair for a guest, /pair operator for your own rights.",
        aliases: &[],
        bypass_when_running: false,
        model_turn: false,
        operator_only: true,
    },
    CommandDef {
        name: "auto",
        description: "Auto mode: /auto on|off — act without asking for approval.",
        aliases: &[],
        bypass_when_running: false,
        model_turn: false,
        operator_only: true,
    },
    CommandDef {
        name: "create",
        description: "Make a motion, mockup or prototype: /create <brief>.",
        aliases: &[],
        bypass_when_running: false,
        model_turn: true,
        operator_only: false,
    },
    // `/learn` and `/init` are Desktop and CLI commands only (lead review I4).
];

/// Resolves `/name args` (or an alias) to its definition + argument rest.
#[must_use]
pub fn resolve_command(text: &str) -> Option<(&'static CommandDef, &str)> {
    let rest = text.strip_prefix('/')?;
    let (name, args) = rest.split_once(' ').unwrap_or((rest, ""));
    COMMAND_REGISTRY
        .iter()
        .find(|def| def.name == name || def.aliases.contains(&name))
        .map(|def| (def, args.trim()))
}

#[must_use]
pub fn render_help() -> String {
    let mut out = String::from("Commands:\n");
    for def in COMMAND_REGISTRY {
        out.push_str(&format!("/{} — {}\n", def.name, def.description));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_resolution_handles_aliases_args_and_unknowns() {
        let (def, args) = resolve_command("/stop").unwrap();
        assert_eq!(def.name, "stop");
        assert!(def.bypass_when_running);
        assert_eq!(args, "");

        let (def, args) = resolve_command("/reset please").unwrap();
        assert_eq!(def.name, "new");
        assert_eq!(args, "please");

        assert!(resolve_command("/unknown").is_none());
        assert!(resolve_command("plain text").is_none());
    }

    #[test]
    fn help_is_generated_from_the_registry() {
        let help = render_help();
        for def in COMMAND_REGISTRY {
            assert!(help.contains(def.name), "help must list /{}", def.name);
        }
    }

    #[test]
    fn a_guest_cant_decide_for_the_owner() {
        let only: Vec<_> = COMMAND_REGISTRY
            .iter()
            .filter(|def| def.operator_only)
            .map(|def| def.name)
            .collect();
        assert_eq!(only, ["approve", "pair", "auto"]);
    }

    #[test]
    fn session_key_format_is_stable() {
        assert_eq!(build_session_key("telegram", "42"), "telegram:42");
    }

    #[test]
    fn model_commands_are_listed_and_left_to_the_model() {
        let (def, _) = resolve_command("/create x").unwrap();
        assert!(def.model_turn, "/create is a turn, not a runner command");
        assert!(render_help().contains("/create "));
        assert!(!resolve_command("/stop").unwrap().0.model_turn);
    }

    /// Lead review I4: `/learn` and `/init` are Desktop and CLI commands. A
    /// chat platform neither lists them nor treats them as commands; the text
    /// reaches the model as plain words.
    #[test]
    fn learn_and_init_are_not_chat_platform_commands() {
        for name in ["learn", "init"] {
            assert!(resolve_command(&format!("/{name} x")).is_none(), "/{name}");
            assert!(!render_help().contains(&format!("/{name} ")), "/{name}");
        }
    }
}
