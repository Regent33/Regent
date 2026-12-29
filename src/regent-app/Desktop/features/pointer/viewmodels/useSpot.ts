// Where Regent is pointing or working, until the next question: its pill reads
// this to keep off it.
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import type { HandAct } from '@/features/pointer/domain/hand';
import { around, cursorAt, shown, type Spot } from '@/features/pointer/domain/spot';
import type { Shot } from '@/features/pointer/viewmodels/usePointerShot';

export function useSpot(): { spot: Spot | null; forget: () => void } {
  const [spot, setSpot] = useState<Spot | null>(null);
  useEffect(() => {
    const on = [
      listen<Shot>('pointer', ({ payload }) => setSpot(shown(payload))),
      listen<HandAct>('hand', ({ payload: { act, at, to } }) => {
        if (!at) return;
        const [x, y] = act === 'drag' ? to : at;
        setSpot(around([[...at, 0, 0], cursorAt({ x, y })]));
      }),
      listen('companion', () => setSpot(null)),
    ];
    return () => {
      for (const one of on) void one.then((stop) => stop());
    };
  }, []);
  return { spot, forget: () => setSpot(null) };
}
