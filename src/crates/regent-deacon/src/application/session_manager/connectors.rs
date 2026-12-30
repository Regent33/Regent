//! A chat that is open while the owner connects something, switches one of its
//! tools on or takes it away. It kept the tools of its first moment: Blender
//! was connected during a call, and Regent said twice that he doesn't know its
//! tools (owner, 2026-12-29).

use super::SessionManager;
use crate::application::mcp;
use regent_agent::Agent;
use regent_tools::infra::connectors::Settings;
use std::sync::{Arc, Mutex};

/// The connectors a session has the tools of. `None`: not known.
pub(super) type Known = Arc<Mutex<Option<Settings>>>;

impl SessionManager {
    /// The question `session` waits on, as it was sent to the client.
    pub(crate) fn card_up(&self, session: &str) -> Option<serde_json::Value> {
        let up = self.cards_up.lock().unwrap_or_else(|e| e.into_inner());
        up.get(session).cloned()
    }

    pub(super) fn connectors_now(&self) -> Option<Settings> {
        mcp::read(self.connector_home.get()?)
    }

    /// Before a turn: the tools of the connectors as they are set now.
    pub(super) fn follow_connectors(&self, agent: &mut Agent, known: &Known, key: Option<&str>) {
        let (Some(home), Some(now)) = (self.connector_home.get(), self.connectors_now()) else {
            return;
        };
        let mut known = known.lock().unwrap_or_else(|e| e.into_inner());
        if known.as_ref() == Some(&now) {
            return;
        }
        let changed = agent.change_tools(|catalog| {
            // A session that can't load tools was given all it may have.
            if !catalog.names().iter().any(|name| name == "load_tools") {
                return Ok(());
            }
            catalog.renew_connectors(|catalog| mcp::attach(catalog, home, mcp::external(key)))
        });
        match changed {
            Ok(()) => tracing::info!("an open chat has the connectors as they are now"),
            Err(error) => tracing::warn!(%error, "an open chat keeps its old connectors"),
        }
        *known = Some(now);
    }
}
