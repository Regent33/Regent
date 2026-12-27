// Call-open plumbing: add the camera when it is switched on, and poll the voice
// server's /health while its engines warm up.
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { resumePlayback } from './speechClient';
import { openCamera } from '@/shared/infrastructure/camera';
import { type ButlerState, isWarmingError } from '@/features/butler/domain/phase';

type SetButlerState = (update: (s: ButlerState) => ButlerState) => void;

/** Adds the camera to a call already running, without touching its audio
 * track. Undefined when the camera is refused or missing. */
export async function addCameraTrack(stream: MediaStream): Promise<MediaStreamTrack | undefined> {
  try {
    const video = await openCamera();
    const [track] = video.getVideoTracks();
    if (track) stream.addTrack(track);
    return track;
  } catch {
    return undefined;
  }
}

/**
 * First run, the server answers /health immediately but loads the
 * whisper/kokoro engines in the background — a turn spoken before they're in
 * returns a "still loading" line that used to sit on screen FOREVER (nothing
 * re-checked warmth; exiting and reopening "fixed" it). Poll /health while
 * cold: show its live note (download MBs), and clear the warming state the
 * moment `warm` flips true. Returns the cleanup that stops the poll.
 */
export function startWarmPoll(isCancelled: () => boolean, setState: SetButlerState): () => void {
  const warmPoll = window.setInterval(() => {
    void (async () => {
      try {
        const res = await fetch(`${SPEECH_URL}/health`, {
          signal: AbortSignal.timeout(1500),
        });
        if (!res.ok || isCancelled()) return;
        const h = (await res.json()) as { warm?: boolean; note?: string };
        if (isCancelled()) return;
        if (h.warm) {
          window.clearInterval(warmPoll);
          setState((s) => (isWarmingError(s.error) ? { ...s, error: null } : s));
        } else {
          // Only occupy the error slot when it's free or already ours —
          // a mic-denied or audio-stuck message must never be overwritten.
          setState((s) =>
            s.error === null || isWarmingError(s.error)
              ? { ...s, error: h.note || 'voice engines warming up…' }
              : s,
          );
        }
      } catch {
        // transient probe failure — keep polling
      }
    })();
  }, 2000);
  return () => window.clearInterval(warmPoll);
}

/** A blocked autoplay prompt must not stall the call or disable text input. */
export async function resumeCallAudio(mic: AudioContext, speaker: AudioContext, timeoutMs = 1200) {
  await Promise.all([mic, speaker].map((ctx) =>
    ctx.state === 'suspended' ? resumePlayback(ctx, timeoutMs) : undefined,
  ));
}
