//! "Should I remember this?" on a call. A save that may not be the owner's own
//! words waits (ADR-051); the call asks about it once its answer is over, and
//! what they say or tap decides it. The model never does.

use super::*;

/// The id of the one question in such a card, for the answer that comes back.
pub const KEEP: &str = "remember";

impl DeaconRpc {
    /// What `session` wants to remember and hasn't asked about, the newest, as
    /// the App's line: `{"keep": {"id": …, "content": …}}`.
    pub(super) async fn to_keep(&self, session: &str) -> Option<Value> {
        let rows = self
            .call("memory.pending", json!({}), Duration::from_secs(3))
            .await?;
        let row = rows["result"]
            .as_array()?
            .iter()
            .filter(|row| row["session_id"] == session)
            .max_by(|a, b| {
                let at = |row: &Value| row["created_at"].as_f64().unwrap_or_default();
                at(a).total_cmp(&at(b))
            })?;
        let content = row["content"].as_str().filter(|c| !c.trim().is_empty())?;
        Some(json!({"keep": {"id": row["id"].as_str()?, "content": content}}))
    }

    /// Carries out the answer to such a card. `None`: it is another card's.
    /// `Some(false)`: it couldn't be saved, or it was decided elsewhere.
    pub(super) async fn keep(&self, answer: &Value) -> Option<bool> {
        let given = answer["answers"].get(0).filter(|a| a[0] == KEEP)?;
        let yes = given[1]["yes"].as_bool()?;
        let method = match yes {
            true => "memory.approve",
            false => "memory.reject",
        };
        let id = answer["questionnaire_id"].as_str()?;
        let reply = self
            .call(method, json!({"id": id}), Duration::from_secs(10))
            .await;
        let done = |r: Value| {
            r.get("result")
                .is_some_and(|r| !yes || r["approved"] == true)
        };
        Some(reply.is_some_and(done))
    }
}
