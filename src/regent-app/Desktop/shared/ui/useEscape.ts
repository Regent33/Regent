'use client';
// Escape closes this, while it is up. Not for what the overlays store opens
// (shared/state/overlays), which has its own.
import { useEffect, useRef } from 'react';

export function useEscape(close: () => void, on = true): void {
  const latest = useRef(close);
  latest.current = close;
  useEffect(() => {
    if (!on) return undefined;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') latest.current();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [on]);
}
