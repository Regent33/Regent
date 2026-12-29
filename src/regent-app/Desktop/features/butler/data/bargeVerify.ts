// A suspected barge-in reached its endpoint: verify it with the server before
// it may cut Regent off. Split from callLoop (file-size rule); the body is
// the loop's own, reading the loop's state through `deps`.
import { verifyInterruption } from './verifyInterruption';
import { runTextTurn, runTurn } from '@/features/butler/data/callTurn';
import type { CallSinks, PlaybackSink } from '@/features/butler/data/callTypes';
import { type LoopState, resetCapture } from '@/features/butler/data/loopState';
import { liveModel } from './speechClient';
import { t } from '@/shared/i18n/t';

/** The live turn and the barge being verified, shared with the loop. */
export interface TurnHandles {
  abort: AbortController | null;
  verifyAbort: AbortController | null;
}

export interface VerifyDeps {
  readonly sampleRate: number;
  readonly s: LoopState;
  readonly turn: TurnHandles;
  readonly playback: PlaybackSink;
  readonly sinks: CallSinks;
  /** The loop's sinks that remember what Regent is saying. */
  readonly trackedSinks: CallSinks;
  readonly stopTurn: () => void;
  /** What Regent is saying now, and the filler he said before it. */
  readonly spoken: () => { reply: string; filler: string };
  readonly note?: () => string;
}

export function createVerifyTurn(
  deps: VerifyDeps,
): (frames: Float32Array[], continues?: boolean) => void {
  const { sampleRate, s, turn, playback, sinks, trackedSinks, stopTurn, spoken, note } = deps;
  // A suspected interruption reached its endpoint: POST it. The server gates
  // it BEFORE the agent is touched (VAD → ASR → only real speech reaches the
  // deacon), so a noise verdict leaves the in-flight reply fully intact.
  return (frames: Float32Array[], continues = false) => {
    // Barge detection re-arms the moment `s.verify` is handed over, so a second
    // suspicion can land while this POST is still in flight. Retire the older
    // one instead of just dropping the reference: an un-aborted verification
    // can still promote later and seize a turn that has moved on.
    turn.verifyAbort?.abort();
    const vAbort = new AbortController();
    turn.verifyAbort = vAbort;
    let promoted = false;
    const promote = () => {
      if (promoted || vAbort.signal.aborted) return;
      promoted = true;
      stopTurn(); // the interruption is REAL — now the old reply dies
      resetCapture(s); // the loop may have begun hearing something since
      playback.duck(false);
      s.turnGen += 1;
      turn.abort = vAbort;
      turn.verifyAbort = null;
      s.busy = true;
      s.busyFrames = 0;
      s.replyAudible = false;
      s.waitingForAnswer = true;
    };
    const progress = () => {
      if (turn.abort === vAbort) s.busyFrames = 0;
    };
    const generation = s.turnGen;
    void verifyInterruption(frames, sampleRate, vAbort.signal, spoken, () => {
      if (s.turnGen === generation) trackedSinks.setQuestion(null);
    }).then(async (heard) => {
      if (!heard || vAbort.signal.aborted || generation !== s.turnGen || s.disposed) return;
      const live = !!liveModel();
      // A live model that sends no text for what it says: this could be its own voice.
      if (live && s.replyAudible && !spoken().reply.trim()) return;
      promote();
      if (live) await runTurn(frames, sampleRate, playback, trackedSinks, vAbort.signal, s.playing, progress, note?.(), continues);
      else await runTextTurn(heard, playback, trackedSinks, vAbort.signal, s.playing, progress, note?.(), { continues });
    }).catch(() => {
      if (promoted && !vAbort.signal.aborted) sinks.setError(t().butler.problems.interruption);
    }).finally(() => {
      if (turn.verifyAbort === vAbort) {
        turn.verifyAbort = null;
        playback.duck(false);
      }
      if (promoted && turn.abort === vAbort) {
        s.busy = false;
        s.waitingForAnswer = false;
      }
    });
  };
}
