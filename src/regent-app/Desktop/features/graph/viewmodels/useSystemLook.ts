'use client';
// Two things the canvas must know that CSS works out for itself: whether the
// App is dark right now, and whether motion should be kept still.
import { useSyncExternalStore } from 'react';
import { useTheme } from '@/shared/state/theme';

function useMedia(query: string): boolean {
  return useSyncExternalStore(
    (changed) => {
      const media = window.matchMedia(query);
      media.addEventListener('change', changed);
      return () => media.removeEventListener('change', changed);
    },
    () => window.matchMedia(query).matches,
    () => false,
  );
}

export function useDark(): boolean {
  const { mode } = useTheme();
  const system = useMedia('(prefers-color-scheme: dark)');
  return mode === 'system' ? system : mode === 'dark';
}

export const useStill = (): boolean => useMedia('(prefers-reduced-motion: reduce)');
