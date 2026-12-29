'use client';
// Methods the running engine doesn't know (it is older than this App), for the
// status bar's "Engine out of date" badge. Empty while the engine matches.
import { useEffect, useState } from 'react';
import { engineGaps } from '@/shared/infrastructure/rpc/engineGap';

export function useEngineGap(): readonly string[] {
  const [methods, setMethods] = useState<readonly string[]>([]);
  useEffect(() => engineGaps.watch(setMethods), []);
  return methods;
}
