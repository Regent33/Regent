//! NVIDIA's voice, heard while it is still being made: Riva's
//! `SynthesizeOnline`, asked like `Synthesize` and answered in pieces. Its
//! newest proto also takes the words in pieces; one message is the same bytes
//! on the wire either way (checked 2026-12-24).

use super::riva::{
    Failure, MAGPIE_FUNCTION, SynthesizeSpeechRequest, SynthesizeSpeechResponse, asked, refused,
    signed,
};
use tonic::client::GrpcService;
use tonic::codegen::http::uri::PathAndQuery;
use tonic::codegen::{Body, Bytes, StdError};

const ONLINE: &str = "/nvidia.riva.tts.RivaSpeechSynthesis/SynthesizeOnline";

/// Sound on its way: raw 16-bit PCM at [`super::CALL_SAMPLE_RATE`].
/// Waits as long as NVIDIA takes: the caller sets the limit.
pub struct Speaking {
    first: Option<Vec<u8>>,
    rest: tonic::Streaming<SynthesizeSpeechResponse>,
}

impl Speaking {
    /// The next piece. `None`: that was all of it.
    pub async fn next(&mut self) -> Result<Option<Vec<u8>>, String> {
        match self.first.take() {
            Some(first) => Ok(Some(first)),
            None => piece(&mut self.rest)
                .await
                .map_err(|_| "NVIDIA stopped in the middle of a sentence".to_owned()),
        }
    }
}

async fn piece(
    rest: &mut tonic::Streaming<SynthesizeSpeechResponse>,
) -> Result<Option<Vec<u8>>, tonic::Status> {
    loop {
        match rest.message().await? {
            Some(piece) if piece.audio.is_empty() => {}
            piece => return Ok(piece.map(|p| p.audio)),
        }
    }
}

/// Speak `text` with `voice`. The sound has begun once this returns, so a
/// refusal can still be answered by another key or voice.
pub async fn speak<S>(service: S, key: &str, voice: &str, text: &str) -> Result<Speaking, Failure>
where
    S: GrpcService<tonic::body::Body>,
    S::ResponseBody: Body<Data = Bytes> + Send + 'static,
    <S::ResponseBody as Body>::Error: Into<StdError> + Send,
{
    let request = signed(key, MAGPIE_FUNCTION, asked(voice, text)?)?;
    let mut grpc = tonic::client::Grpc::new(service);
    grpc.ready().await.map_err(|e| {
        let why: StdError = e.into();
        (format!("NVIDIA didn't answer ({why})"), 503)
    })?;
    type Codec = tonic_prost::ProstCodec<SynthesizeSpeechRequest, SynthesizeSpeechResponse>;
    let path = PathAndQuery::from_static(ONLINE);
    let reply = grpc
        .server_streaming(request, path, Codec::default())
        .await
        .map_err(|status| refused(&status, key))?;
    let mut rest = reply.into_inner();
    let first = piece(&mut rest)
        .await
        .map_err(|status| refused(&status, key))?;
    if first.is_none() {
        return Err(("NVIDIA sent no audio".to_owned(), 503));
    }
    Ok(Speaking { first, rest })
}

#[cfg(test)]
#[path = "tests/riva_online.rs"]
mod tests;
