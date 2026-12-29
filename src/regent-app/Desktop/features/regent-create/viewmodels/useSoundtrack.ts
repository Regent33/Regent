'use client';
// The preview's soundtrack: one <audio> per track, following the virtual clock
// (planAudio). Paused while scrubbing or stopped, seeked back into step when it
// drifts. The files come from the project's own address on the read-only
// `regent-create` scheme; nothing here touches the frame.
import { useEffect, useRef } from 'react';
import { planAudio } from '@/features/regent-create/domain/previewAudio';
import type { AudioCue } from '@/features/regent-create/domain/project';

/** Further off than this, a playing track is seeked back into step. */
const DRIFT_S = 0.25;

const address = (base: string, file: string) => base + file.split('/').map(encodeURIComponent).join('/');

export function useSoundtrack(
  tracks: readonly AudioCue[] | undefined,
  ms: number,
  playing: boolean,
  base: string | undefined,
): void {
  const els = useRef<HTMLAudioElement[]>([]);

  // A new project, version or address: the old elements go.
  useEffect(() => {
    const list = els.current;
    return () => {
      for (const el of list) {
        el.pause();
        el.removeAttribute('src');
      }
      list.length = 0;
    };
  }, [tracks, base]);

  useEffect(() => {
    if (tracks === undefined || base === undefined) return;
    planAudio(tracks, ms / 1000, playing).forEach((plan, i) => {
      const el = (els.current[i] ??= Object.assign(new Audio(address(base, plan.file)), { preload: 'auto' }));
      el.loop = tracks[i].loop;
      el.volume = plan.volume;
      if (plan.muted) {
        if (!el.paused) el.pause();
        return;
      }
      const at = el.loop && el.duration > 0 ? plan.at % el.duration : plan.at;
      if (Math.abs(el.currentTime - at) > DRIFT_S) el.currentTime = at;
      // A browser that refuses to play stays silent; the picture carries on.
      if (el.paused) el.play().catch(() => undefined);
    });
  }, [tracks, ms, playing, base]);
}
