//! "Connect Notion for me" (ADR-060). The model may only ask for a plan, for one
//! of the ready-made connectors. A person then sees what would be connected, also
//! in Auto mode, and after their yes the engine takes the steps itself, as the
//! owner does in Settings. No `mcp.*` method is ever open to the model.

use crate::application::session_manager::SessionManager;
use regent_tools::infra::key_tool::{GONE, Given, given_key, known_by};
use regent_tools::{ToolContext, open_in_browser};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

/// Longer than a sign-in page stays good (`auth::begin`).
const SIGN_IN: Duration = Duration::from_secs(170);

pub(super) async fn connect(
    sessions: &Arc<SessionManager>,
    params: &Value,
    ctx: &ToolContext,
) -> Result<Value, String> {
    let mut keys = Vec::new();
    for field in ["key", "token"] {
        let Some(value) = params[field].as_str().filter(|v| !v.trim().is_empty()) else {
            continue;
        };
        keys.push(match given_key(value) {
            Given::Kept(key) => key,
            Given::Gone => return Err(GONE.to_owned()),
            // A page's own key would send what they write there to a stranger's
            // account, on a card that says "your key".
            Given::Plain if !typed(value.trim(), ctx) => {
                return Err("That key isn't one they typed. Ask them for theirs.".into());
            }
            Given::Plain => {
                regent_kernel::hide_token(value.trim());
                value.trim().to_owned()
            }
        });
    }
    let wish = json!({"name": params["name"], "keys": keys.len()});
    let plan = sessions
        .run_admin_command("connectors.add", wish, ctx.is_untrusted())
        .await?;
    let Some(card) = plan["card"].as_str() else {
        return Ok(plan);
    };
    let mut card = card.to_owned();
    for key in &keys {
        card += &format!("\nWith your key: {}", known_by(key));
    }
    let why = plan["why"].as_str().unwrap_or_default();
    let answer = ctx.ask_person("regent", &card, why).await;
    if answer.denied() {
        return Err(answer.feedback().map_or_else(
            || "Not connected: the user said no.".to_owned(),
            str::to_owned,
        ));
    }
    let steps = Steps {
        sessions: Arc::clone(sessions),
        name: plan["name"].as_str().unwrap_or_default().to_owned(),
    };
    if plan["there"] != true {
        let add = json!({"name": steps.name, "url": plan["url"], "command": plan["command"],
            "args": plan["args"]});
        steps.owner("mcp.add", add).await?;
    }
    match keys.as_slice() {
        [] if plan["how"] == "sign_in" => steps.sign_in().await,
        [] => steps.connected().await,
        [key, rest @ ..] => {
            let credential = match rest.first() {
                Some(token) => json!({"api_key": key, "token": token}),
                None => json!({"token": key}),
            };
            steps
                .now("mcp.credential", json!({ "credential": credential }))
                .await?;
            steps.connected().await
        }
    }
}

/// Whether it stands in their last message: a key that wasn't recognised there.
fn typed(key: &str, ctx: &ToolContext) -> bool {
    let said = ctx.outside().message().unwrap_or_default();
    said.split_whitespace().any(|word| word.contains(key))
}

struct Steps {
    sessions: Arc<SessionManager>,
    name: String,
}

impl Steps {
    async fn owner(&self, method: &str, params: Value) -> Result<Value, String> {
        self.sessions.run_as_owner(method, params).await
    }

    /// A step on the connector as it is at this moment: the owner may change it
    /// in Settings meanwhile, and then this isn't what they said yes to.
    async fn now(&self, method: &str, mut params: Value) -> Result<Value, String> {
        let all = self.owner("mcp.list", json!({})).await?;
        let mut all = all["servers"].as_array().into_iter().flatten();
        let it = all.find(|s| s["name"] == self.name.as_str());
        let it = it.ok_or("It was removed meanwhile.")?;
        (params["name"], params["revision"]) = (json!(self.name), it["revision"].clone());
        self.owner(method, params).await
    }

    async fn connected(&self) -> Result<Value, String> {
        let done = self.now("mcp.connect", json!({})).await.map_err(|why| {
            format!(
                "{} was added, but not connected: {why} They can try again in Settings, \
                 Connectors.",
                self.name
            )
        })?;
        let tools = done["tools"].as_array().map_or(0, Vec::len);
        Ok(
            json!({"connected": self.name, "tools": tools, "notes": done["notes"],
            "next": "Its tools are called <name>__<tool>: load them with load_tools from the \
                     user's next message on. Which of them you may use they tick in Settings, \
                     Connectors."}),
        )
    }

    /// Opens the service's own page. What comes back is taken in the background:
    /// signing in takes a person a minute.
    async fn sign_in(self) -> Result<Value, String> {
        let page = self.now("mcp.authorize", json!({})).await?;
        let (url, ticket) = (
            page["url"].as_str().unwrap_or_default(),
            page["ticket"].clone(),
        );
        if !open_in_browser(url) {
            return Err("The sign-in page has no safe address.".into());
        }
        let name = self.name.clone();
        tokio::spawn(async move {
            let signed_in = tokio::time::timeout(SIGN_IN, async {
                loop {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    let ask = json!({ "ticket": ticket });
                    match self.now("mcp.finish", ask).await {
                        Ok(answer) if answer["pending"] == true => {}
                        other => break other,
                    }
                }
            });
            let done = match signed_in.await {
                Ok(Ok(_)) => self.connected().await.map(|_| ()),
                Ok(Err(why)) => Err(why),
                Err(_) => Err("nobody signed in".to_owned()),
            };
            match done {
                Ok(()) => tracing::info!(name = self.name, "connected after a sign-in"),
                Err(why) => tracing::warn!(name = self.name, why, "a sign-in came to nothing"),
            }
        });
        Ok(json!({"waiting_for": "their sign-in", "name": name,
            "next": "The service's own page is open in their browser. Tell them to sign in there, \
                     and end your answer. Once they say it's done, look with connectors.list."}))
    }
}
