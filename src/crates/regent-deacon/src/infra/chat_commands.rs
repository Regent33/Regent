//! Regent's own commands (`/help`, `/stop`, `/new`, `/pair`) in the chats that
//! come in over HTTP: webhooks and Discord interactions. The chat gateway's
//! runner answers the same ones for Telegram and Discord's bot.

use crate::infra::http_listener::ChatService;
use regent_gateway::{
    AuthPolicy, Role, auto_command, operators_only, pair, render_help, resolve_command, turn_reply,
};

const IN_THE_APP: &str =
    "/approve, /deny and /auto don't work in this chat: use the Regent App on its computer.";

/// The answer when `text` is a command; `None` when it is a message for a turn.
/// `private`: nobody else reads what is said in `conversation`.
pub(crate) async fn command(
    service: &dyn ChatService,
    auth: &AuthPolicy,
    role: Role,
    user_key: &str,
    (conversation, private): (&str, bool),
    text: &str,
) -> Option<String> {
    let text = text.trim();
    // Slack takes "/approve" for a command of its own and sends nothing, so the
    // word alone answers too. When nothing was asked it is a word like others.
    for (word, yes) in [("approve", true), ("deny", false)] {
        let may = role == Role::Operator || !yes;
        if text.eq_ignore_ascii_case(word) && may && service.decide(conversation, yes) {
            return Some(decided(yes).to_owned());
        }
    }
    let here = service.asks_there(conversation);
    let (command, args) = resolve_command(text).filter(|(c, _)| !c.model_turn)?;
    if command.operator_only && role != Role::Operator {
        return Some(operators_only(user_key));
    }
    Some(match command.name {
        "help" if here => render_help(),
        "help" => format!("{}{IN_THE_APP}", render_help()),
        "approve" | "deny" if here => {
            let yes = command.name == "approve";
            match service.decide(conversation, yes) {
                true => decided(yes).to_owned(),
                false => "No approval is pending.".to_owned(),
            }
        }
        "auto" if here => auto_command(args).to_owned(),
        "pair" => pair(auth, args, private),
        "stop" if service.stop(conversation).await => "🛑 Stopping.".to_owned(),
        "stop" => "Nothing is running.".to_owned(),
        "new" => turn_reply(
            (service.start_over(conversation).await)
                .map(|()| "🆕 Fresh session started.".to_owned()),
        ),
        _ => IN_THE_APP.to_owned(),
    })
}

fn decided(yes: bool) -> &'static str {
    match yes {
        true => "Approved — continuing.",
        false => "Denied.",
    }
}

#[cfg(test)]
#[path = "tests/chat_commands.rs"]
mod tests;
