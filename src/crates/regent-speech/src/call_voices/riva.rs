//! NVIDIA's hosted Magpie voice: Riva's gRPC API on NVIDIA's cloud. The
//! function id picks the model; the key goes as a bearer token, only ever to
//! this one host. The four messages used are written out here (field numbers
//! from `riva_tts.proto`, checked 2026-10-19) instead of generated, so the
//! build needs no `protoc`.

use super::{CALL_SAMPLE_RATE, VoiceInfo, refusal, valid_id};
use prost::Message;
use std::collections::HashMap;
use std::time::Duration;
use tonic::codegen::http::uri::PathAndQuery;
use tonic::transport::{Channel, ClientTlsConfig, Endpoint};

const HOST: &str = "https://grpc.nvcf.nvidia.com:443";
/// Magpie TTS Multilingual's function on NVIDIA's cloud.
pub(super) const MAGPIE_FUNCTION: &str = "877104f7-e885-42b9-8de8-f6e4c6303969";
const SYNTHESIZE: &str = "/nvidia.riva.tts.RivaSpeechSynthesis/Synthesize";
const CONFIG: &str = "/nvidia.riva.tts.RivaSpeechSynthesis/GetRivaSynthesisConfig";
/// `AudioEncoding.LINEAR_PCM`: 16-bit little-endian samples.
pub(super) const LINEAR_PCM: i32 = 1;
const LABEL: &str = "NVIDIA";

#[derive(Clone, PartialEq, Message)]
pub(super) struct SynthesizeSpeechRequest {
    #[prost(string, tag = "1")]
    text: String,
    #[prost(string, tag = "2")]
    language_code: String,
    /// An enum on the wire, which is an int32 varint.
    #[prost(int32, tag = "3")]
    encoding: i32,
    #[prost(int32, tag = "4")]
    sample_rate_hz: i32,
    #[prost(string, tag = "5")]
    voice_name: String,
}

#[derive(Clone, PartialEq, Message)]
pub(super) struct SynthesizeSpeechResponse {
    #[prost(bytes = "vec", tag = "1")]
    pub(super) audio: Vec<u8>,
}

#[derive(Clone, PartialEq, Message)]
struct RivaSynthesisConfigRequest {
    #[prost(string, tag = "1")]
    model_name: String,
}

#[derive(Clone, PartialEq, Message)]
struct RivaSynthesisConfigResponse {
    #[prost(message, repeated, tag = "1")]
    model_config: Vec<ModelConfig>,
}

#[derive(Clone, PartialEq, Message)]
struct ModelConfig {
    #[prost(string, tag = "1")]
    model_name: String,
    #[prost(map = "string, string", tag = "2")]
    parameters: HashMap<String, String>,
}

fn endpoint() -> Result<Endpoint, String> {
    let tls = ClientTlsConfig::new().with_native_roots();
    Ok(Endpoint::from_static(HOST)
        .tls_config(tls)
        .map_err(|e| format!("{LABEL}: {e}"))?
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20)))
}

/// A connection to NVIDIA's cloud, made on first use and kept: clone it per
/// call. Needs a Tokio runtime to be running.
pub fn channel() -> Result<Channel, String> {
    Ok(endpoint()?.connect_lazy())
}

/// The same, opened now. No key goes along.
pub async fn connect() -> Result<Channel, String> {
    let opened = endpoint()?.connect().await;
    opened.map_err(|e| format!("{LABEL}: {e}"))
}

/// The HTTP status a gRPC refusal amounts to, so it reads (and switches
/// keys) like every other provider's.
fn as_http(code: tonic::Code) -> u16 {
    use tonic::Code;
    match code {
        Code::Unauthenticated => 401,
        Code::PermissionDenied => 403,
        Code::ResourceExhausted => 429,
        Code::NotFound => 404,
        Code::InvalidArgument | Code::FailedPrecondition => 400,
        _ => 503,
    }
}

/// Why it failed in words, and the HTTP status it amounts to.
pub type Failure = (String, u16);

/// One request to `function` (the model on NVIDIA's cloud) at `path`.
pub(super) async fn unary<Req, Res>(
    channel: &Channel,
    key: &str,
    function: &'static str,
    path: &'static str,
    req: Req,
) -> Result<Res, Failure>
where
    Req: Message + Send + Sync + 'static,
    Res: Message + Default + Send + Sync + 'static,
{
    let mut grpc = tonic::client::Grpc::new(channel.clone());
    grpc.ready()
        .await
        .map_err(|e| (format!("{LABEL} didn't answer ({e})"), 503))?;
    let request = signed(key, function, req)?;
    let codec = tonic_prost::ProstCodec::default();
    grpc.unary(request, PathAndQuery::from_static(path), codec)
        .await
        .map(tonic::Response::into_inner)
        .map_err(|status| refused(&status, key))
}

/// The request with the key and the model's function on it.
pub(super) fn signed<Req>(
    key: &str,
    function: &'static str,
    req: Req,
) -> Result<tonic::Request<Req>, Failure> {
    let mut request = tonic::Request::new(req);
    let auth = format!("Bearer {key}").parse().map_err(|_| {
        (
            "the NVIDIA key has characters a header can't carry".to_owned(),
            401,
        )
    })?;
    request.metadata_mut().insert("authorization", auth);
    request.metadata_mut().insert(
        "function-id",
        tonic::metadata::MetadataValue::from_static(function),
    );
    Ok(request)
}

pub(super) fn refused(status: &tonic::Status, key: &str) -> Failure {
    let http = as_http(status.code());
    let body = serde_json::json!({"message": status.message()}).to_string();
    (refusal(LABEL, http, &body, key), http)
}

/// `en-US` from `Magpie-Multilingual.EN-US.Aria`; Riva wants both.
fn language(voice: &str) -> String {
    let code = voice.split('.').nth(1).unwrap_or("en-US");
    match code.split_once('-') {
        Some((lang, region)) => format!(
            "{}-{}",
            lang.to_ascii_lowercase(),
            region.to_ascii_uppercase()
        ),
        None => "en-US".to_owned(),
    }
}

/// What to say, checked.
pub(super) fn asked(voice: &str, text: &str) -> Result<SynthesizeSpeechRequest, Failure> {
    if !valid_id(voice) {
        return Err((format!("\"{voice}\" isn't a voice id"), 400));
    }
    Ok(SynthesizeSpeechRequest {
        text: text.to_owned(),
        language_code: language(voice),
        encoding: LINEAR_PCM,
        sample_rate_hz: CALL_SAMPLE_RATE as i32,
        voice_name: voice.to_owned(),
    })
}

/// Speak `text` with `voice`: raw 16-bit PCM at [`CALL_SAMPLE_RATE`].
pub async fn speak(
    channel: &Channel,
    key: &str,
    voice: &str,
    text: &str,
) -> Result<Vec<u8>, Failure> {
    let req = asked(voice, text)?;
    let reply: SynthesizeSpeechResponse =
        unary(channel, key, MAGPIE_FUNCTION, SYNTHESIZE, req).await?;
    Ok(reply.audio)
}

/// The voices Magpie offers: each model's `voice_name` joined with each of
/// its `subvoices` (`Aria:0,Mia:1` gives `….Aria` and `….Mia`).
pub async fn voices(channel: &Channel, key: &str) -> Result<Vec<VoiceInfo>, Failure> {
    let req = RivaSynthesisConfigRequest::default();
    let reply: RivaSynthesisConfigResponse =
        unary(channel, key, MAGPIE_FUNCTION, CONFIG, req).await?;
    Ok(config_voices(&reply))
}

fn config_voices(reply: &RivaSynthesisConfigResponse) -> Vec<VoiceInfo> {
    let mut out = Vec::new();
    for model in &reply.model_config {
        let param = |k: &str| model.parameters.get(k).map_or("", String::as_str);
        let (base, lang) = (param("voice_name"), param("language_code"));
        for sub in param("subvoices")
            .split(',')
            .filter_map(|s| s.split(':').next())
        {
            let id = format!("{base}.{}", sub.trim());
            if valid_id(&id) && !out.iter().any(|v: &VoiceInfo| v.id == id) {
                let name = sub.trim().replace('_', " ");
                out.push(VoiceInfo {
                    id,
                    name,
                    detail: lang.to_owned(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "tests/riva.rs"]
mod tests;
