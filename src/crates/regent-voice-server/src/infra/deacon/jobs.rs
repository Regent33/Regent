//! The background jobs that the calls of this server began. Their news went to
//! nobody: a caller heard of a job that had stopped a quarter of an hour ago
//! only when they spoke again (owner, 2026-12-29).

use super::*;

impl DeaconRpc {
    /// Each job that is at work, or ended and wasn't told yet: what it is doing,
    /// and the question it waits on, if any.
    pub async fn jobs(&self) -> Vec<Value> {
        let reply = self
            .call("job.list", json!({}), Duration::from_secs(3))
            .await;
        let own = self.own.lock().await;
        let ours = |job: &&Value| {
            let from = job["parent_session_id"].as_str();
            from.is_some_and(|sid| own.contains(sid))
        };
        let rows = reply.as_ref().and_then(|r| r["result"].as_array());
        let ours = rows.into_iter().flatten().filter(ours);
        ours.map(|job| {
            json!({
                "id": job["id"], "label": job["label"], "state": job["state"],
                "step": job["step"], "doing": job["last_activity"],
                "paused": job["paused"], "question": job["asks"]["questionnaire"],
            })
        })
        .collect()
    }
}
