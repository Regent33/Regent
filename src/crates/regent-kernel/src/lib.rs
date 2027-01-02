//! regent-kernel — the only freely-importable layer of the Regent workspace
//! (canonical `shared/kernel`): `types/` (branded IDs, messages, the
//! alternation-enforcing transcript, base Failure) and `contracts/` (the
//! tool definition contract). No I/O, no framework imports.

pub mod child_env;
pub mod constitution;
pub mod contracts;
pub mod diagrams;
pub mod helper;
pub mod key_lock;
pub mod own_input;
pub mod paths;
pub mod redact;
mod redact_env;
mod redact_masked;
mod redact_names;
mod redact_typed;
mod spelled;
#[cfg(unix)]
mod start_env;
pub mod this_computer;
pub mod threat;
mod threat_fold;
pub mod threat_patterns;
pub mod types;

pub use contracts::embedding::EmbeddingProvider;
pub use contracts::key_hosts::key_var_for_host;
pub use contracts::questionnaire::{
    Answer, Question, QuestionKind, QuestionOption, Questionnaire, QuestionnaireAnswer,
};
pub use contracts::speech::{
    AsrOptions, AsrProvider, AudioBuffer, AudioFormat, AudioSink, EnvVarPrompt, ModelInfo,
    ProviderSetup, SynthesizedAudio, Transcription, TtsOptions, TtsProvider, VoiceInfo,
};
pub use contracts::tool::{ToolDefinition, is_read_only_tool, tool_error_json, tool_result_json};
pub use redact::{RedactingWriter, redact_secrets};
pub use redact_env::{hide_token, holds_own_key, refresh_own_secrets};
pub use redact_masked::contains_masked_secret;
pub use redact_typed::keys_in;
pub use spelled::spell_out;
pub use threat::{first_detect_marker, first_injection_marker, is_invisible_or_control, strip_bom};
pub use types::error::RegentError;
pub use types::id::{SessionId, TaskId};
pub use types::message::{ChatMessage, Role, ToolCall};
pub use types::model_ref::ModelRef;
pub use types::picture::Picture;
pub use types::transcript::{NO_REPLY, Transcript, split_cut_off};
