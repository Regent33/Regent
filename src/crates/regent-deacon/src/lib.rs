//! regent-deacon â€” long-lived JSON-RPC 2.0 core process (canonical `app/`
//! composition root).
//!
//! Two transport modes (ADR-011):
//! - child-process (stdio): Go CLI spawns the deacon and communicates over
//!   stdin/stdout with newline-delimited JSON-RPC 2.0.
//! - attach (named pipe / Unix socket): future surfaces connect to a running
//!   deacon without spawning a new one. (P1.1: stdio only.)
//!
//! Internal layout follows ADR-007 (domain / application / infra).

pub mod application;
pub mod domain;
pub mod infra;

pub use application::background::{
    attach_embedder, spawn_curator, spawn_emergency_stop, spawn_pending_expiry, spawn_ttl_purge,
};
pub use application::background_task_tool::{BackgroundTaskTool, wrap_prompt};
pub use application::board_dispatch::{Takes, spawn_board_dispatcher};
pub use application::dispatcher::config_ops::{set_config_path, set_config_paths};
pub use application::dispatcher::{ConfigReload, Dispatcher};
pub use application::distiller::{PERSONA_REWRITE_KIND, distill_once, spawn_distiller};
pub use application::http_serve::spawn_http_listener;
pub use application::provider_factory::{make_provider_factory, openai_style_base};
pub use application::provider_registry::{ProviderRegistry, RegistryError};
pub use application::pty::PtyRegistry;
pub use application::pty::pump::{Emit as PtyEmit, OnExit as PtyOnExit};
pub use application::session_manager::{
    AdminDeps, ScheduledJobs, SessionManager, agent_template_from,
};
pub use application::take_up::spawn_take_up;
pub use application::vision_route::export_vision_route;
pub use domain::cache_policy::cache_policy_for_source;
pub use domain::config::{BoardConfig, DeaconConfig, HttpConfig, ProviderKind, ToolsConfig};
pub use domain::contracts::{OutboundTx, ProviderFactory};
pub use domain::entities::{RpcNotification, RpcRequest, RpcResponse};
pub use domain::errors::DeaconError;
pub use domain::ledger::{Bust, Ledger, Segment, Tier};
pub use infra::config_loader::{expand_tilde, load_config};
pub use infra::config_offline::{
    DESCRIPTOR_VERSION, Validation, describe_config, is_secret_path, unset_config_path,
    validate_config,
};
pub use infra::logging::init_logging;
pub use infra::transport::{StdioTransport, spawn_write_loop};
pub use infra::update_check::UpdateChecker;
