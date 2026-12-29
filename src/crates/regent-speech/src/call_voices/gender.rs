//! Whether a voice is a woman's or a man's, so a voice standing in sounds like
//! the one chosen: Archie (Cartesia, British male) was replaced by Aria, a
//! woman's voice, and the owner asked why (2026-10-20).

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Female,
    Male,
}

impl Gender {
    /// Index into a provider's `stock_voices` (`[female, male]`).
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Female => 0,
            Self::Male => 1,
        }
    }

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Female => "female",
            Self::Male => "male",
        }
    }
}

/// From a voice's own details: Cartesia's `gender` ("masculine"), ElevenLabs'
/// `labels.gender` ("male"). `None` when it doesn't say.
#[must_use]
pub fn parse_gender(provider: &str, body: &Value) -> Option<Gender> {
    let said = match provider {
        "elevenlabs" => body.pointer("/labels/gender"),
        _ => body.get("gender"),
    }?;
    match said.as_str()?.trim().to_ascii_lowercase().as_str() {
        "male" | "masculine" | "man" => Some(Gender::Male),
        "female" | "feminine" | "woman" => Some(Gender::Female),
        _ => None,
    }
}

/// From a voice's name, for the providers that don't say it anywhere. `None`
/// for a voice not known here.
#[must_use]
pub fn named_gender(provider: &str, voice: &str) -> Option<Gender> {
    let (men, women): (&[&str], &[&str]) = match provider {
        "openai" => (
            &["ash", "ballad", "cedar", "echo", "fable", "onyx", "verse"],
            &["alloy", "coral", "marin", "nova", "sage", "shimmer"],
        ),
        // `Magpie-Multilingual.EN-US.Aria`, with a mood behind it at times.
        "nvidia" => (
            &["diego", "jason", "leo", "pascal", "ray"],
            &["aria", "isabela", "louise", "mia", "sofia"],
        ),
        // `aura-2-orion-en`: of the English ones these are the men.
        "deepgram" => (
            &[
                "apollo", "arcas", "aries", "atlas", "draco", "hermes", "hyperion", "jupiter",
                "mars", "neptune", "odysseus", "orion", "orpheus", "pluto", "saturn", "zeus",
            ],
            &["en"],
        ),
        _ => return None,
    };
    let voice = voice.to_ascii_lowercase();
    let is = |names: &[&str]| voice.split(['.', '-']).any(|part| names.contains(&part));
    if is(men) {
        Some(Gender::Male)
    } else {
        is(women).then_some(Gender::Female)
    }
}

/// Until one is picked, Regent speaks as `am_michael`, a man (owner,
/// 2026-12-24). The face on a call goes with it.
pub const DEFAULT_KOKORO_SPEAKER: u8 = 6;

/// `af_bella`, for who picks the woman's face and no voice.
const KOKORO_WOMAN: u8 = 1;

/// The Kokoro speaker for a face.
#[must_use]
pub fn kokoro_like(gender: Gender) -> u8 {
    match gender {
        Gender::Female => KOKORO_WOMAN,
        Gender::Male => DEFAULT_KOKORO_SPEAKER,
    }
}

/// The first of a provider's voices that is a woman's or a man's, by its name
/// or by what the provider says of it.
#[must_use]
pub fn like(provider: &str, voices: &[super::VoiceInfo], wanted: Gender) -> Option<String> {
    let says = |detail: &str| {
        detail
            .split(|c: char| !c.is_alphabetic())
            .any(|word| word.eq_ignore_ascii_case(wanted.word()))
    };
    voices
        .iter()
        .find(|v| named_gender(provider, &v.id) == Some(wanted) || says(&v.detail))
        .map(|v| v.id.clone())
}

/// The Kokoro speaker picked (`REGENT_KOKORO_SPEAKER`, an index into the
/// kokoro-en-v0_19 voices), or the default for none.
#[must_use]
pub fn kokoro_speaker(picked: Option<&str>) -> u8 {
    picked
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(DEFAULT_KOKORO_SPEAKER)
}

/// `am_adam`, `am_michael`, `bm_george` and `bm_lewis` are men's voices, the
/// rest women's.
#[must_use]
pub fn kokoro_gender(picked: Option<&str>) -> Gender {
    match kokoro_speaker(picked) {
        5 | 6 | 9 | 10 => Gender::Male,
        _ => Gender::Female,
    }
}
