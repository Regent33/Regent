// What Regent's own cursor is doing now (src-tauri/src/hand.rs sends it), for
// as long as it stays on screen; null once it has gone.
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import { holdWindow, releaseWindow } from '@/features/pointer/data/overlayWindow';
import { FADE_MS, type HandAct, STAY_MS } from '@/features/pointer/domain/hand';

export function useHand() {
  const [act, setAct] = useState<HandAct | null>(null);
  /** Where the cursor ends up; the keyboard leaves it where it was. */
  const [spot, setSpot] = useState<readonly [number, number]>([0, 0]);
  const [leaving, setLeaving] = useState(false);
  useEffect(() => {
    let here = false;
    let fade = 0;
    let gone = 0;
    const leave = (ms: number) => {
      clearTimeout(fade);
      clearTimeout(gone);
      fade = window.setTimeout(() => setLeaving(true), ms);
      gone = window.setTimeout(() => {
        here = false;
        setAct(null);
        releaseWindow('hand');
      }, ms + FADE_MS);
    };
    const acted = listen<HandAct>('hand', ({ payload }) => {
      // Keys go wherever the user can see them land; there is no place to show
      // unless the cursor is already at the thing being typed in.
      if (!payload.at && !here) return;
      here = true;
      holdWindow('hand');
      setAct(payload);
      if (payload.at) setSpot(payload.act === 'drag' ? payload.to : payload.at);
      setLeaving(false);
      leave(STAY_MS);
    });
    // One Regent cursor at a time: now it points at something instead.
    const pointed = listen('pointer', () => here && leave(0));
    return () => {
      clearTimeout(fade);
      clearTimeout(gone);
      for (const on of [acted, pointed]) void on.then((stop) => stop());
    };
  }, []);
  return { act, spot, leaving };
}
