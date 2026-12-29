use super::*;
#[tokio::test]
async fn only_a_short_eligible_call_can_prepare_one_local_backup() {
    struct Online;
    impl AsrEngine for Online {
        fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
            panic!("remote speculation")
        }
        fn hosted_active(&self) -> bool {
            true
        }
        fn local_preview(&self) -> Option<Local> {
            Some((Arc::new(Listener), None))
        }
    }
    let audio = wav(8000);
    assert!(backup(&Listener, None, &audio).is_none());
    assert!(backup(&Online, None, &wav(16 * 16000 + 1)).is_none());
    let job = backup(&Online, None, &audio).unwrap();
    assert!(backup(&Online, None, &audio).is_none());
    job.abort();
    assert!(job.await.unwrap_err().is_cancelled());
    let job = backup(&Online, None, &audio).unwrap();
    assert_eq!(job.await.unwrap().unwrap(), "test");
}
struct Listener;
impl AsrEngine for Listener {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        Ok("test".into())
    }
}
fn wav(len: usize) -> Vec<u8> {
    super::super::listen::silent_wav_16k(len)
}
#[tokio::test]
async fn only_the_matching_call_can_consume_a_preview_once() {
    let stage = Arc::new(EarlySpeech::default());
    let local: Local = (Arc::new(Listener), None);
    let told = stage.start("one".into(), None, local.clone(), wav(5000));
    assert_eq!(told.unwrap().await.unwrap(), "test");
    assert!(stage.take("two", None, &local, &wav(6000)).is_none());
    let heard = stage.take("one", None, &local, &wav(6000)).unwrap();
    assert_eq!(heard.await.unwrap().unwrap(), "test");
    assert!(stage.take("one", None, &local, &wav(6000)).is_none());
}
#[tokio::test]
async fn a_new_word_different_audio_or_changed_language_requires_a_full_decode() {
    let local: Local = (Arc::new(Listener), None);
    for change in [Some(46), Some(10400), None] {
        let stage = Arc::new(EarlySpeech::default());
        assert!(
            stage
                .start("one".into(), None, local.clone(), wav(5000))
                .is_some()
        );
        let mut final_audio = wav(6000);
        if let Some(i) = change {
            final_audio[i + 1] = 1;
        }
        let lang = if change.is_none() { Some("fr") } else { None };
        assert!(stage.take("one", lang, &local, &final_audio).is_none());
    }
}

/// A voice of `level` for a second in a room that hums at `room`, then from
/// 0.2 s on, 0.1 s of `after`. The voice ends at `VOICE_END`.
fn spoken(room: f32, level: f32, after: f32) -> Vec<f32> {
    let tone = |i: usize, hz: f32| (i as f32 * hz * std::f32::consts::TAU / 16000.0).sin() * 1.414;
    (0..24000)
        .map(|i| {
            let voice = match i {
                1600..17600 => level,
                20800..22400 => after,
                _ => 0.0,
            };
            tone(i, 330.0) * room + tone(i, 210.0) * voice
        })
        .collect()
}
const VOICE_END: usize = 17600;
const PAUSE: usize = VOICE_END + 1600;
fn wav_of(samples: &[f32]) -> Vec<u8> {
    let mut wav = wav(samples.len());
    for (to, s) in wav[44..].as_chunks_mut().0.iter_mut().zip(samples) {
        *to = ((s * 32767.0) as i16).to_le_bytes();
    }
    wav
}
fn used(room: f32, level: f32, after: f32) -> bool {
    let local: Local = (Arc::new(Listener), None);
    let stage = Arc::new(EarlySpeech::default());
    let all = spoken(room, level, after);
    assert!(
        stage
            .start("one".into(), None, local.clone(), wav_of(&all[..PAUSE]))
            .is_some()
    );
    stage.take("one", None, &local, &wav_of(&all)).is_some()
}

// The rule was near digital silence, which few rooms have: 9 of 13 real turns
// got nothing out of it (2026-12-26).
#[tokio::test]
async fn the_hum_of_a_room_is_nothing_said() {
    assert!(used(0.0, 0.06, 0.0));
    assert!(used(0.0015, 0.06, 0.0));
    assert!(used(0.004, 0.06, 0.0));
}

#[tokio::test]
async fn a_soft_last_word_over_the_hum_is_heard() {
    assert!(!used(0.0, 0.06, 0.004));
    assert!(!used(0.0015, 0.06, 0.004));
    assert!(!used(0.004, 0.06, 0.009));
    // The voice never stopped: what is calmest here is the voice.
    assert!(!used(0.05, 0.06, 0.06));
}

#[test]
fn a_voice_fades_into_the_hum_of_the_room() {
    let ends = |room, after, at: usize| fades(&wav_of(&spoken(room, 0.06, after)[..at]));
    assert!(ends(0.0, 0.0, PAUSE));
    assert!(ends(0.004, 0.0, PAUSE));
    assert!(!ends(0.004, 0.0, VOICE_END));
    assert!(!ends(0.004, 0.02, 22000)); // in the middle of a softer word
}
