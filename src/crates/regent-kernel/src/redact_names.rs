//! What a secret looks like: how keys begin, and what the field in front of one
//! is called. Split from `redact.rs`, which does the masking.

/// Secret token prefixes, **longest/most-specific first** so masking keeps the
/// most informative recognizable prefix (`sk-ant-***`, not `sk-***`).
///
/// This list is necessarily incomplete and is the *third* line of defence, not
/// the first. The workspace reads **106** distinct credential env vars; naming
/// every vendor's format here is a race nobody wins, which is why
/// [`refresh_own_secrets`] masks by value and [`CREDENTIAL_KEYS`] masks by
/// position. What prefixes uniquely add is reach over credentials this process
/// does **not** own — a key echoed back inside a fetched page or a third
/// party's token in an API error body.
pub(crate) const SECRET_PREFIXES: &[&str] = &[
    "sk-ant-api03-",
    "sk-ant-",
    "sk-or-v1-",
    "sk-proj-",
    "github_pat_",
    "glpat-",
    "dckr_pat_",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xapp-",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "ghr_",
    "AIza",   // Google (Gemini, CSE, Maps)
    "ya29.",  // Google OAuth access token
    "AKIA",   // AWS access key id
    "ASIA",   // AWS temporary access key id
    "hf_",    // Hugging Face
    "gsk_",   // Groq
    "nvapi-", // NVIDIA
    "pplx-",  // Perplexity
    "xai-",   // xAI
    "r8_",    // Replicate
    "tvly-",  // Tavily
    "fal-",   // fal.ai
    "sbp_",   // Supabase
    "figd_",  // Figma
    "ntn_",   // Notion
    "lin_api_",
    "ATATT3", // Atlassian
    "npm_",
    "sk_live_",
    "rk_live_",
    "shpat_",
    "SG.", // SendGrid
    "eyJ", // JWT (base64 of `{"`)
    "sk-",
];

/// Minimum characters that must follow a prefix for it to count as a secret —
/// stops a bare `sk-` or short lookalike from being masked.
pub(crate) const MIN_SUFFIX: usize = 6;

/// Field names whose **value** is a credential whatever shape it has. Matched
/// only in `name:` / `name=` position, so "the token expired" stays readable.
const CREDENTIAL_KEYS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "x-api-key",
    "api-key",
    "apikey",
    "api_key",
    "x-goog-api-key",
    "x-auth-token",
    "password",
    "passwd",
    "secret",
    "client_secret",
    "access_token",
    "refresh_token",
    "id_token",
    "session_token",
    "token",
    "auth",
];

/// Auth schemes that announce the credential as the next whitespace-separated
/// token. `Basic` is here because base64 of `user:password` has no prefix to
/// recognise and is a credential in full.
pub(crate) const AUTH_SCHEMES: &[&str] = &["bearer", "basic", "digest"];

pub(crate) fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.'
}

pub(crate) fn is_credential_key(token: &str) -> bool {
    CREDENTIAL_KEYS
        .iter()
        .any(|k| token.eq_ignore_ascii_case(k))
        || is_env_style_secret_name(token)
}

/// `DB_PASSWORD`, `STRIPE_SECRET_KEY`, `slack_bot_token`: the env way of
/// naming a secret, which is how tool output (a project's `.env`, `printenv`)
/// spells it. Whole-suffix match, so `MAX_TOKENS` and `PRIMARY_KEYBOARD` are
/// not secrets. Like every field name, it masks only when `=` or `:` follows.
fn is_env_style_secret_name(token: &str) -> bool {
    const SUFFIXES: &[&str] = &[
        "_password",
        "_passwd",
        "_pass",
        "_pwd",
        "_secret",
        "_token",
        "_key",
        "_apikey",
    ];
    let lower = token.to_ascii_lowercase();
    SUFFIXES
        .iter()
        .any(|s| lower.len() > s.len() && lower.ends_with(s))
}
