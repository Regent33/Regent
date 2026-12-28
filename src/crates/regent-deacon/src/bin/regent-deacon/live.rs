//! What the engine's own loops take from config.yaml, followed while it runs:
//! how often the schedule is looked at, whether agents work on the board, and
//! memory's search by meaning. They used to be read once, so Settings said
//! "saved" and nothing changed.

use regent_deacon::DeaconConfig;
use regent_graph::GraphMemory;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::Instant;

pub(crate) struct Live {
    config: watch::Sender<Arc<DeaconConfig>>,
    graph: Arc<GraphMemory>,
    by_meaning: Arc<AtomicBool>,
}

impl Live {
    pub(crate) fn start(cfg: &DeaconConfig, graph: &Arc<GraphMemory>) -> Self {
        let live = Self {
            config: watch::Sender::new(Arc::new(cfg.clone())),
            graph: Arc::clone(graph),
            by_meaning: Arc::default(),
        };
        live.follow(cfg);
        live
    }

    pub(crate) fn config(&self) -> watch::Receiver<Arc<DeaconConfig>> {
        self.config.subscribe()
    }

    pub(crate) fn follow(&self, cfg: &DeaconConfig) {
        self.config.send_replace(Arc::new(cfg.clone()));
        let wanted = cfg.memory.embeddings;
        if self.by_meaning.swap(wanted, Ordering::AcqRel) == wanted {
            return;
        }
        if wanted {
            regent_deacon::attach_embedder(Arc::clone(&self.graph), Arc::clone(&self.by_meaning));
        } else {
            self.graph.detach_embedder();
        }
    }
}

/// Waits until the schedule is due to be looked at. A changed interval counts
/// from the last look, so going from an hour to a minute does not first sit out
/// the hour.
pub(crate) async fn next_tick(config: &mut watch::Receiver<Arc<DeaconConfig>>) {
    let last = Instant::now();
    loop {
        // Never 0, which would be a loop that doesn't rest.
        let secs = config.borrow_and_update().cron.tick_interval_secs.max(1);
        let due = last + Duration::from_secs(secs);
        tokio::select! {
            () = tokio::time::sleep_until(due) => return,
            Ok(()) = config.changed() => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::next_tick;
    use regent_deacon::DeaconConfig;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::watch;
    use tokio::time::Instant;

    fn every(secs: u64) -> Arc<DeaconConfig> {
        let mut cfg = DeaconConfig::default();
        cfg.cron.tick_interval_secs = secs;
        Arc::new(cfg)
    }

    #[tokio::test(start_paused = true)]
    async fn a_shorter_interval_does_not_wait_for_the_long_one() {
        let config = watch::Sender::new(every(3_600));
        let mut follows = config.subscribe();
        let began = Instant::now();
        let wait = tokio::spawn(async move {
            next_tick(&mut follows).await;
            Instant::now()
        });
        tokio::time::sleep(Duration::from_secs(10)).await;
        // Any other setting saved in between must not start the wait anew.
        config.send_replace(every(3_600));
        tokio::time::sleep(Duration::from_secs(10)).await;
        config.send_replace(every(60));
        assert_eq!((wait.await.unwrap() - began).as_secs(), 60);
    }
}
