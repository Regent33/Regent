// The soundtrack in the preview: where each audio track should be at a moment
// of the clock, and whether it is heard. Pure; the page keeps one <audio> per
// track (useSoundtrack) and follows the plan. Fades, ducking and loudness are
// the export's job: the preview plays each file plainly, in step.
import type { AudioCue } from './project';

export interface AudioPlan {
  readonly file: string;
  /** Seconds into the file. */
  readonly at: number;
  /** An element's volume tops out at 1. */
  readonly volume: number;
  readonly muted: boolean;
}

/** One entry per track. Silent while scrubbing (`playing` false), before a
 * track starts and after its out-point; a looped track never runs out (the
 * element wraps `at` past the file's end). */
export function planAudio(tracks: readonly AudioCue[], seconds: number, playing: boolean): AudioPlan[] {
  return tracks.map((t) => {
    const local = seconds - t.startS;
    const at = t.fromS + Math.max(0, local);
    const over = !t.loop && t.toS !== undefined && at >= t.toS;
    return { file: t.file, at, volume: Math.min(1, t.volume), muted: !playing || local < 0 || over };
  });
}
