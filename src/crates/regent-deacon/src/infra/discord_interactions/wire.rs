//! What Discord sends for a slash command.

use serde_json::Value;

pub(super) struct Command {
    pub text: String,
    pub channel: String,
    /// Discord user id (guild: `member.user.id`; DM: `user.id`) — the identity
    /// the auth policy evaluates as `discord:<user_id>`.
    pub user_id: String,
    pub application_id: String,
    pub token: String,
    /// Discord's number for this command.
    pub id: String,
    /// Not on a server, and not in a chat of several people.
    pub private: bool,
}

pub(super) enum Interaction {
    Ping,
    Command(Command),
    Other,
}

pub(super) fn parse(body: &[u8]) -> Option<Interaction> {
    let value: Value = serde_json::from_slice(body).ok()?;
    match value.get("type").and_then(Value::as_u64) {
        Some(1) => Some(Interaction::Ping),
        Some(2) => {
            let application_id = value
                .get("application_id")
                .and_then(Value::as_str)?
                .to_owned();
            let token = value.get("token").and_then(Value::as_str)?.to_owned();
            let channel = value
                .get("channel_id")
                .or_else(|| value.pointer("/channel/id"))
                .and_then(Value::as_str)
                .unwrap_or(&application_id)
                .to_owned();
            // Prefer the first string option value (e.g. `/ask question:…`),
            // else the command itself (Discord sends `/stop` as `stop`).
            let user_id = value
                .pointer("/member/user/id")
                .or_else(|| value.pointer("/user/id"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let data = value.get("data");
            let text = data
                .and_then(|d| d.get("options"))
                .and_then(Value::as_array)
                .and_then(|opts| {
                    opts.iter()
                        .find_map(|o| o.get("value").and_then(Value::as_str))
                })
                .map(ToOwned::to_owned)
                .or_else(|| Some(format!("/{}", data?.get("name")?.as_str()?)))?;
            let server = value.get("guild_id").is_some_and(|id| !id.is_null());
            let several = value.get("context").and_then(Value::as_u64) == Some(2);
            let id = value.get("id").and_then(Value::as_str).unwrap_or(&token);
            Some(Interaction::Command(Command {
                id: id.to_owned(),
                private: !server && !several && value.get("member").is_none(),
                text,
                channel,
                user_id,
                application_id,
                token,
            }))
        }
        _ => Some(Interaction::Other),
    }
}
