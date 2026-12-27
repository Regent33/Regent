//! Wire formats for microphone conversations. What a model may ask for besides
//! talking is in `abilities`.
use super::{abilities, output::Exchange};
use crate::infra::spawn::live_env;
use base64::{Engine, engine::general_purpose::STANDARD};
use regent_kernel::constitution::with_constitution;
use regent_speech::call_voices::Gender;
use regent_speech::live::{
    Choice,
    Wire::{self, *},
};
use serde_json::{Value, json};

/// Characters of one side of an exchange.
const MOST_RECALLED: usize = 600;

pub(super) fn endpoint(choice: &Choice) -> String {
    let id = choice.model.id;
    match choice.model.wire {
        _ if choice.model.is_local()=>choice.workspace.clone(),
        Live=>"wss://api.openai.com/v1/live/sessions".into(),
        Realtime=>format!("wss://api.openai.com/v1/realtime?model={id}"),
        Gemini=>"wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent".into(),
        Qwen if choice.model.workspace()=>format!("wss://{}.ap-southeast-1.maas.aliyuncs.com/api-ws/v1/realtime?model={id}",choice.workspace),
        Qwen=>format!("wss://dashscope-intl.aliyuncs.com/api-ws/v1/realtime?model={id}"),
    }
}

/// The values layer holds on a live voice too (ADR-028).
pub(super) fn told(instructions: &str) -> String {
    with_constitution(instructions.to_owned())
}

/// The call so far, for a line opened in the middle of it.
fn so_far(history: &[Exchange]) -> impl Iterator<Item = (bool, String)> {
    let said = history.iter().flat_map(|one| {
        let (theirs, yours) = one.lock().unwrap().clone();
        [(true, theirs), (false, yours)]
    });
    said.filter(|(_, text)| !text.trim().is_empty())
        .map(|(theirs, text)| (theirs, text.trim().chars().take(MOST_RECALLED).collect()))
}

/// `named`: with the voice asked for by name, not the provider's own.
pub(super) fn setup(choice: &Choice, history: &[Exchange], named: bool) -> Value {
    let model = choice.model.id;
    let like = live_env(regent_speech::live::LIKE);
    let ruth = choice.model.gender(like.as_deref()) == Some(Gender::Female);
    let mut instructions = abilities::instructions(choice.model, ruth);
    let mut input = Vec::new();
    for (i, (theirs, text)) in so_far(history).enumerate() {
        if choice.model.wire == Live {
            let (role, kind) = if theirs {
                ("user", "input_text")
            } else {
                ("assistant", "output_text")
            };
            input.push(json!({"type":"message","role":role,"content":[{"type":kind,"text":text}]}));
            continue;
        }
        if i == 0 {
            instructions.push_str("\n\nThis call is under way. What was said last, to go on from:");
        }
        instructions.push_str(if theirs { "\nThey: " } else { "\nYou: " });
        instructions.push_str(&text);
    }
    let instructions = told(&instructions);
    let voice = choice.model.voice(like.as_deref()).filter(|_| named);
    let mut setup = match choice.model.wire {
        Live => json!({"type":"session.start","session":{"model":model,"instructions":instructions,
          "audio":{"format":{"type":"audio/pcm","rate":24000}},
          "input":input,"delegation":{"type":"client"}}}),
        Realtime => json!({"type":"session.update","session":{"type":"realtime",
          "instructions":instructions,"output_modalities":["audio"],
          "audio":{"input":{"format":{"type":"audio/pcm","rate":24000},"turn_detection":null},
          "output":{"format":{"type":"audio/pcm","rate":24000}}}}}),
        // With pictures a session ends after two minutes unless it may forget.
        Gemini => json!({"setup":{"model":format!("models/{model}"),
          "systemInstruction":{"parts":[{"text":instructions}]},"generationConfig":{"responseModalities":["AUDIO"]},
          "inputAudioTranscription":{},"outputAudioTranscription":{},
          "contextWindowCompression":{"slidingWindow":{}},
          "realtimeInputConfig":{"automaticActivityDetection":{"disabled":true}}}}),
        Qwen => json!({"type":"session.update","session":{"modalities":["text","audio"],
           "instructions":instructions,"turn_detection":null}}),
    };
    let session = match choice.model.wire {
        Gemini => &mut setup["setup"],
        _ => &mut setup["session"],
    };
    if let Some(voice) = voice {
        match choice.model.wire {
            Gemini => {
                session["generationConfig"]["speechConfig"] =
                    json!({"voiceConfig":{"prebuiltVoiceConfig":{"voiceName":voice}}});
            }
            Qwen => session["voice"] = voice.into(),
            Live | Realtime => session["audio"]["output"]["voice"] = voice.into(),
        }
    }
    if let Some(tools) = abilities::tools(choice.model) {
        session["tools"] = tools;
    }
    setup
}

pub(super) fn ready(wire: Wire, event: &Value) -> bool {
    match wire {
        Live => event["type"] == "session.started",
        Gemini => event.get("setupComplete").is_some(),
        _ => event["type"] == "session.updated",
    }
}

pub(super) fn audio(wire: Wire, pcm: &[u8]) -> Value {
    let data = STANDARD.encode(pcm);
    match wire {
        Live => json!({"type":"session.input_audio.append","audio":data}),
        Realtime | Qwen => json!({"type":"input_audio_buffer.append","audio":data}),
        Gemini => {
            json!({"realtimeInput":{"audio":{"mimeType":"audio/pcm;rate=16000","data":data}}})
        }
    }
}

/// The desktop records PCM16 at 16 kHz. OpenAI expects 24 kHz. Keep the
/// waveform duration, including fractional offsets between adjacent samples.
pub(super) fn pcm(wire: Wire, samples: &[f32]) -> Vec<u8> {
    let scale = if matches!(wire, Realtime | Live) {
        3
    } else {
        2
    };
    let mut out = Vec::with_capacity(samples.len() * scale);
    for i in 0..samples.len() * scale / 2 {
        let j = i * 2 / scale;
        let a = samples[j];
        let b = samples.get(j + 1).copied().unwrap_or(a);
        let x = a + (b - a) * (i * 2 % scale) as f32 / scale as f32;
        out.extend_from_slice(&((x * 32768.).round() as i16).to_le_bytes());
    }
    out
}

pub(super) fn finish(wire: Wire) -> Vec<Value> {
    match wire {
        Live => vec![],
        Gemini => vec![json!({"realtimeInput":{"activityEnd":{}}})],
        Realtime | Qwen => vec![
            json!({"type":"input_audio_buffer.commit"}),
            json!({"type":"response.create"}),
        ],
    }
}
