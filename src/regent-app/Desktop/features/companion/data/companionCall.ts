// Regent anywhere's call: Butler's own loop (its gates, echo estimator and
// duck-and-verify barge-in) on Butler's own audio graph, carrying the pop-up's
// pointer note. Opened by a session's first question; closed by Esc.
import { createCallAudio } from '@/features/butler/data/callAudio';
import { startCallLoop } from '@/features/butler/data/callLoop';
import type { CallLoopController, CallLoopOptions, CallSinks } from '@/features/butler/data/callTypes';
import { openMic } from '@/shared/infrastructure/mic';

export interface CompanionCall {
  readonly loop: CallLoopController;
  /** The caller's level now. */
  readonly micLevel: () => number;
  /** Regent's level now: what the sprite's mouth follows. */
  readonly voiceLevel: () => number;
  readonly close: () => void;
}

function level(node: AnalyserNode): number {
  const data = new Float32Array(node.fftSize);
  node.getFloatTimeDomainData(data);
  return Math.sqrt(data.reduce((sum, v) => sum + v * v, 0) / data.length);
}

/** A call for the session `mine`. Opening takes a moment (the engine, the mic);
 * Esc in that moment ended the session, and the call used to open anyway and
 * live on unseen: mic open, answering out loud, nothing left for Esc to close
 * (live, 2026-10-20). Now it is closed as it arrives: `null`. */
export async function openFor(
  mine: AbortSignal,
  open: () => Promise<CompanionCall>,
  firstShare?: Promise<boolean>,
): Promise<CompanionCall | null> {
  const call = await open();
  // A mic-free turn can open before /call/screen acknowledges this session.
  // Wait only for that bounded handshake. A refusal still allows a text reply.
  if (firstShare && !mine.aborted) await firstShare;
  if (!mine.aborted) return call;
  call.close();
  return null;
}

export async function openCompanionCall(sinks: CallSinks, opts: CallLoopOptions, typed = false): Promise<CompanionCall> {
  // Typing must work even on a machine without a microphone or a device grant.
  const capture = typed ? null : await openMic();
  // Two contexts, as Butler: Regent's voice must not render through the mic's
  // (an echo-cancelled communications session would muffle it).
  const ctx = new AudioContext();
  const playCtx = new AudioContext();
  // A hidden webview may leave resume pending indefinitely. A recorded
  // question can still be sent, and the reply can still appear as text.
  void ctx.resume().catch(() => undefined);
  void playCtx.resume().catch(() => undefined);
  const stream = capture ?? ctx.createMediaStreamDestination().stream;
  const audio = createCallAudio(ctx, playCtx, stream);
  const loop = startCallLoop(ctx, audio.source, audio.analyser, audio.playback, sinks, opts);
  return {
    loop,
    micLevel: () => level(audio.analyser),
    voiceLevel: () => level(audio.playAnalyser),
    close: () => {
      loop.dispose();
      audio.source.disconnect();
      for (const track of stream.getTracks()) track.stop();
      void ctx.close();
      void playCtx.close();
    },
  };
}
