//! Normalize provider messages into existing call NDJSON. Never forward a
//! provider error body, debug payload, or hidden reasoning. What the model asks
//! for is read in `abilities`, before a message comes here.
use base64::{Engine, engine::general_purpose::STANDARD};
use regent_kernel::AudioBuffer;
use regent_speech::live::Wire;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::Sender;

pub(super) type Result<T> = std::result::Result<T, &'static str>;
pub(super) const FAILED: &str =
    "Live voice failed. Check model access, account balance and the selected key.";
pub(super) const CLOSED: &str = "Live voice disconnected. Try another turn to reconnect.";
pub(super) const INVALID: &str = "The provider returned invalid live audio.";

/// One exchange as it is being said: the caller's words, then the model's. The
/// call holds on to it too, so one that is cut off is remembered as far as it got.
pub(super) type Exchange = Arc<Mutex<(String, String)>>;

#[derive(Default)]
pub(super) struct Output {
    pub said: Exchange,
    samples: usize,
    /// Regent's agent did it: the exchange is in its conversation already.
    pub handed_over: bool,
}

impl Output {
    pub fn spoken(&self) -> bool {
        self.samples > 0
    }
    /// How much sound came so far.
    pub fn sound(&self) -> usize {
        self.samples
    }
    pub fn answered(&self) -> String {
        self.said.lock().unwrap().1.trim().to_owned()
    }
    /// The caller's words as this computer heard them, for a provider that
    /// doesn't send any.
    pub async fn hear(&mut self, tx: &Sender<String>, words: &str) -> Result<()> {
        if !self.said.lock().unwrap().0.is_empty() {
            return Ok(());
        }
        self.words(tx, true, &words.into()).await
    }

    async fn audio(&mut self, tx: &Sender<String>, data: &Value) -> Result<()> {
        let pcm = STANDARD
            .decode(data.as_str().ok_or(INVALID)?)
            .map_err(|_| INVALID)?;
        if pcm.is_empty() || pcm.len() % 2 != 0 {
            return Err(INVALID);
        }
        self.samples += pcm.len() / 2;
        if self.samples > 24000 * 120 {
            return Err("Live reply exceeded two minutes.");
        }
        let samples = pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| i16::from_le_bytes([p[0], p[1]]))
            .collect();
        let wav = regent_speech::wav::encode(&AudioBuffer::new(samples, 24000, 1));
        tx.send(json!({"audio":STANDARD.encode(wav),"live":true}).to_string())
            .await
            .map_err(|_| CLOSED)
    }

    async fn words(&mut self, tx: &Sender<String>, input: bool, delta: &Value) -> Result<()> {
        let Some(text) = delta.as_str().filter(|s| !s.is_empty()) else {
            return Ok(());
        };
        let line = {
            let mut said = self.said.lock().unwrap();
            let s = if input { &mut said.0 } else { &mut said.1 };
            if s.len() + text.len() > 16000 {
                return Err("Live transcript too long.");
            }
            s.push_str(text);
            if input {
                json!({"heard":s})
            } else {
                json!({"reply":s,"live":true})
            }
        };
        tx.send(line.to_string()).await.map_err(|_| CLOSED)
    }

    pub async fn accept(&mut self, wire: Wire, v: &Value, tx: &Sender<String>) -> Result<bool> {
        if v.get("error").is_some() || v["type"] == "error" {
            return Err(FAILED);
        }
        if wire == Wire::Gemini {
            let c = &v["serverContent"];
            if c["interrupted"] == true {
                return Err(CLOSED);
            }
            self.words(tx, true, &c["inputTranscription"]["text"])
                .await?;
            self.words(tx, false, &c["outputTranscription"]["text"])
                .await?;
            if let Some(parts) = c["modelTurn"]["parts"].as_array() {
                for part in parts {
                    if part["thought"] == true {
                        continue;
                    }
                    if let Some(data) = part.get("inlineData") {
                        if !data["mimeType"]
                            .as_str()
                            .is_some_and(|t| t == "audio/pcm" || t == "audio/pcm;rate=24000")
                        {
                            return Err(INVALID);
                        }
                        self.audio(tx, &data["data"]).await?;
                    }
                }
            }
            return Ok(c["turnComplete"] == true && c["interactionStatus"] != "IN_PROGRESS");
        }
        match v["type"].as_str().unwrap_or_default() {
            "response.output_audio.delta"
            | "response.audio.delta"
            | "session.output_audio.delta" => self.audio(tx, &v["delta"]).await?,
            "response.output_audio_transcript.delta"
            | "response.audio_transcript.delta"
            | "session.output_transcript.delta" => self.words(tx, false, &v["delta"]).await?,
            "session.input_transcript.delta" => self.words(tx, true, &v["delta"]).await?,
            "conversation.item.input_audio_transcription.completed" => {
                self.words(tx, true, &v["transcript"]).await?
            }
            "response.done" => {
                return match v["response"]["status"].as_str() {
                    Some("completed") | None => Ok(true),
                    _ => Err(FAILED),
                };
            }
            "session.closed" | "session.error" => return Err(CLOSED),
            _ => {}
        }
        Ok(false)
    }
}
