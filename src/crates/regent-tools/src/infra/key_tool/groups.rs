//! Which Settings → API Keys section each key belongs to. Split from
//! `catalog.rs` (file-size rule), which stays the data table (ADR-045).

/// Extra UI groups a key also belongs to beyond [`key_group`]'s primary one.
/// Some providers sell both image and video products under one account; the
/// UI therefore shows each provider's one stored variable in both places.
#[must_use]
pub fn extra_key_groups(name: &str) -> &'static [&'static str] {
    match name {
        // Each account/key covers both product APIs. Keep one stored secret,
        // but show it anywhere a user would reasonably look for it.
        "KLING_API_KEY" | "LUMAAI_API_KEY" | "HAIPER_API_KEY" | "HIGGSFIELD_API_KEY" => &["image"],
        // OpenRouter and Google sell image and video generation on the SAME
        // key as their chat models. Nothing new to store — but a user opening
        // "Image generation" and not finding them there reasonably concludes
        // Regent cannot use them. One secret, listed everywhere it is looked for.
        "OPENROUTER_API_KEY" | "GEMINI_API_KEY" => &["image", "video"],
        // Images only: OpenAI closed Sora, its video service, on 2026-09-24.
        "OPENAI_API_KEY" => &["image"],
        // Local Ollama and Ollama Cloud share ONE variable (`ProviderKind`
        // maps both to it), so the catalog can only ever draw one row for it —
        // and filing that row under "LLM providers" left "Local & self-hosted"
        // listing LM Studio, llama.cpp, vLLM and LiteLLM while the most widely
        // used local runner of the four was nowhere on the page. It belongs in
        // both: the paid cloud credential, and the optional key a self-run
        // server may sit behind.
        "OLLAMA_API_KEY" => &["local"],
        _ => &[],
    }
}

/// Wording for a key's row in an [`extra_key_groups`] section, where repeating
/// the primary row's label would be wrong for the place it lands. Only Ollama
/// needs it today: the same variable is the paid "Ollama Cloud key" under LLM
/// providers, and the optional key for a server you run under Local. `None`
/// means the primary label already reads correctly in both.
#[must_use]
pub fn extra_key_label(name: &str, group: &str) -> Option<&'static str> {
    match (name, group) {
        ("OLLAMA_API_KEY", "local") => Some("Ollama (local) — only if your server needs a key"),
        _ => None,
    }
}

/// Classify a managed key into a UI group for the API Keys page:
/// `"llm" | "local" | "messaging" | "search" | "speech" | "vision" |
/// "image" | "video" | "integrations" | "gatekeeper"`.
/// Matched by name substring so every [`MANAGED`] key (and the generic LLM
/// fallback) buckets deterministically; anything unrecognised falls back to
/// `"llm"` (the flat default).
#[must_use]
pub fn key_group(name: &str) -> &'static str {
    const IMAGE: &[&str] = &[
        "STABILITY",
        "REPLICATE",
        "FAL_",
        "LEONARDO",
        "IDEOGRAM",
        "BFL_",
        "RECRAFT",
        "CLIPDROP",
        "SEGMIND",
        "DEEPAI",
    ];
    const VIDEO: &[&str] = &[
        "RUNWAY",
        "LUMAAI",
        "KLING",
        "PIKA_",
        "HAIPER",
        "HEYGEN",
        "SYNTHESIA",
        "DID_",
        "TAVUS",
        "VIDU_",
        "HIGGSFIELD",
        "SEEDANCE",
    ];
    // OLLAMA is deliberately absent. Local Ollama is keyless — the registry
    // treats an unset var as "no key needed" — so the ONLY thing that ever
    // needs `OLLAMA_API_KEY` is the hosted service, which is a paid API
    // provider like every other row under "LLM providers". Filing the key
    // under "Local & self-hosted" put the one credential a user buys from
    // ollama.com in the section for servers that need no credential at all.
    const LOCAL: &[&str] = &["LMSTUDIO", "LLAMACPP", "VLLM", "LITELLM"];
    if name == "REGENT_IMAGE_API_KEY" {
        return "image";
    }
    if name == "REGENT_VISION_API_KEY" {
        return "vision";
    }
    if name == "REGENT_BROWSER_MCP_URL" {
        return "integrations";
    }
    if name == "GATEKEEPER_OPENROUTER_API_KEY" {
        return "gatekeeper";
    }
    if name == "TYPESAFE_API_KEY" {
        return "gatekeeper";
    }
    if IMAGE.iter().any(|part| name.contains(part)) {
        return "image";
    }
    if VIDEO.iter().any(|part| name.contains(part)) {
        return "video";
    }
    if LOCAL.iter().any(|p| name.contains(p)) {
        return "local";
    }
    const MESSAGING: &[&str] = &[
        "TELEGRAM",
        "DISCORD",
        "SLACK",
        "WHATSAPP",
        "MESSENGER",
        "LINE_CHANNEL",
        "MATTERMOST",
        "TWILIO",
        "TEAMS",
        "FEISHU",
        "WECHAT",
        "WECOM",
        "MAILGUN",
        "JIRA",
        "AZURE_DEVOPS",
        "TRELLO",
        "GCHAT",
    ];
    const SEARCH: &[&str] = &["SEARCH", "BRAVE", "TAVILY", "SERPAPI", "EXA_", "GOOGLE_CSE"];
    // AIMLAPI / AZURE_OPENAI / RUNPOD sit under this file's own "Speech
    // (ASR/TTS) providers" comment in MANAGED, but the classifier did not list
    // them — so the page filed them under LLM providers, contradicting the
    // comment that put them there. `AZURE_OPENAI` cannot collide with
    // `AZURE_DEVOPS`: messaging is matched first and neither prefix is a
    // substring of the other.
    const SPEECH: &[&str] = &[
        "SPEECH",
        "LEMONFOX",
        "AIMLAPI",
        "AZURE_OPENAI",
        "RUNPOD",
        "ELEVENLABS",
        "CARTESIA",
        "FISH",
        "DEEPGRAM",
    ];
    if MESSAGING.iter().any(|p| name.contains(p)) {
        "messaging"
    } else if SEARCH.iter().any(|p| name.contains(p)) {
        "search"
    } else if SPEECH.iter().any(|p| name.contains(p)) {
        "speech"
    } else {
        "llm"
    }
}
