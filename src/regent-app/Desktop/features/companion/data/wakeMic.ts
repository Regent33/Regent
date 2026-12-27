// The open microphone behind "Hey Regent", and the question it asks the voice
// server on this computer. No audio graph: the overlay window is hidden while
// it listens, and a hidden page may never start one.
import { invoke } from '@tauri-apps/api/core';
import { PROCESSOR_SAMPLES } from '@/features/butler/data/loopState';
import { wavBytes } from '@/features/butler/data/speechClient';
import { type Verdict, type WakeEvents, wakeFrames } from '@/features/companion/data/wakeFrames';
import { calledRuth } from '@/shared/state/callFace';
import { openWakeStream } from '@/shared/infrastructure/mic';
import { SPEECH_URL, startVoiceServer, wakeSupport } from '@/shared/infrastructure/voice/ensure';

export interface Ear {
  readonly level: () => number;
  readonly stop: () => void;
}

/** In Chromium since 94; not in TypeScript's window types. */
declare const MediaStreamTrackProcessor: new (init: { track: MediaStreamTrack }) => {
  readonly readable: ReadableStream<AudioData>;
};

// The token is read each time, not shared with the call the phrase opens: that
// one starts its own session while the last words are still being checked.
async function check(frames: Float32Array[], rate: number, done: boolean): Promise<Verdict> {
  const asked = new URLSearchParams({ ...(done && { done: '1' }), ...(calledRuth() && { ruth: '1' }) });
  const reply = await fetch(`${SPEECH_URL}/call/wake?${asked}`, {
    method: 'POST',
    headers: { 'x-call-token': await invoke<string>('voice_call_token') },
    body: wavBytes(frames, rate),
    signal: AbortSignal.timeout(10_000),
  });
  if (!reply.ok) throw new Error(`wake check: ${reply.status}`);
  return (await reply.json()) as Verdict;
}

/** The voice server is up and knows "Hey Regent" (an older one doesn't). */
export async function wakeEngine(): Promise<boolean> {
  return (await startVoiceServer()).ok && (await wakeSupport()) === 'ready';
}

export async function openEar(on: WakeEvents, onEnd: () => void): Promise<Ear> {
  const stream = await openWakeStream();
  const stop = () => {
    for (const track of stream.getTracks()) track.stop();
  };
  const reader = new MediaStreamTrackProcessor({ track: stream.getAudioTracks()[0] }).readable.getReader();
  let frames: ReturnType<typeof wakeFrames> | null = null;
  let live = true;
  const listen = async () => {
    let block = new Float32Array(PROCESSOR_SAMPLES);
    let filled = 0;
    for (;;) {
      const { value: data, done } = await reader.read();
      if (done || !live) {
        data?.close();
        return;
      }
      const part = new Float32Array(data.numberOfFrames);
      data.copyTo(part, { planeIndex: 0, format: 'f32-planar' });
      frames ??= wakeFrames(data.sampleRate, check, on);
      data.close();
      for (let at = 0; at < part.length;) {
        const take = Math.min(part.length - at, block.length - filled);
        block.set(part.subarray(at, at + take), filled);
        at += take;
        filled += take;
        if (filled < block.length) break;
        frames.push(block);
        block = new Float32Array(PROCESSOR_SAMPLES);
        filled = 0;
      }
    }
  };
  // Ends on its own when the microphone is unplugged.
  void listen().catch(() => undefined).then(() => {
    stop();
    if (live) onEnd();
  });
  return {
    level: () => frames?.level() ?? 0,
    stop: () => {
      live = false;
      stop();
      void reader.cancel().catch(() => undefined);
    },
  };
}
