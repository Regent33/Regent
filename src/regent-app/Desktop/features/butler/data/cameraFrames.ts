// ImageCapture avoids synchronous video readback on the voice capture thread.
import { cameraTransport } from './cameraTransport';
import {
  type BlackCause,
  createBlackWatch,
  isBlackFrame,
  type WatchedState,
} from '@/features/butler/domain/frameCheck';

const FRAME_INTERVAL_MS = 2500;
/** A grab that has not answered by now is a camera that stopped sending. */
const GRAB_TIMEOUT_MS = 3000;
const SAMPLE_W = 64;
const SAMPLE_H = 48;

export interface GrabbedFrame {
  /** Luma of a ≤ 64×48 sample, 0–255. */
  readonly luma: Uint8ClampedArray | Uint8Array;
  readonly toBlob: () => Promise<Blob | null>;
}

export type FrameState = (s: WatchedState, cause?: BlackCause) => void;

interface PumpDeps {
  grab: () => Promise<GrabbedFrame>;
  post: (frame: Blob) => void;
  onState: FrameState;
  grabTimeoutMs?: number;
}

/** `job`, or a rejection if it has not settled in `ms`. */
function withTimeout<T>(job: Promise<T>, ms: number): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error('grab timed out')), ms);
  });
  return Promise.race([job, late]).finally(() => clearTimeout(timer));
}

/** One grab → check → post step, separate from the timer so it can be driven
 * a tick at a time. Never queues a second grab while one is still running. */
export function createFramePump({
  grab,
  post,
  onState,
  grabTimeoutMs = GRAB_TIMEOUT_MS,
}: PumpDeps) {
  const watch = createBlackWatch(onState);
  let busy = false;
  let stopped = false;
  return {
    /** After this, nothing more is judged, reported or posted. */
    stop(): void {
      stopped = true;
    },
    async tick(): Promise<void> {
      if (busy || stopped) return;
      busy = true;
      try {
        const frame = await withTimeout(grab(), grabTimeoutMs);
        if (stopped || !watch.accept(isBlackFrame(frame.luma))) return;
        const blob = await frame.toBlob();
        if (!blob) throw new Error("Camera frame unavailable");
        if (!stopped) post(blob);
      } catch {
        // Not readable this tick: try again next one. A run of misses is a
        // camera that stopped sending, which the watch reports.
        if (!stopped) watch.fail();
      } finally {
        busy = false;
      }
    },
  };
}

function grabber(track: MediaStreamTrack): (() => Promise<GrabbedFrame>) | undefined {
  // Guarded: an unsupported ImageCapture, or a track not yet in a grabbable
  // state, must degrade to no frames, never to no call.
  let capture: ImageCapture;
  try {
    capture = new ImageCapture(track);
  } catch (e) {
    console.warn('[butler] camera capture unavailable — no frames this call', e);
    return undefined;
  }
  const canvas = document.createElement('canvas');
  const sample = document.createElement('canvas');
  sample.width = SAMPLE_W;
  sample.height = SAMPLE_H;
  return async () => {
    const bitmap = await capture.grabFrame();
    canvas.width = bitmap.width;
    canvas.height = bitmap.height;
    canvas.getContext('2d')?.drawImage(bitmap, 0, 0);
    const sctx = sample.getContext('2d', { willReadFrequently: true });
    sctx?.drawImage(bitmap, 0, 0, SAMPLE_W, SAMPLE_H);
    bitmap.close();
    if (!sctx) throw new Error("Camera canvas unavailable");
    const rgba = sctx.getImageData(0, 0, SAMPLE_W, SAMPLE_H).data;
    const luma = new Uint8Array(rgba.length / 4);
    for (let i = 0; i < luma.length; i++) {
      const o = i * 4;
      luma[i] = 0.299 * (rgba[o] as number) + 0.587 * (rgba[o + 1] as number) + 0.114 * (rgba[o + 2] as number);
    }
    return { luma, toBlob: () => new Promise((resolve) => canvas.toBlob(resolve, 'image/jpeg', 0.7)) };
  };
}

/** Posts this video track's frames until the returned stop is called. */
export function startCameraFrames(
  track: MediaStreamTrack,
  onState: FrameState,
  postFrame = cameraTransport().frame,
): () => void {
  const grab = grabber(track);
  if (!grab) {
    queueMicrotask(() => { if (track.readyState === 'live') onState('black', 'nopicture'); });
    return () => {};
  }
  const pump = createFramePump({ grab, post: (b) => void postFrame(b), onState });
  void pump.tick();
  const timer = setInterval(() => void pump.tick(), FRAME_INTERVAL_MS);
  return () => {
    clearInterval(timer);
    pump.stop();
  };
}
