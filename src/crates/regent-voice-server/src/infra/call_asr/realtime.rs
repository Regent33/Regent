//! A stalled NVIDIA stream once held a live call until the 20 s gRPC
//! timeout. Cancel that request on short utterances with a local fallback.
//! The selected provider still receives only final audio, once.
use super::*;
use regent_speech::call_voices::riva;

async fn bounded(
    request: impl std::future::Future<Output = Result<String, riva::Failure>>,
    limit: bool,
) -> Result<String, riva::Failure> {
    if !limit {
        return request.await;
    }
    tokio::time::timeout(Duration::from_millis(650), request)
        .await
        .map_err(|_| {
            (
                "NVIDIA did not respond in time for this call".to_owned(),
                503,
            )
        })?
}

impl CallAsr {
    pub(super) fn recognize(
        &self,
        audio: &[u8],
        language: Option<&str>,
        live: bool,
        prepared: &mut dyn FnMut() -> Option<String>,
    ) -> Result<String, String> {
        // The Whisper language pin wins, as it does locally ("" = detect).
        let pin = (self.env)("REGENT_WHISPER_LANG");
        let hint = match &pin {
            Some(pinned) => set(Some(pinned.clone())),
            None => language.map(str::to_owned),
        };
        let local_first = call_listener(&(self.env)("REGENT_CALL_ASR").unwrap_or_default())
            .is_none_or(|provider| provider.key_var.is_none());
        if local_first && let Some(local) = &self.local {
            if let Some(heard) = prepared() {
                return Ok(heard);
            }
            match local.transcribe(audio, language) {
                Ok(text) => return Ok(text),
                Err(why) => self
                    .ring
                    .note(&format!("Whisper: {why}; a hosted listener stands in")),
            }
        }
        let (_, chain, unusable) = plan(&self.env);
        if let Some(why) = &unusable {
            self.ring.note(&format!("{why}; another listener hears"));
        }
        let limit = live && self.local.is_some() && audio.len() <= 16 * 32000 + 44;
        let whisper_after = !local_first && self.local.is_some();
        // NVIDIA's Parakeet hears English only: not for another pinned language.
        let english = hint
            .as_deref()
            .is_none_or(|l| l.to_ascii_lowercase().starts_with("en"));
        let chain = chain
            .into_iter()
            .filter(|h| english || h.provider.id != "nvidia")
            .collect();
        for h in self.ring.awake(chain, |h| h.provider.id, whisper_after) {
            let (provider, model) = (h.provider, &h.model);
            match self.ring.run(provider.id, h.keys, |key| {
                if provider.id == "nvidia" {
                    self.riva.run(|ch| async move {
                        bounded(riva_listen::recognize(&ch, key, audio), limit).await
                    })
                } else {
                    listen(provider, key, model, hint.as_deref(), audio)
                }
            }) {
                Ok(text) => {
                    self.ring.wake(provider.id);
                    return Ok(text);
                }
                Err(why) => {
                    self.ring.rest(provider.id);
                    if limit && provider.id == "nvidia" && !local_first {
                        self.ring.note(&format!("{why}; using local recognition"));
                        if let Some(heard) = prepared() {
                            return Ok(heard);
                        }
                        if let Some(local) = &self.local
                            && let Ok(heard) = local.transcribe(audio, language)
                        {
                            return Ok(heard);
                        }
                    }
                    self.ring.note(&format!("{why}; trying the next listener"));
                }
            }
        }
        let local = self.local.as_ref().filter(|_| !local_first).ok_or(
            "no listening: neither Whisper nor a hosted speech-to-text could hear (Settings → Voice)",
        )?;
        prepared().map_or_else(|| local.transcribe(audio, language), Ok)
    }
}

#[tokio::test]
async fn a_live_turn_cancels_a_stuck_stream_but_keeps_a_timely_answer() {
    assert_eq!(
        bounded(async { Ok("heard".into()) }, true).await.unwrap(),
        "heard"
    );
    let stalled = bounded(std::future::pending(), true);
    let result = tokio::time::timeout(Duration::from_secs(2), stalled)
        .await
        .unwrap();
    assert_eq!(result.unwrap_err().1, 503);
}
