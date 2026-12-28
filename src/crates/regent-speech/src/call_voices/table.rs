//! Who a call can speak with. Keys are the secrets store's own names; NVIDIA
//! and OpenAI share theirs with the model providers.

use super::KOKORO;

/// One voice a call can speak with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallVoiceProvider {
    pub id: &'static str,
    pub label: &'static str,
    /// Env var holding the key; `None` = runs on this computer.
    pub key_var: Option<&'static str>,
    /// Models offered, the first being the default.
    pub models: &'static [&'static str],
    /// The voices it speaks with until one is picked, `[female, male]`: the one
    /// that is like the Kokoro voice picked, so a man's by default. `None`: its
    /// voices are the account's own (Fish; ElevenLabs ends its default voices
    /// on 2026-12-31), so one has to be picked.
    pub stock_voices: Option<[&'static str; 2]>,
    /// It speaks in place of another that can't.
    pub stands_in: bool,
    /// The day its maker switches it off (`2027-01-06`), said wherever it is picked.
    pub ends: Option<&'static str>,
}

pub const CALL_VOICES: &[CallVoiceProvider] = &[
    CallVoiceProvider {
        id: KOKORO,
        label: "Kokoro (on this computer)",
        key_var: None,
        models: &["kokoro-en-v0_19"],
        stock_voices: None,
        stands_in: false,
        ends: None,
    },
    CallVoiceProvider {
        id: "elevenlabs",
        label: "ElevenLabs",
        key_var: Some("ELEVENLABS_API_KEY"),
        // Flash first: ~75 ms and the cheapest per character; v4 turbo is
        // the most expressive real-time model.
        models: &[
            "eleven_flash_v2_5",
            "eleven_v4_turbo",
            "eleven_multilingual_v2",
        ],
        stock_voices: None,
        stands_in: false,
        ends: None,
    },
    CallVoiceProvider {
        id: "cartesia",
        label: "Cartesia",
        key_var: Some("CARTESIA_API_KEY"),
        models: &["sonic-3.6", "sonic-3.5", "sonic-3"],
        // Daniel and Skylar, American; named in its guide to Sonic 3.6
        // (docs.cartesia.ai, 2026-12-24).
        stock_voices: Some([
            "db6b0ed5-d5d3-463d-ae85-518a07d3c2b4",
            "47c38ca4-5f35-497b-b1a3-415245fb35e1",
        ]),
        stands_in: false,
        ends: None,
    },
    CallVoiceProvider {
        id: "fish",
        label: "Fish Audio",
        key_var: Some("FISH_API_KEY"),
        // The free developer tier only gets `-free`.
        models: &["s2.1-pro", "s2.1-pro-free", "s1"],
        stock_voices: None,
        stands_in: false,
        ends: None,
    },
    CallVoiceProvider {
        id: "deepgram",
        label: "Deepgram Aura",
        key_var: Some("DEEPGRAM_API_KEY"),
        // Each Aura voice is its own model (`aura-2-thalia-en`): the voice
        // picked is what's asked for.
        models: &["aura-2"],
        stock_voices: Some(["aura-2-thalia-en", "aura-2-orion-en"]),
        stands_in: true,
        ends: None,
    },
    CallVoiceProvider {
        id: "openai",
        label: "OpenAI",
        key_var: Some("OPENAI_API_KEY"),
        models: &["gpt-4o-mini-tts", "tts-1", "tts-1-hd"],
        stock_voices: Some(["nova", "onyx"]),
        stands_in: true,
        // All its speech models. The one it names instead only talks over the
        // Realtime API and "may not match your text word for word"
        // (developers.openai.com deprecations page, 2026-12-24).
        ends: Some("2027-01-06"),
    },
    CallVoiceProvider {
        id: "nvidia",
        label: "NVIDIA Magpie",
        key_var: Some("NVIDIA_API_KEY"),
        models: &["magpie-tts-multilingual"],
        // As Magpie's own voice list names them (`regent voice voices nvidia`).
        stock_voices: Some([
            "Magpie-Multilingual.EN-US.Aria",
            "Magpie-Multilingual.EN-US.Jason",
        ]),
        stands_in: true,
        ends: None,
    },
];

#[must_use]
pub fn call_voice(id: &str) -> Option<&'static CallVoiceProvider> {
    let id = id.trim().to_ascii_lowercase();
    CALL_VOICES.iter().find(|p| p.id == id)
}

/// The hosted ids, for messages: "elevenlabs, cartesia, …".
#[must_use]
pub fn hosted_ids() -> String {
    let ids: Vec<&str> = CALL_VOICES
        .iter()
        .filter(|p| p.key_var.is_some())
        .map(|p| p.id)
        .collect();
    ids.join(", ")
}
