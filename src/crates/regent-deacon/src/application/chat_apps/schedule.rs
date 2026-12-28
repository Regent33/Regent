//! Scheduled jobs for chat surfaces.
//!
//! The deacon's cron loop logs its summaries and stops there, which is fine
//! for a local job but useless for "remind me at 8pm" typed into Telegram —
//! the answer has to come back to the chat that asked. So the gateway runs
//! a scheduler for each bot over the SAME `$REGENT_HOME/cron` store, claiming
//! only the jobs stamped with its platform (`CronJob::target`), and delivers
//! each result to the originating chat.

use super::chats::Chats;
use async_trait::async_trait;
use regent_cron::{CronError, CronJob, JobRepository, JobRunner, Scheduler, SchedulerConfig};
use regent_gateway::{
    AuthPolicy, ConversationHandler, OutboundMessage, PlatformAdapter, Role, conversation_for,
};
use regent_jobs::{CRON_BUDGET_SECS, CRON_WATCHDOG_SECS, JobLedger, LedgerCronRunner};
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// One-shot jobs have a 120 s catch-up grace, so this has to stay comfortably
/// under that or a "remind me at 8pm" is skipped as stale.
const TICK: Duration = Duration::from_secs(60);

/// Runs a due job as a turn in the chat that scheduled it, then delivers the
/// reply there. Reusing the live session (rather than a fresh cron agent) is
/// deliberate: a reminder that has the conversation in context is the whole
/// point, and it costs no extra wiring.
struct ChatJobRunner {
    chats: Arc<Chats>,
    bot: Arc<dyn PlatformAdapter>,
    auth: Arc<AuthPolicy>,
}

/// The conversation a job for `chat_id` runs in: the one its person has now,
/// so removing someone stops what they scheduled. `None`: nobody's any more.
/// A private chat has its person's id; a group (a negative id) has none, and
/// only an operator can schedule there.
fn conversation_of(auth: &AuthPolicy, platform: &str, chat_id: &str) -> Option<String> {
    let role = auth
        .role(&format!("{platform}:{chat_id}"))
        .or(chat_id.starts_with('-').then_some(Role::Operator))?;
    let key = regent_gateway::build_session_key(platform, chat_id);
    Some(conversation_for(role, key))
}

#[async_trait]
impl JobRunner for ChatJobRunner {
    async fn run(&self, job: &CronJob) -> Result<String, CronError> {
        let Some(chat_id) = job
            .target
            .as_deref()
            .and_then(|t| t.rsplit(':').next())
            .filter(|c| !c.is_empty())
        else {
            return Err(CronError::RunFailed(format!(
                "job '{}' has no chat to answer",
                job.name
            )));
        };
        let Some(key) = conversation_of(&self.auth, self.bot.platform(), chat_id) else {
            return Err(CronError::RunFailed(format!(
                "job '{}' belongs to someone who may no longer talk to Regent",
                job.name
            )));
        };
        // The job prompt is the user's own instruction, delivered late; the
        // preamble keeps the model from re-asking questions nobody is there
        // to answer.
        let prompt = format!(
            "[scheduled task '{}' — firing now, the user is not necessarily present] {}",
            job.name, job.prompt
        );
        let text = self
            .chats
            .handle(&key, &prompt, CancellationToken::new())
            .await?;
        if !text.trim().is_empty() {
            self.bot
                .send(OutboundMessage {
                    chat_id: chat_id.to_owned(),
                    text: text.clone(),
                })
                .await
                .map_err(|e| CronError::RunFailed(e.to_string()))?;
        }
        Ok(text)
    }
}

/// Spawns the tick loop. Ticks are cheap (a file read under a lock) and the
/// shared tick lock keeps this process and the App's engine off each other's
/// toes. Every execution gets a row in the ledger, so `regent jobs` sees it.
pub(super) fn spawn(
    jobs: &Arc<dyn JobRepository>,
    chats: &Arc<Chats>,
    bot: &Arc<dyn PlatformAdapter>,
    auth: &Arc<AuthPolicy>,
    ledger: Arc<JobLedger>,
) {
    let config = SchedulerConfig {
        owner: Some(bot.platform().to_owned()),
        hard_timeout_secs: CRON_WATCHDOG_SECS,
        ..SchedulerConfig::default()
    };
    let runner = ChatJobRunner {
        chats: Arc::clone(chats),
        bot: Arc::clone(bot),
        auth: Arc::clone(auth),
    };
    let runner = LedgerCronRunner::new(Arc::new(runner), ledger).with_budget(CRON_BUDGET_SECS);
    let scheduler = Arc::new(Scheduler::new(Arc::clone(jobs), Arc::new(runner), config));
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(TICK).await;
            if let Err(error) = scheduler.start_due(regent_store::now_epoch()) {
                tracing::warn!(%error, "gateway cron tick failed");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use regent_gateway::AuthSnapshot;

    #[test]
    fn a_job_runs_with_the_rights_its_person_has_now() {
        let auth = AuthPolicy::new(AuthSnapshot {
            allowlist: ["telegram:1".to_owned()].into(),
            paired: ["telegram:2".to_owned()].into(),
            ..AuthSnapshot::default()
        });
        let of = |chat: &str| conversation_of(&auth, "telegram", chat);
        assert_eq!(of("1").as_deref(), Some("telegram:1"));
        assert_eq!(of("2").as_deref(), Some("telegram:2#guest"));
        assert_eq!(of("-100").as_deref(), Some("telegram:-100"));
        assert_eq!(of("3"), None, "removed since");
    }
}
