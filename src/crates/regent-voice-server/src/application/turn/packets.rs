//! Bridge a blocking speech engine to the ordered NDJSON call stream.
use super::*;
use crate::infra::engines::TtsEngine;

/// Below this much sound still to play, a sentence is made in short pieces.
const LOW_SOUND: Duration = Duration::from_secs(2);

/// What to say when a whole answer held nothing to say: only a drawing, or
/// code. Silence reads as Regent not having heard (owner, 2026-12-22).
pub(super) fn unspoken(spoken: u8, full: &str, drawn: bool) -> Option<&'static str> {
    let code = full.contains("```") || full.trim_start().starts_with('{');
    (spoken == 0 && code).then_some(if drawn {
        "Here it is on your screen."
    } else {
        "My answer is in the chat."
    })
}

impl Synth {
    /// The last words of the answer, or a word about an answer with none.
    pub(in crate::application::turn) async fn finish(
        &mut self,
        tail: Option<String>,
        full: &str,
        drawn: bool,
    ) {
        if let Some(tail) = tail {
            self.sentence(&tail).await;
        }
        if let Some(line) = unspoken(self.spoken_sentences, full, drawn) {
            let echo = json!({"filler": line}).to_string();
            self.out.send(echo).await.ok();
            self.sentence(line).await;
        }
    }

    pub(super) async fn play_sentence(&mut self, tts: Arc<dyn TtsEngine>, text: String) {
        if self.out.is_closed() {
            return;
        }
        // Nearly out of sound: the next words matter more than whole sentences.
        let soon = self
            .quiet_from
            .is_none_or(|at| at < Instant::now() + LOW_SOUND);
        let ahead = self.made.take();
        let ahead = ahead.filter(|made| made.says(tts.as_ref(), &text));
        let mut made = ahead.unwrap_or_else(|| Made::new(tts, text.clone(), soon));
        let mut first = true;
        loop {
            let next = tokio::select! {
                _=self.out.closed()=>return,
                packet=made.sound.recv()=>packet,
            };
            let Some((audio, streamed)) = next else {
                break;
            };
            let wav = regent_speech::wav::encode(&audio);
            let mut line = json!({"audio":B64.encode(wav),"i":self.idx});
            if streamed {
                line["stream"] = json!(true);
            }
            if first {
                line["say"] = json!(text);
                first = false;
            }
            if self.out.send(line.to_string()).await.is_err() {
                return;
            }
            self.idx += 1;
            self.first_audio.get_or_insert_with(|| self.t0.elapsed());
            let now = Instant::now();
            let frames = audio.samples.len() / usize::from(audio.channels.max(1));
            let length =
                Duration::from_secs_f64(frames as f64 / f64::from(audio.sample_rate.max(1)));
            self.quiet_from = Some(self.quiet_from.map_or(now, |at| at.max(now)) + length);
        }
        if let Err(e) = made
            .work
            .await
            .unwrap_or_else(|_| Err("Speech worker stopped.".into()))
        {
            let _ = self
                .out
                .send(json!({"error":format!("TTS: {e}")}).to_string())
                .await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::engines::CallAudio;
    use regent_kernel::AudioBuffer;
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Streaming(Arc<AtomicBool>);

    impl TtsEngine for Streaming {
        fn synthesize(&self, _: &str) -> Result<AudioBuffer, String> {
            panic!("buffered voice called")
        }
        fn sentence(&self, _: &str, _: bool) -> Result<CallAudio, String> {
            let released = self.0.clone();
            let packets = (0..2).map(move |i| {
                if i == 1 {
                    for _ in 0..200 {
                        if released.load(Ordering::SeqCst) {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    assert!(
                        released.load(Ordering::SeqCst),
                        "first audio was held until EOF"
                    );
                }
                Ok(AudioBuffer::new(vec![15, -15], 24000, 1))
            });
            Ok(CallAudio::Stream(Box::new(packets)))
        }
    }

    #[test]
    fn an_answer_with_nothing_to_say_is_never_silent() {
        let block = "```json\n{\"type\":\"flow\"}\n```";
        assert_eq!(unspoken(0, block, true), Some("Here it is on your screen."));
        assert_eq!(unspoken(0, block, false), Some("My answer is in the chat."));
        assert_eq!(unspoken(2, block, true), None);
        assert_eq!(unspoken(0, "", false), None, "an interrupted turn");
    }

    #[tokio::test]
    async fn audio_arrives_before_the_sentence_finishes_and_the_caption_is_sent_once() {
        let released = Arc::new(AtomicBool::new(false));
        let tts = Arc::new(Streaming(released.clone()));
        let (out, mut rx) = mpsc::channel(2);
        let mut s = Synth {
            engines: Engines {
                tts: Some(tts),
                ..Engines::default()
            },
            out,
            idx: 0,
            first_audio: None,
            quiet_from: None,
            t0: Instant::now(),
            spoken_sentences: 0,
            said: String::new(),
            made: None,
        };
        let reply = tokio::spawn(async move {
            s.sentence("Good morning.").await;
            s
        });
        let first: serde_json::Value = serde_json::from_str(
            &tokio::time::timeout(Duration::from_secs(2), rx.recv())
                .await
                .unwrap()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(first["say"], "Good morning.");
        assert_eq!(first["stream"], true);
        assert_eq!(first["i"], 0);
        assert!(first["audio"].as_str().unwrap().starts_with("UklG"));
        released.store(true, Ordering::SeqCst);
        let synth = reply.await.unwrap();
        let last: serde_json::Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
        assert_eq!(last["i"], 1);
        assert!(last.get("say").is_none());
        assert_eq!(synth.said, "Good morning. ");
        assert!(synth.first_audio.is_some());
    }

    #[tokio::test]
    async fn a_sentence_is_hurried_only_while_little_sound_is_left_to_play() {
        struct Voice(std::sync::Mutex<Vec<bool>>);
        impl TtsEngine for Voice {
            fn synthesize(&self, _: &str) -> Result<AudioBuffer, String> {
                unreachable!()
            }
            fn sentence(&self, text: &str, soon: bool) -> Result<CallAudio, String> {
                self.0.lock().unwrap().push(soon);
                let secs = if text.len() < 10 { 1 } else { 5 };
                Ok(AudioBuffer::new(vec![15; 8000 * secs], 8000, 1).into())
            }
        }
        let voice = Arc::new(Voice(std::sync::Mutex::default()));
        let (out, _rx) = mpsc::channel(8);
        let mut s = Synth {
            engines: Engines {
                tts: Some(voice.clone()),
                ..Engines::default()
            },
            out,
            idx: 0,
            first_audio: None,
            quiet_from: None,
            t0: Instant::now(),
            spoken_sentences: 0,
            said: String::new(),
            made: None,
        };
        for text in ["Green.", "Mixing the two always gives it.", "Try it."] {
            s.sentence(text).await;
        }
        assert_eq!(*voice.0.lock().unwrap(), [true, true, false]);
    }
}
