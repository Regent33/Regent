// The `busy` branch of the VAD loop: watchdog for hung turns and barge-in
// detection while Regent is replying. Mutates the shared LoopState.
import {
  confirmsSpeechWindow,
  interruptGate,
  isSpeechLikeFrame,
  shouldEndUtterance,
  sustainGate,
  voiceGate,
} from '@/features/butler/domain/vad';
import { t } from '@/shared/i18n/t';
import type { CallSinks, PlaybackSink } from '@/features/butler/data/callTypes';
import {
  BUSY_WATCHDOG_FRAMES,
  ECHO_REARM_QUIET_FRAMES,
  INTERRUPT_ACTIVE_FRAMES,
  INTERRUPT_WINDOW_FRAMES,
  type LoopState,
  type Suspect,
  USER_LEVEL_RATIO,
  resetCapture,
  resetInterrupt,
} from '@/features/butler/data/loopState';

export interface BusyDeps {
  playback: PlaybackSink;
  sinks: CallSinks;
  stopTurn: () => void;
  /** POST a captured suspected-interruption to /call/turn: the server's ASR
   *  decides. Noise → the still-playing (ducked) reply un-ducks and lives on;
   *  real speech → the old turn dies and this becomes the live turn. */
  verifyTurn: (frames: Float32Array[], continues?: boolean) => void;
  /** Hears the suspect while it is being said; may take the turn over. */
  hearAlong?: (suspect: Suspect) => void;
}

/** Rolls one frame into the onset window; true once it holds speech. */
function heardSpeech(s: LoopState, d: Float32Array, level: number, rms: number, gate: number): boolean {
  s.interruptLevels.push(level);
  s.interruptSpeechLike.push(isSpeechLikeFrame(d, rms));
  s.interruptBuf.push(new Float32Array(d));
  if (s.interruptLevels.length > INTERRUPT_WINDOW_FRAMES) {
    s.interruptLevels.shift();
    s.interruptSpeechLike.shift();
    s.interruptBuf.shift();
  }
  return confirmsSpeechWindow(s.interruptLevels, s.interruptSpeechLike, gate, INTERRUPT_ACTIVE_FRAMES);
}

export function handleBusyFrame(s: LoopState, d: Float32Array, rms: number, deps: BusyDeps): void {
  const { playback, sinks, stopTurn } = deps;
  if (s.playing.src) {
    s.busyFrames = 0; // audible reply = the turn is alive
    if (!s.replyAudible) {
      s.replyAudible = true; // ...and Regent has now started speaking this turn
      s.echo.startReply(); // begin the echo-learn warmup + a fresh peak-hold
    } else if (s.playQuiet > ECHO_REARM_QUIET_FRAMES) {
      // Speech resumed after a REAL gap (the ungated filler → a long think →
      // the first answer sentence). The warmup was consumed by the filler and
      // the learned coupling may be frozen low (post-warmup learning reads
      // the louder answer onset as double-talk) — the recipe for Regent
      // barging over himself. Re-arm so this onset learns unconditionally
      // again. Sentence boundaries never trip this: their gaps sit inside
      // the estimator's ~150ms peak-hold release.
      s.echo.startReply();
    }
    s.playQuiet = 0;
  } else if (s.replyAudible) {
    s.playQuiet += 1;
  }
  if (++s.busyFrames > BUSY_WATCHDOG_FRAMES) {
    stopTurn();
    s.turnGen += 1;
    s.busy = false;
    s.busyFrames = 0;
    resetCapture(s); // clears s.verify, but only the sink knows about the duck
    playback.duck(false); // ...or the reset reply stays at 15% forever
    sinks.setPhase('listening');
    sinks.setError(t().butler.problems.tookLong);
    return;
  }
  // Releasing push-to-talk or submitting typed text commits the question.
  // Keep the watchdog running, but ignore the room and filler echo until
  // the answer or a question card arrives. Explicit controls still work.
  if (s.waitingForAnswer) return;
  // Still THINKING, nothing plays, so the mic hears the room and the caller,
  // never Regent. A caller who paused mid-thought ("Would you please…", the
  // endpoint, "…pull up Anna's Archive") is finishing the sentence: this
  // branch used to throw those words away, and Regent answered half a
  // request. Catch them with the plain onset gate (no echo to reject); the
  // server's ASR still judges noise, and joins them to the words before.
  if (!s.replyAudible && !s.verify) {
    if (s.micMuted) return resetInterrupt(s);
    // As loud as they are, or it is somebody else in the room.
    if (heardSpeech(s, d, rms, rms, Math.max(voiceGate(s.noiseFloor), s.userLevel * USER_LEVEL_RATIO))) {
      console.debug(`[butler] caller went on while Regent was thinking — rms=${rms.toFixed(5)}`);
      const captured = [...s.interruptBuf];
      resetInterrupt(s); // clears `verify` too, so it goes first
      s.verify = { buf: captured, silence: 0, continues: true };
    }
    return;
  }
  // Barge-in: gated above the ambient floor so noise never cuts Regent off,
  // but adaptive to a quiet mic (same onset math) so a soft voice can still
  // interrupt — no hard floor stranding a quiet mic that can start a turn.
  if (s.micMuted) {
    if (s.verify) playback.duck(false); // muting abandons a pending verification
    resetInterrupt(s);
    return;
  }
  // A suspected barge is being verified: keep capturing it while the reply
  // plays on, DUCKED. The endpoint hands the audio to the server's ASR — the
  // only judge that can tell a real interruption from a crying baby or
  // birdsong, both of which legitimately pass every energy/shape/level vote.
  if (s.verify) {
    s.verify.buf.push(new Float32Array(d));
    if (rms > sustainGate(s.noiseFloor)) s.verify.silence = 0;
    else s.verify.silence += 1;
    if (shouldEndUtterance(s.verify.silence, s.verify.buf.length)) {
      const { buf: frames, continues, listening } = s.verify;
      s.verify = null;
      if (listening) playback.duck(false);
      else deps.verifyTurn(frames, continues);
    } else {
      deps.hearAlong?.(s.verify);
    }
    return; // no second barge while one is pending
  }
  // Rolling confirmation tolerates a single WebRTC/AEC dropout. The old
  // consecutive counter erased the attempt on any dip and routinely never
  // reached its ~430 ms target while Regent's playback DSP was active.
  // The gate also demands a level in the ballpark of the CALLER'S OWN voice
  // (learned during their turns): birdsong through a window cleared the
  // floor-relative gate and cut Regent mid-reply, but no ambient bed reaches
  // how the caller actually sounds at their own mic.
  const bargeGate = Math.max(interruptGate(s.noiseFloor), s.userLevel * USER_LEVEL_RATIO);
  // Compensate the barge ENERGY for Regent's own TTS echo; the shape vote and
  // the ASR buffer stay on the RAW frame — echo IS speech-shaped, so only the
  // compensated energy gate can reject it. This is what stops the self-barge.
  playback.node.getFloatTimeDomainData(s.echoScratch);
  let playSum = 0;
  for (let i = 0; i < s.echoScratch.length; i++) playSum += s.echoScratch[i] * s.echoScratch[i];
  const compensated = s.echo.compensate(rms, Math.sqrt(playSum / s.echoScratch.length));
  if (
    heardSpeech(s, d, compensated, rms, bargeGate) &&
    // Final veto: echo passes the shape vote (it IS speech) and, whenever the
    // gain-based estimator lags a nonstationary mic (AGC / noise suppression
    // reshaping gain mid-sentence), the energy gate too. But echo TRACKS the
    // render envelope and a real caller doesn't — so a mic that correlates
    // with playback is Regent hearing himself, never an interruption.
    !s.echo.echoLikely()
  ) {
    // Don't cut yet — duck the reply and capture for verification. A false
    // trigger (noise) costs a few seconds of quiet voice instead of the
    // whole explanation; a real interruption still lands (~1–2s later),
    // with the ducking as instant feedback that Regent heard you.
    //
    // Every false trigger is ~1–2s of the reply at 15% volume, which is what
    // "Regent goes muted mid-sentence" actually is. Five gates decide this and
    // the log only shows the verdict, so print the numbers behind it: a field
    // report can then name the gate that leaked instead of guessing at it.
    console.debug(
      `[butler] barge suspected — gate=${bargeGate.toFixed(5)} raw=${rms.toFixed(5)} ` +
        `compensated=${compensated.toFixed(5)} playing=${s.playing.src ? 'yes' : 'gap'} ` +
        `floor=${s.noiseFloor.toFixed(5)} userLevel=${s.userLevel.toFixed(5)}`,
    );
    const captured = [...s.interruptBuf];
    resetInterrupt(s);
    s.verify = { buf: captured, silence: 0 };
    playback.duck(true);
  }
}
