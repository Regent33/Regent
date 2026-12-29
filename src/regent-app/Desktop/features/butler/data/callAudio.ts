// The audio graph a call runs on, shared by Butler and Regent anywhere: the
// mic in one context, Regent's voice in its own, and the taps the call loop's
// level meters, echo estimator and barge-in depend on. Split from
// useButlerCall so both surfaces build exactly this graph; the reasons behind
// each tap are hard-won and live here, once.
import type { PlaybackSink } from '@/features/butler/data/callTypes';

export interface CallAudio {
  readonly source: MediaStreamAudioSourceNode;
  /** The caller's level (a short window, for meters). */
  readonly analyser: AnalyserNode;
  /** Regent's level (a short window, for meters). */
  readonly playAnalyser: AnalyserNode;
  /** What `startCallLoop` plays through: gain, echo tap and duck. */
  readonly playback: PlaybackSink;
  /** Silence Regent's voice without stopping it, separately from the duck. */
  readonly setQuiet: (on: boolean) => void;
}

/** `ctx` holds the mic; `playCtx` is Regent's own, capture-free context. */
export function createCallAudio(ctx: AudioContext, playCtx: AudioContext, stream: MediaStream): CallAudio {
  const source = ctx.createMediaStreamSource(stream);
  const analyser = ctx.createAnalyser();
  analyser.fftSize = 256;
  source.connect(analyser);
  // Playback lives in playCtx, so it needs its own analyser; the ref
  // swaps between the two per phase (VoiceDots reads it every frame), so
  // the dots follow your voice while listening and Regent's while speaking.
  const playAnalyser = playCtx.createAnalyser();
  playAnalyser.fftSize = 256;
  // Reply audio renders through this gain so a suspected barge can DUCK
  // the voice (keep it playing, quietly) while the server verifies the
  // interruption — a noise verdict un-ducks and nothing is lost.
  const playGain = playCtx.createGain();
  const speaker = playCtx.createGain();
  playGain.connect(speaker);
  speaker.connect(playCtx.destination);
  const setQuiet = (on: boolean) => {
    speaker.gain.setTargetAtTime(on ? 0 : 1, playCtx.currentTime, 0.02); // no click
  };
  // The analyser taps the gain's OUTPUT, not the raw source. It feeds the
  // echo estimator, whose whole model is "mic echo ÷ what the speaker is
  // emitting" — so it must see the ducked level, which is what actually
  // reaches the room. Tapped pre-gain (the source directly), ducking to
  // 15% made the mic drop while the reported render stayed full; that
  // ratio reads as "coupling collapsed", is learned at full rate, and on
  // un-duck the real echo towers over the now-tiny prediction — a barge
  // that re-fires and poisons the estimate further every cycle.
  playGain.connect(playAnalyser);
  // The echo estimator gets its OWN tap, and a much longer one. It divides
  // a mic frame by the playback level over the same instant — but a mic
  // frame is 2048 samples (~43ms) and this analyser was 256 (~5.3ms), so
  // it was dividing 43ms of measured echo by a 5.3ms SNAPSHOT of the
  // render. Regent's own speech is full of stop closures and word gaps
  // tens of ms long; whenever that snapshot landed in one it read ~0 while
  // the mic window still carried the echo of the syllable just before it.
  // The prediction collapsed, the residual spiked over the barge gate, and
  // the correlation veto — which returns 0 when the render window looks
  // silent — was disabled at the same instant, so both the gate and its
  // backstop failed together. Simulated over ~17s of speech: 6 false
  // barges at 5.3ms against 1 at 43ms. Each one ducks the reply to 4%,
  // which is what "Regent goes muted mid-sentence" actually was.
  // Separate from the dots' analyser on purpose: a level meter wants a
  // short window, this wants the mic's.
  const echoAnalyser = playCtx.createAnalyser();
  echoAnalyser.fftSize = 2048;
  playGain.connect(echoAnalyser);
  const playback: PlaybackSink = {
    ctx: playCtx,
    node: echoAnalyser,
    out: playGain,
    // A barge confirms in ~300ms, but it cannot CUT the reply until the
    // server's ASR has judged it — ~690ms of endpoint silence plus
    // 0.4–2.6s of whisper. Ducking to a level still clearly audible
    // meant Regent talked over the caller for that whole window: "barge
    // in works but it has delay". Dropping to effectively silent makes
    // it FEEL like he stopped the moment they spoke, while verification
    // continues underneath — a noise verdict simply ramps him back.
    // (Cost: a false positive loses ~1s of the explanation to inaudible
    // playback instead of merely quiet. False positives are now rare —
    // residual echo veto, caller-level gate, and the self-echo check.)
    // Ramped, not stepped, so neither edge clicks.
    duck: (on) => {
      const at = playCtx.currentTime;
      playGain.gain.cancelScheduledValues(at);
      playGain.gain.setValueAtTime(playGain.gain.value, at);
      playGain.gain.linearRampToValueAtTime(on ? 0.04 : 1, at + 0.06);
    },
  };
  return { source, analyser, playAnalyser, playback, setQuiet };
}
