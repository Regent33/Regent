//! The models of the flat-rate plans that come with a key of their own (pure
//! data, 2026-12-30). Which plans are here, and why not others: ADR-056.

/// OpenCode Go, from its public list. Only what it serves in the
/// chat-completions format, the one Regent speaks to it.
pub(super) const OPENCODE_GO: &[&str] = &[
    "glm-5.4",
    "glm-5.3",
    "glm-5.3-flash",
    "kimi-k3.2-flash",
    "kimi-k3.1-pro",
    "kimi-k3",
    "deepseek-v4.1-flash",
    "deepseek-v4-pro",
    "minimax-m4",
    "minimax-m3.1-flash",
    "mimo-v2.6-pro",
    "mimo-v2.6-flash",
    "step-5",
    "hy4",
    "hy4-flash",
    "longcat-2.5",
];

/// Alibaba's Token Plan: its chat models.
pub(super) const ALIBABA_TOKEN_PLAN: &[&str] = &[
    "qwen4-max",
    "qwen4-35b-a3b",
    "qwen3.8-max",
    "qwen3.8-flash",
    "glm-5.4",
    "glm-5.3",
    "kimi-k3.1-pro",
    "deepseek-v4.1-flash-1214",
    "deepseek-v4-pro-0813",
];

/// Xiaomi's MiMo Token Plan. The ultra-fast one is in the dearer plans only.
pub(super) const MIMO_TOKEN_PLAN: &[&str] = &[
    "mimo-v2.6-pro",
    "mimo-v2.6-flash",
    "mimo-v2.6-pro-ultraspeed",
];

/// StepFun's Step Plan.
pub(super) const STEPFUN_STEP_PLAN: &[&str] = &[
    "step-5",
    "step-3.7-flash",
    "step-3.5-flash-2603",
    "deepseek-v4.1-flash",
];
