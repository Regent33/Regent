//! regent-tools — the execution side of the two-file tool contract
//! (canonical `agents/tools`).
//!
//! Clean-architecture internal layout: `domain/` (the `ToolExecutor` and
//! approval contracts, the `ToolContext` entity, the pure dangerous-command
//! guard), `application/` (the catalog orchestrator + explicit registration
//! manifests), `infra/` (the executors: terminal, files, search, memory,
//! skills). Every dispatch returns a JSON string; errors are wrapped, never
//! thrown past the catalog boundary (a core invariant).

pub mod application;
pub mod domain;
pub mod infra;

pub use application::catalog::{Step, is_read_only};
pub use application::catalog::{Switches, ToolCatalog};
pub use application::provenance::file_of_a_stranger;
pub use application::registry::{core_catalog, core_catalog_from_env};
pub use domain::contracts::{
    AllowAll, ApprovalDecision, ApprovalHandler, DenyAll, PermissionAction, PermissionRule,
    ToolExecutor, Unasked, VoiceScopedApprover, evaluate_permissions, text_decision_to_answer,
    wildcard_match,
};
pub use domain::contracts::{
    CommandOutput, DeliverySink, DispatchHook, NoDelivery, ReactionSink, TerminalBackend,
};
pub use domain::entities::{CHAT_ARTIFACTS, ToolContext};
pub use domain::outside::{Outside, WaitingList, known_source};
pub use domain::steps::Steps;
pub use domain::{Noted, SAFETY};
pub use infra::ask_user::{definition as ask_user_definition, register_ask_user_tool};
pub use infra::backends::{
    DockerBackend, LocalBackend, SshBackend, parse_backend, terminal_backend_from_env,
};
pub use infra::browser::{BROWSER_MCP_ENV, attach_browser_if_configured};
pub use infra::checkpoint::{CheckpointInfo, CheckpointStore};
pub use infra::create_document::register_create_document_tool;
pub use infra::everyday::register_everyday_tools;
pub use infra::held::{HELD_KIND, HeldCalls, held_in_words, run_held};
pub use infra::kanban_tools::{BoardTaken, BoardWatch, register_kanban_tool};
pub use infra::key_tool::{
    KeyFileChange, MANAGED, env_var_status, extra_key_groups, extra_key_label, is_owner_only_key,
    key_group, lock_key_file, locked_for_saving, register_key_tool, reload_credentials_from_dotenv,
    remove_env_var, swap_env_vars, unlock_key_file, upsert_env_var,
};
pub use infra::library::{read_source, register_library_tool};
pub use infra::mcp_server::{StdioServerTransport, build_server, serve_catalog, server_card};
pub use infra::mcp_tools::{register_mcp_http, register_mcp_tools};
pub use infra::memory_tools::{register_memory_tools, register_review_memory_tools};
pub use infra::message_tools::{register_file_tool, register_message_tool};
pub use infra::open_url::open_in_browser;
pub use infra::persona_tool::{register_persona_tool, register_review_persona_tool};
pub use infra::react::register_reaction_tool;
pub use infra::read_document::pdf_child::{read_pdfs_with, was_to_read_a_pdf};
pub use infra::read_document::register_read_document_tool;
pub use infra::sandbox::{SandboxBackend, build_sandbox_args, sandbox_enabled};
pub use infra::sandboxed::{SandboxHost, SandboxedBackend};
pub use infra::schedule_task::register_schedule_tool;
pub use infra::shell_hook::ShellHook;
pub use infra::skill_tools::{register_review_skill_tools, register_skill_tools};
pub use infra::terminal::files_deleted;
pub use infra::todo::register_todo_tool;
