'use client';
// Butler's Share screen state. Off on every open; while on, the heartbeat
// keeps point_at allowed; turning it off, or closing Butler (the effect's
// cleanup), switches it off at once. `seen` is what the voice server last
// said, so the notice never claims a screen Butler can't see.
import { useEffect, useState } from 'react';
import { shareCallScreen } from '@/features/butler/data/screenShare';

export function useScreenShare() {
  const [shared, setShared] = useState(false);
  const [seen, setSeen] = useState(false);
  useEffect(() => {
    if (!shared) return;
    let mine = true;
    const { stop } = shareCallScreen({ onShared: (on) => mine && setSeen(on) });
    return () => {
      mine = false;
      setSeen(false);
      stop();
    };
  }, [shared]);
  return { shared, seen, toggleShare: () => setShared((on) => !on) };
}
