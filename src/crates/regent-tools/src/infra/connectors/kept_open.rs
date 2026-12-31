//! Programs on this computer that stay open between calls. A connector's program is
//! started for each call and ended after it; with these, what they work on would be
//! gone by the next one: the page in a browser, or the editor that had to find them.

use super::wire::Wire;
use super::{Server, roblox};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, OwnedMutexGuard};

/// By a whole part of their path (`mcp_presets.rs`). Roblox Studio's is one too.
const PROGRAMS: &[&str] = &["@playcanvas", "@playwright", "chrome-devtools-mcp"];

/// Nobody asked for anything since: a browser is a lot to leave running.
const IDLE: Duration = Duration::from_secs(15 * 60);

type Slot = Arc<Mutex<Option<(Wire, Instant)>>>;
static OPEN: LazyLock<Mutex<HashMap<String, Slot>>> = LazyLock::new(Mutex::default);

fn stays(server: &Server) -> bool {
    let named = |arg: &String| {
        let mut parts = Path::new(arg).iter().filter_map(|part| part.to_str());
        parts.any(|part| PROGRAMS.contains(&part))
    };
    server.url.is_none() && (roblox::is_studio(server) || server.args.iter().any(named))
}

pub(super) struct Held(Slot, OwnedMutexGuard<Option<(Wire, Instant)>>);

/// One call at a time has it. `None`: this one is started for each call. What
/// somebody in a chat app has open is apart from the owner's own: a page they
/// signed in to is nobody else's.
pub(super) async fn held(server: &Server, outside: bool) -> Option<Held> {
    if !stays(server) {
        return None;
    }
    let key = format!("{outside} {:?} {:?}", server.command, server.args);
    let slot = OPEN.lock().await.entry(key).or_default().clone();
    let open = slot.clone().lock_owned().await;
    Some(Held(slot, open))
}

impl Held {
    /// The connection of the call before, unless its program has ended.
    pub fn take(&mut self) -> Option<Wire> {
        self.1.take().and_then(|(wire, _)| wire.again())
    }

    pub fn keep(self, wire: Wire) {
        let Self(slot, mut open) = self;
        let now = Instant::now();
        *open = Some((wire, now));
        drop(open);
        tokio::spawn(async move {
            tokio::time::sleep(IDLE).await;
            let idle = slot.lock().await.take_if(|(_, used)| *used == now);
            if let Some((wire, _)) = idle {
                wire.close().await;
            }
        });
    }
}

#[cfg(test)]
#[path = "tests/kept_open.rs"]
mod tests;
