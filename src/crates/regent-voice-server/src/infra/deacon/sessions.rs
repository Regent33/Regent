//! The call sessions this voice server owns, one per caller: Butler, Regent
//! anywhere, a browser call page. A caller names its own in each request, so
//! one never interrupts or talks into another's conversation. Callers that
//! name none share one fallback session of their own, never a named one.
//! Split from `deacon.rs` (file-size rule).

use super::*;

impl DeaconRpc {
    /// The fallback session, for callers that name none; created on first use.
    pub async fn ensure_session(&self) -> Option<String> {
        let mut session = self.session.lock().await;
        if session.is_none() {
            *session = self
                .create_session(json!({
                    "conversation_key": VOICE_CONVERSATION_KEY,
                    "capabilities": QUESTION_CAPABILITY,
                }))
                .await;
        }
        session.clone()
    }

    /// Start a session for one caller (a Butler opening, a Regent anywhere
    /// session, a call page). Unkeyed: the voice server outlives each opening,
    /// and a permanent key collapsed them into one stale rail row. Nobody
    /// else is touched. This used to interrupt the previous caller and take
    /// over its session, so opening the CLI's call page cut Butler off mid
    /// answer and both talked into one conversation (2026-10-19).
    pub async fn begin_session(&self) -> Option<String> {
        self.create_session(json!({"capabilities": QUESTION_CAPABILITY}))
            .await
    }

    /// The session a request belongs to: the one it names, when this server
    /// started it, else the fallback. `None` for a name it didn't start: the
    /// voice server never drives a conversation that isn't a call's.
    pub async fn caller_session(&self, named: Option<&str>) -> Option<String> {
        match named {
            Some(sid) => self.own.lock().await.contains(sid).then(|| sid.to_owned()),
            None => self.ensure_session().await,
        }
    }

    async fn create_session(&self, params: Value) -> Option<String> {
        let response = self
            .call("session.create", params, Duration::from_secs(30))
            .await?;
        let sid = response
            .get("result")?
            .get("session_id")?
            .as_str()?
            .to_owned();
        self.own.lock().await.insert(sid.clone());
        Some(sid)
    }

    /// Do `text` at once when it is a command that needs no model ("scroll
    /// down"), and return what to show. `None`: nothing happened, or an older
    /// engine that has no such call.
    pub async fn instant(&self, session: Option<&str>, text: &str) -> Option<String> {
        let sid = self.caller_session(session).await?;
        let params = json!({"session_id": sid, "text": text});
        let reply = self
            .call("turn.instant", params, Duration::from_secs(10))
            .await?;
        Some(reply.get("result")?.get("done")?.as_str()?.to_owned())
    }

    /// Do what the words so far already ask for, while the caller is still
    /// talking. Whether it was done, and whether asking again can help.
    pub async fn ahead(&self, session: &str, so_far: &str) -> (bool, bool) {
        let params = json!({"session_id": session, "text": so_far});
        let reply = self
            .call("turn.ahead", params, Duration::from_secs(10))
            .await;
        let is = |key: &str| reply.as_ref().is_some_and(|r| r["result"][key] == true);
        (is("done"), is("again"))
    }

    /// Ask the model with what may be the caller's last words. The answer's
    /// words as they come, to make ready and not to say. `None`: not asked.
    pub async fn head_start(
        &self,
        session: &str,
        text: &str,
    ) -> Option<mpsc::UnboundedReceiver<Option<String>>> {
        // It would be asked without the file the question is about.
        if self.has_files(session) {
            return None;
        }
        let id = self.next_id().unsigned_abs();
        let (tx, words) = mpsc::unbounded_channel();
        *self.ahead.lock().unwrap() = Some((id, tx));
        let params = json!({"session_id": session, "text": text, "id": id});
        let reply = self
            .call("turn.head_start", params, Duration::from_secs(2))
            .await?;
        (reply["result"]["asked"] == true).then_some(words)
    }

    /// A live voice model answered `said` with `reply` by itself: this
    /// session's conversation keeps both.
    pub async fn record(&self, session: &str, said: &str, reply: &str) {
        let params = json!({"session_id": session, "text": said, "reply": reply});
        self.call("turn.record", params, Duration::from_secs(10))
            .await;
    }

    /// Hand a typed questionnaire answer back to `session`'s paused turn.
    /// Called by `/call/answer` when the caller taps a card. The answer to
    /// "should I remember this?" has no turn to go back to: it is carried out.
    pub async fn answer_question(&self, session: &str, answer: Value) -> bool {
        if let Some(done) = self.keep(&answer).await {
            return done;
        }
        self.call(
            "question.respond",
            json!({"session_id": session, "answer": answer}),
            Duration::from_secs(10),
        )
        .await
        .and_then(|r| r.get("result")?.get("resolved")?.as_bool())
        .unwrap_or(false)
    }
}

#[cfg(test)]
#[path = "tests/sessions.rs"]
mod tests;
