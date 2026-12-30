//! How chats come to rest: what idle ones still have to learn from, every
//! turn stopped at once, and the last steps before the engine closes.

use super::SessionManager;
use std::sync::Arc;
use std::time::Duration;

impl SessionManager {
    /// Learn from conversations the user has walked away from.
    ///
    /// The background reviewer only fires once a session accumulates
    /// `min_new_messages` (8), and until now the ONLY thing that flushed a
    /// session below that gate was `drain()` on full process shutdown. A
    /// desktop app that stays open for days therefore never learned from short
    /// chats at all — the common case. This sweeps sessions idle for
    /// `IDLE_REVIEW_AFTER_SECS` and flushes their tail.
    ///
    /// Deliberately server-side rather than a client "session ended" signal:
    /// CLI, Desktop, and the platform gateways would each have to send one,
    /// and none of them can say when a conversation is truly over anyway.
    /// Idleness is the honest proxy, and it works for every surface at once.
    ///
    /// Returns how many sessions were flushed (for logging and tests).
    pub async fn sweep_idle_reviews(&self) -> usize {
        let now = super::now_epoch();
        let candidates: Vec<_> = {
            let entries = self.entries.lock().await;
            entries
                .values()
                .filter(|entry| {
                    let last = entry
                        .last_turn_at
                        .load(std::sync::atomic::Ordering::Acquire);
                    now.saturating_sub(last) >= super::IDLE_REVIEW_AFTER_SECS
                })
                .map(|entry| (Arc::clone(&entry.agent), Arc::clone(&entry.last_turn_at)))
                .collect()
        };
        let mut flushed = 0;
        for (agent, stamp) in candidates {
            // try_lock, never lock: a session mid-turn is not idle, whatever
            // its stamp says, and blocking here would stall the sweep behind a
            // multi-minute model call.
            let Ok(mut agent) = agent.try_lock() else {
                continue;
            };
            if let Some(handle) = agent.flush_review() {
                flushed += 1;
                // Re-stamp so a still-open session isn't re-swept every tick;
                // its next real turn will move the clock again anyway.
                stamp.store(now, std::sync::atomic::Ordering::Release);
                tokio::spawn(handle);
            }
        }
        if flushed > 0 {
            tracing::info!(flushed, "idle sessions reviewed");
        }
        flushed
    }

    /// Cancels every in-flight turn across all sessions; returns how many.
    /// Dropping a turn drops its in-flight tools, which kills the processes
    /// they spawned — this is what the desktop emergency stop relies on.
    pub async fn interrupt_all(&self) -> usize {
        let interrupts: Vec<_> = {
            let entries = self.entries.lock().await;
            entries.values().map(|e| Arc::clone(&e.interrupt)).collect()
        };
        let mut cancelled = 0;
        for arc in interrupts {
            if let Some(token) = arc.lock().await.as_ref() {
                token.cancel();
                cancelled += 1;
            }
        }
        cancelled
    }

    /// Cancels every in-flight turn, then waits briefly so cancelled turns
    /// finish recording their ledger rows before the process exits.
    pub async fn drain(&self) {
        let agents: Vec<_> = {
            let entries = self.entries.lock().await;
            entries.values().map(|e| Arc::clone(&e.agent)).collect()
        };
        if self.interrupt_all().await > 0 {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        // Learning-loop flush: sessions closed under the batch gate would
        // otherwise never be reviewed — their tail is learned from NOW.
        // try_lock skips an agent still mid-cancellation (its partial turn is
        // low-signal anyway); the await is bounded so shutdown never hangs on
        // a slow review model.
        let mut flushes = Vec::new();
        for agent in agents {
            if let Ok(mut agent) = agent.try_lock()
                && let Some(handle) = agent.flush_review()
            {
                flushes.push(handle);
            }
        }
        if !flushes.is_empty() {
            let count = flushes.len();
            let all = async {
                for handle in flushes {
                    let _ = handle.await;
                }
            };
            match tokio::time::timeout(Duration::from_secs(20), all).await {
                Ok(()) => tracing::info!(count, "session-end review flush complete"),
                Err(_) => tracing::warn!(count, "review flush timed out — partial learning saved"),
            }
        }
    }
}
