use regent_kernel::RegentError;
use regent_providers::ChatProvider;
use regent_tools::{ApprovalHandler, DeliverySink, ReactionSink, ToolCatalog};
use std::sync::Arc;

/// Outbound write handle — cheaply cloneable and Send. Shared between the
/// main dispatcher and per-session tasks that stream notifications.
pub type OutboundTx = tokio::sync::mpsc::UnboundedSender<String>;

/// Resolves a keyed conversation (`"platform:chat_id"`) to a delivery sink that
/// routes the agent's `send_message`/`send_file` back to that platform's API.
/// Implemented over the webhook adapter registry; returns `None` for keys that
/// aren't a known outbound webhook target (so the session falls back to the
/// CLI-notification sink). Set on the [`SessionManager`] once the webhook
/// registry is built, so platform sessions deliver to the platform while local
/// CLI sessions keep notifying the connected client.
///
/// [`SessionManager`]: crate::application::session_manager::SessionManager
pub trait PlatformDelivery: Send + Sync {
    fn sink_for(&self, conversation_key: &str) -> Option<Arc<dyn DeliverySink>>;

    /// The same conversation's reaction sink, when its platform has a reaction
    /// API. Separate from [`PlatformDelivery::sink_for`] because the two are
    /// independently supported — email delivers and cannot react — so a
    /// platform must not have to fake one to offer the other. Defaults to
    /// `None`, which simply leaves `react_to_message` out of that session's
    /// catalog.
    fn reaction_sink_for(&self, _conversation_key: &str) -> Option<Arc<dyn ReactionSink>> {
        None
    }

    /// Whether a file can be sent there. `false` leaves `send_file` out.
    fn sends_files(&self, _conversation_key: &str) -> bool {
        false
    }

    /// Who says yes or no to a risky action, when the people in that chat can
    /// (`/approve`). `None`: the card in the App.
    fn approver_for(&self, _conversation_key: &str) -> Option<Arc<dyn ApprovalHandler>> {
        None
    }

    /// Whether the people in that chat can answer such a question in it.
    fn asks_there(&self, _conversation_key: &str) -> bool {
        false
    }

    /// Somebody who may said yes or no there. False when nothing was asked.
    fn decide(&self, _conversation_key: &str, _yes: bool) -> bool {
        false
    }

    /// A new message there: what was allowed for the last one isn't any more.
    fn new_message(&self, _conversation_key: &str) {}

    /// Tools only that conversation has: a reminder that comes back to it.
    fn own_tools(&self, _key: &str, _catalog: &mut ToolCatalog) -> Result<(), RegentError> {
        Ok(())
    }
}

/// Builds a provider for a given model id. Lets the deacon switch models at
/// runtime (`model.set`) by constructing a fresh provider per session — model
/// changes apply to new sessions only, preserving each session's prompt cache.
pub type ProviderFactory = Arc<dyn Fn(&str) -> Arc<dyn ChatProvider> + Send + Sync>;
